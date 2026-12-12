//! Opt-in external language packs (issue #1112). Only the resident UI reads user files;
//! the index service, elevated helpers and installer keep their embedded translations.

use std::collections::BTreeMap;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Once};

use parking_lot::RwLock;
use serde::Deserialize;

const MAX_BYTES: usize = 512 * 1024;
const MAX_PACKS: usize = 32;
const MAX_TEXT: usize = 16 * 1024;
const SCHEMA: u32 = 1;

type Messages = BTreeMap<String, String>;
type Packs = BTreeMap<String, Pack>;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pack {
    schema: u32,
    locale: String,
    name: String,
    arke_version: String,
    messages: BTreeMap<String, serde_json::Value>,
}

// Each published catalog is immutable until a complete validated replacement is ready.
#[derive(Default)]
struct State {
    packs: Packs,
    errors: usize,
}

static STATE: LazyLock<RwLock<State>> = LazyLock::new(|| RwLock::new(State::default()));
static GENERATION: AtomicU64 = AtomicU64::new(0);
static LOADING: AtomicBool = AtomicBool::new(false);
// The default (no packs) keeps the hot translation path free of locks and allocations.
static HAS_PACKS: AtomicBool = AtomicBool::new(false);

/// Changes when the effective catalog or validation status changes.
pub(crate) fn generation() -> u64 {
    GENERATION.load(Ordering::Relaxed)
}

/// Discovered packs in a deterministic order; names are written in their own language.
pub(crate) fn options() -> Vec<(String, String)> {
    STATE.read().packs.values().map(|p| (p.locale.clone(), p.name.clone())).collect()
}

pub(crate) fn contains(locale: &str) -> bool {
    STATE.read().packs.contains_key(locale)
}

pub(crate) fn status() -> (usize, usize) {
    let state = STATE.read();
    (state.packs.len(), state.errors)
}

/// Return owned text, so replacing the catalog cannot invalidate borrowed strings.
pub(crate) fn translate(locale: &str, key: &str) -> Option<String> {
    if !HAS_PACKS.load(Ordering::Acquire) { return None; }
    Some(STATE.read().packs.get(locale)?.messages.get(key)?.as_str()?.to_owned())
}

pub(crate) fn messages(locale: &str) -> Vec<(String, String)> {
    STATE.read().packs.get(locale).map_or_else(Vec::new, |pack| {
        pack.messages.iter().filter_map(|(key, text)| {
            Some((key.clone(), text.as_str()?.to_owned()))
        }).collect()
    })
}

/// Installed copies use %APPDATA%/Arke/locales; portable copies use data/locales.
fn directory() -> Option<PathBuf> {
    crate::paths::roaming_file("locales")
}

/// A conservative subset of BCP 47: language (2–3 ASCII letters), optional script and region.
/// English is reserved as the immutable fallback. No paths or arbitrary identifiers are accepted.
fn valid_locale(code: &str) -> bool {
    let mut parts = code.split('-');
    let Some(language) = parts.next() else { return false };
    if !(2..=3).contains(&language.len()) || !language.bytes().all(|b| b.is_ascii_lowercase())
        || language == "en" || language == "und" {
        return false;
    }
    let Some(second) = parts.next() else { return true };
    let region = |s: &str| (s.len() == 2 && s.bytes().all(|b| b.is_ascii_uppercase()))
        || (s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()));
    let script = second.len() == 4 && second.as_bytes()[0].is_ascii_uppercase()
        && second.as_bytes()[1..].iter().all(u8::is_ascii_lowercase);
    if script {
        parts.next().is_none_or(region) && parts.next().is_none()
    } else {
        region(second) && parts.next().is_none()
    }
}

/// Compare the multiset, not just the set, so lost or duplicated substitutions are caught.
fn placeholders(text: &str) -> Result<Vec<&str>, &'static str> {
    let mut names = Vec::new();
    let mut tail = text;
    while let Some((_, rest)) = tail.split_once("%{") {
        let Some((name, after)) = rest.split_once('}') else { return Err("unclosed placeholder") };
        if name.is_empty() || name.contains(['{', '%', '\n', '\r']) {
            return Err("invalid placeholder");
        }
        names.push(name);
        tail = after;
    }
    names.sort_unstable();
    Ok(names)
}

fn schema() -> Messages {
    let text = crate::texts::unpack(include_bytes!(concat!(env!("OUT_DIR"), "/language-schema.z")));
    let parts: Vec<_> = text.split('\0').collect();
    parts.chunks_exact(2).map(|pair| (pair[0].to_owned(), pair[1].to_owned())).collect()
}

fn parse(text: &str, stem: &str, english: &Messages) -> Result<Pack, String> {
    // Only one shallow, bounded document: no YAML anchors, aliases, merges or includes.
    let options = serde_saphyr::options! {
        budget: serde_saphyr::budget! {
            max_documents: 1,
            max_depth: 4,
            max_events: 20_000,
            max_nodes: 12_000,
            max_total_scalar_bytes: MAX_BYTES,
            max_aliases: 0,
            max_anchors: 0,
            max_merge_keys: 0,
            max_inclusion_depth: 0,
        },
    };
    let pack: Pack = serde_saphyr::from_str_with_options(text.trim_start_matches('\u{feff}'), options)
        .map_err(|error| error.to_string())?;
    if pack.schema != SCHEMA { return Err("unsupported pack schema".into()); }
    if !valid_locale(&pack.locale) || pack.locale != stem {
        return Err("invalid locale, reserved English locale, or filename mismatch".into());
    }
    if pack.arke_version != env!("CARGO_PKG_VERSION") {
        return Err(format!("pack targets {}, expected {}", pack.arke_version, env!("CARGO_PKG_VERSION")));
    }
    if pack.name.trim().is_empty() || pack.name.chars().count() > 80
        || pack.name.chars().any(char::is_control) {
        return Err("invalid language name".into());
    }
    if pack.messages.is_empty() || pack.messages.len() > english.len() {
        return Err("empty pack or too many keys".into());
    }
    for (key, value) in &pack.messages {
        let source = english.get(key).ok_or_else(|| format!("unknown key: {key}"))?;
        let value = value.as_str().ok_or_else(|| format!("non-string value: {key}"))?;
        if value.len() > MAX_TEXT || (value.trim().is_empty() && !source.trim().is_empty())
            || value.chars().any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')) {
            return Err(format!("invalid text: {key}"));
        }
        let expected = placeholders(source).map_err(|e| format!("source {key}: {e}"))?;
        let actual = placeholders(value).map_err(|e| format!("{key}: {e}"))?;
        if actual != expected { return Err(format!("placeholder mismatch: {key}")); }
        if key.starts_with("access.") && value != "-"
            && !(value.chars().count() == 1 && value.chars().all(char::is_alphanumeric)) {
            return Err(format!("invalid menu access key: {key}"));
        }
    }
    Ok(pack)
}

fn read_pack(path: &Path, stem: &str, english: &Messages) -> Result<Pack, String> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.file_type().is_file() || meta.len() > MAX_BYTES as u64 {
        return Err("not a regular file or pack is too large".into());
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_BYTES { return Err("pack is too large".into()); }
    let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
    parse(text, stem, english)
}

/// Build a fresh snapshot off the UI thread. A bad update retains that locale's last good pack;
/// deleting the file removes the pack. Duplicate filenames for a locale are rejected together.
fn scan(dir: &Path, previous: &Packs) -> io::Result<State> {
    let mut found: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if !matches!(path.extension().and_then(|s| s.to_str()), Some("yml" | "yaml")) { continue; }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        found.entry(stem.to_owned()).or_default().push(path);
        if found.len() > MAX_PACKS {
            return Err(io::Error::other("too many language packs (maximum 32)"));
        }
    }
    let mut state = State::default();
    if found.is_empty() { return Ok(state); }
    let english = schema();
    for (stem, paths) in found {
        let result = if paths.len() == 1 {
            read_pack(&paths[0], &stem, &english)
        } else { Err("duplicate locale filenames".into()) };
        match result {
            Ok(pack) => { state.packs.insert(stem, pack); }
            Err(error) => {
                state.errors += 1;
                log::warn!("language pack {stem}: {error}");
                if let Some(old) = previous.get(&stem) { state.packs.insert(stem, old.clone()); }
            }
        }
    }
    Ok(state)
}

/// Install dependency namespaces once, using the rust-i18n 4.2 extension API. No calls to t!
/// in core or remote need to change. The application keeps its compressed English fallback.
fn register_namespaces() {
    static REGISTER: Once = Once::new();
    REGISTER.call_once(|| {
        rust_i18n::extend!(arke_core);
        rust_i18n::extend!(arke_remote);
    });
}

pub(crate) fn start(cx: &mut gpui::App) {
    register_namespaces();
    reload(cx);
}

/// Reload on demand (also at startup). Disk access and YAML parsing never block rendering.
pub(crate) fn reload(cx: &mut gpui::App) {
    if LOADING.swap(true, Ordering::AcqRel) { return; }
    cx.spawn(async move |cx| {
        let result = cx.background_executor().spawn(async {
            let Some(dir) = directory() else { return Err(io::Error::other("no language pack directory")) };
            // Do not create any directory merely by starting Arke. A missing folder means no packs.
            let previous = STATE.read().packs.clone();
            match scan(&dir, &previous) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(State::default()),
                result => result,
            }
        }).await;
        cx.update(|cx| {
            let changed = {
                let mut state = STATE.write();
                match result {
                    Ok(next) => {
                        let changed = state.packs != next.packs || state.errors != next.errors;
                        *state = next;
                        HAS_PACKS.store(!state.packs.is_empty(), Ordering::Release);
                        changed
                    }
                    Err(error) => {
                        log::warn!("language pack directory: {error}");
                        let changed = state.errors != 1;
                        state.errors = 1;
                        changed
                    }
                }
            };
            LOADING.store(false, Ordering::Release);
            if changed {
                GENERATION.fetch_add(1, Ordering::Relaxed);
                crate::settings::SettingsStore::global(cx).update(cx, |_, cx| cx.notify());
            }
        });
    }).detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yaml(messages: &str) -> String {
        format!("schema: 1\nlocale: pl\nname: Polski\narke_version: \"{}\"\nmessages:\n{messages}\n", env!("CARGO_PKG_VERSION"))
    }

    #[test]
    fn language_packs_validate_keys_and_placeholders() {
        let english = schema();
        assert!(english.len() > 1000);
        let good = yaml("  settings.title: Ustawienia\n  arke_remote.remote.no_host: 'Nie znaleziono %{host}'");
        assert!(parse(&good, "pl", &english).is_ok());
        for bad in [
            yaml("  does.not.exist: Test"),
            yaml("  arke_remote.remote.no_host: Missing"),
            yaml("  arke_remote.remote.no_host: '%{host} %{host}'"),
            yaml("  arke_remote.remote.no_host: '%{host'"),
            yaml("  settings.title: 42"),
            yaml("  settings.title: A\n  settings.title: B"),
            yaml("  access.open: AB"),
            yaml("  settings.title: &a X\n  home.title: *a"),
        ] { assert!(parse(&bad, "pl", &english).is_err(), "{bad}"); }
        assert!(parse(&good, "uk", &english).is_err());
        assert!(parse(&good.replace("schema: 1", "schema: 2"), "pl", &english).is_err());
        assert!(parse(&good.replace(env!("CARGO_PKG_VERSION"), "0.0.0"), "pl", &english).is_err());
        assert!(!valid_locale("../pl"));
        assert!(!valid_locale("en"));
        assert!(valid_locale("pt-BR"));
        assert!(valid_locale("sr-Latn-RS"));
    }

    #[test]
    fn language_packs_reload_retains_good_and_removes_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("pl.yml");
        std::fs::write(&path, yaml("  settings.title: A")).unwrap();
        let first = scan(dir.path(), &Packs::new()).unwrap();
        assert_eq!(first.packs["pl"].messages["settings.title"].as_str(), Some("A"));
        std::fs::write(&path, yaml("  settings.title: B")).unwrap();
        let second = scan(dir.path(), &first.packs).unwrap();
        assert_eq!(second.packs["pl"].messages["settings.title"].as_str(), Some("B"));
        std::fs::write(&path, "invalid YAML: [").unwrap();
        let bad = scan(dir.path(), &second.packs).unwrap();
        assert_eq!(bad.errors, 1);
        assert_eq!(bad.packs, second.packs);
        std::fs::remove_file(&path).unwrap();
        assert!(scan(dir.path(), &bad.packs).unwrap().packs.is_empty());
    }

    #[test]
    fn language_packs_selection_round_trip() {
        use crate::settings::Language;
        let old: Language = serde_json::from_str("\"uk\"").unwrap();
        assert_eq!(old, Language::Uk);
        let new = Language::External("pl".to_owned());
        assert_eq!(serde_json::from_str::<Language>(&serde_json::to_string(&new).unwrap()).unwrap(), new);
    }

    #[test]
    #[ignore = "changes process-global locale; run alone, as in the prototype CI"]
    fn language_packs_runtime_end_to_end() {
        let english = schema();
        let first = parse(&yaml("  settings.title: Ustawienia A\n  arke_core.type.folder: Folder PL\n  arke_remote.remote.no_host: 'Brak %{host}'"), "pl", &english).unwrap();
        register_namespaces();
        let old_locale = rust_i18n::locale().to_string();
        STATE.write().packs.insert("pl".into(), first);
        HAS_PACKS.store(true, Ordering::Release);
        rust_i18n::set_locale("pl");
        assert_eq!(rust_i18n::t!("settings.title"), "Ustawienia A");
        assert_eq!(rust_i18n::t!("home.title"), "Home");
        let entry = arke_core::Entry::new("demo", arke_core::EntryKind::Dir, 0, None, 0);
        assert_eq!(arke_core::format::type_label(&entry), "Folder PL");
        assert_eq!(arke_remote::error::RemoteError::NoSuchHost("example".into()).to_string(), "Brak example");
        let second = parse(&yaml("  settings.title: Ustawienia B"), "pl", &english).unwrap();
        STATE.write().packs.insert("pl".into(), second);
        assert_eq!(rust_i18n::t!("settings.title"), "Ustawienia B");
        assert_eq!(arke_core::format::type_label(&entry), "Folder");
        STATE.write().packs.clear();
        HAS_PACKS.store(false, Ordering::Release);
        rust_i18n::set_locale(&old_locale);
    }

}

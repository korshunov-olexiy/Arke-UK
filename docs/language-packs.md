# External language packs — prototype for #1112

This opt-in prototype retains `rust-i18n` 4.2.4, Arke's compressed `Packed` backend and the existing `t!` calls. It uses `extend!` for `arke_core` and `arke_remote`. No changes to the installer, release channel, updater or built-in translations (except three new settings labels).

## Try it

1. Run a prototype build of Arke (use a separate portable directory with a `portable` marker, preferably in Windows Sandbox).
2. Create `%APPDATA%\Arke\locales` for installed copies, or `data\locales` next to the portable executable. These are the existing settings roots. The app does not create the directory automatically.
3. Copy `docs/language-packs/pl.yml` into it. The file is a partial Polish demonstration, not a finished translation.
4. Start Arke or choose **Settings → General → Language → Reload language packs**. Select **Polski (demo) [pl]**. Existing built-in locales can be overridden by a pack with the matching code; their saved setting is unchanged.
5. Change `settings.title` or `home.title` in `pl.yml`, save UTF-8 and click Reload again. The translation tables are replaced at runtime. Reopen any already-open menus and dialogs to see their new labels. No recompilation is needed. The prototype does not implement a continuous file watcher.
6. Delete the pack and reload. A selected missing external locale uses English and is kept in settings, so putting the pack back restores the choice. Existing built-in locales revert to their embedded values.

## Pack format (schema 1)

One UTF-8 YAML file per locale, named `<locale>.yml` or `<locale>.yaml` (case-sensitive spelling of the locale, lower-case extensions). Required fields: `schema` (integer 1), `locale`, `name` (native label), `arke_version` (exact Cargo package version), and `messages` (flat mapping of known keys to strings). Quote scalar strings, especially numbers and YAML boolean-like words. Do not include anchors, aliases, merge keys, or scripts. English is reserved to keep the original English fallback intact. New codes are a conservative subset of BCP 47: `pl`, `cs`, `pt-BR`, `sr-Latn-RS`. The System setting uses the existing Windows locale detection; new external languages are selected explicitly.

```yaml
schema: 1
locale: pl
name: "Polski"
arke_version: "0.12.3"
messages:
  settings.title: "Ustawienia"
  arke_core.type.ext_file: "Plik %{ext}"
  arke_remote.remote.no_host: "Nie można znaleźć serwera %{host}"
```

`arke_core.` and `arke_remote.` prefix the keys from the respective crates. Application keys are unprefixed. A partial pack is valid. Missing keys use rust-i18n's original fallback order (including the embedded English catalog). The English keys are generated at build time from all three catalogs, not maintained separately. The runtime parser is the already locked `serde-saphyr` 1.3.0, deserialization only. A pack with a different target version must be reviewed and updated before use. Do not simply change the version field without checking the source changes.

## Validation and behavior

- Unknown metadata/translation keys, duplicate YAML keys, invalid placeholders (including repeated or dropped variables), invalid types, bad version/schema/filename, invalid menu access-key values, and invalid text are rejected per pack. One deliberately blank separator is allowed because its English source is blank.
- Up to 32 distinct locale filenames, 512 KiB per file, 16 KiB per text. Only regular files are loaded; parser resource limits disable anchors, aliases, merges and includes. No code execution, downloads, or network package repository. Use only language files you trust: translations can misrepresent warnings or actions, and semantic accuracy and cross-menu mnemonic collisions are not automatically proven.
- File reads and validation run on a background task; the new catalog is published under one lock. Invalid edits retain the last valid pack until exit; a fresh process has no prior snapshot. A directory-level error preserves the current catalog. A missing directory is treated as no packs. Invalid files are logged in `arke.log` and counted in Settings. There is no persistent cache of external translations.
- Settings search cache, input placeholders and file-type generation are invalidated on reload. Existing dialogs, open menus and historical messages may retain old text until recreated. Windows-owned type names and dialogs, installer, changelogs, service and helper processes keep their original behavior. Existing two-form plural rules are unchanged. No RTL/layout overhaul or automatic detection of external Windows display languages is included.
- `ARKE_LANG` retains its upstream debugging precedence. No translations are read by the installer, index service or one-shot helpers by this prototype.

## Tests

On Windows, using the pinned `rust-toolchain.toml`:

```powershell
cargo test --locked -p arke-app --lib language_packs::tests -- --test-threads=1
cargo test --locked -p arke-app --lib language_packs_runtime_end_to_end -- --ignored --test-threads=1
cargo build --locked --profile release-fast -p arke-app --bin arke --target x86_64-pc-windows-msvc
```

The isolated integration test sets the process-wide locale and confirms `t!`, core and remote lookup, interpolation, fallback and replacing a snapshot. Run it by itself. The prototype's CI is separate from the feature commit. A real Windows build, UI testing, performance measurements, full upstream lint and test suite are still needed before proposing release inclusion.

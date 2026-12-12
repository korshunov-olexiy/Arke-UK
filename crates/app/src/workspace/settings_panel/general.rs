//! Settings › General: the language, how Arke starts and stays in the background (`startup.rs`
//! draws those), and the settings' own data: the backup and "Reset all" (`reset.rs`). The
//! portable copy's note heads this page and Integration.

use std::borrow::Cow;

use gpui::{AnyElement, Context, div, prelude::*};
use rust_i18n::t;

use super::rows::{card, choice, expander};
use super::{Page, SettingsPanel, backup};
use crate::assets::Icon;
use crate::settings::Language;
use crate::theme;

/// The languages, the system's first. Language names are written in their own language, so every
/// locale uses the same strings.
pub(super) fn language_options() -> Vec<(Language, Cow<'static, str>)> {
    let mut options = vec![
        (Language::System, t!("settings.language_system")),
        (Language::ZhTw, t!("settings.language_zh")),
        (Language::ZhCn, t!("settings.language_zh_cn")),
        (Language::En, t!("settings.language_en")),
        (Language::Ja, t!("settings.language_ja")),
        (Language::De, t!("settings.language_de")),
        (Language::Es, t!("settings.language_es")),
        (Language::PtBr, t!("settings.language_pt_br")),
        (Language::Ru, t!("settings.language_ru")),
        (Language::Fr, t!("settings.language_fr")),
        (Language::Ko, t!("settings.language_ko")),
        (Language::Uk, t!("settings.language_uk")),
    ];
    for (code, name) in crate::language_packs::options() {
        // Built-in languages retain their persisted setting; a pack overrides their strings.
        if let Some((_, label)) = options.iter_mut().find(|(lang, _)| match lang {
            Language::System | Language::External(_) => false,
            _ => lang.selected_locale() == code,
        }) {
            *label = Cow::Owned(format!("{name} [{code}]"));
        } else {
            options.push((Language::External(code.clone()), Cow::Owned(format!("{name} [{code}]"))));
        }
    }
    options
}

pub(super) fn language(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let mut options = language_options();
    if let Language::External(code) = &p.s.language
        && !options.iter().any(|(lang, _)| lang == &p.s.language)
    {
        options.push((
            p.s.language.clone(),
            t!("settings.language_pack_missing", code = code),
        ));
    }
    let (count, errors) = crate::language_packs::status();
    card(
        Icon::Globe,
        t!("settings.language"),
        Some(t!("settings.language_pack_status", count = count, errors = errors)),
        div().flex().flex_col().gap(theme::s_4())
            .child(choice("language", &options, p.s.language.clone(), |st, v| st.language = v, p.ui))
            .child(super::rows::text_button("reload-language-packs", t!("settings.language_pack_reload"),
                |_, _, cx| crate::language_packs::reload(cx)))
            .into_any_element(),
    )
}

/// A portable copy writes nothing outside its folder: this says why what would is off (#345).
/// Only drawn in a portable copy (`registry.rs`).
pub(super) fn portable_note(_: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    div()
        .px(theme::s_4())
        .text_size(theme::fs_12())
        .text_color(theme::text_subtle())
        .child(t!("settings.portable").to_string())
        .into_any_element()
}

/// The settings' backup: export to Downloads, import from a file, and how it went.
pub(super) fn backup(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let body = backup::backup_body(p.panel.backup.as_ref(), &p.panel.import_input, p.window, cx);
    expander(
        "backup",
        Icon::Restore,
        t!("backup.title"),
        t!("backup.desc"),
        backup::backup_summary(),
        p.panel.expanded.contains("backup"),
        body,
        cx,
    )
}

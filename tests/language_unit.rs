use std::sync::Mutex;

use tldr::language::{normalise_language_code, resolve_languages};

// Tests that set or remove language variables share the process environment, so they run one at a time.
static ENV_LOCK: Mutex<()> = Mutex::new(());

const LANGUAGE_VARS: [&str; 3] = ["TLDR_LANGUAGE", "LANGUAGE", "LANG"];

fn with_language_env<T>(vars: &[(&str, &str)], body: impl FnOnce() -> T) -> T {
    let _guard = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for name in LANGUAGE_VARS {
        std::env::remove_var(name);
    }
    for (name, value) in vars {
        std::env::set_var(name, value);
    }
    let result = body();
    for name in LANGUAGE_VARS {
        std::env::remove_var(name);
    }
    result
}

// @AC-020:unit (BR-18): `TLDR_LANGUAGE=de` with no flag puts `de` first in the language list.
#[test]
fn test_ac_020__unit__tldr_language_de_leads_language_list() {
    with_language_env(&[("TLDR_LANGUAGE", "de")], || {
        let list = resolve_languages(None);
        assert_eq!(list.first().map(String::as_str), Some("de"));
    });
}

// @AC-020:unit (BR-18): the `LANGUAGE` variable's colon-separated entries are tried in order.
#[test]
fn test_ac_020__unit__language_colon_list_keeps_order() {
    with_language_env(&[("LANGUAGE", "fr:de")], || {
        let list = resolve_languages(None);
        assert_eq!(list.first().map(String::as_str), Some("fr"));
        assert_eq!(list.get(1).map(String::as_str), Some("de"));
    });
}

// @AC-020:unit (BR-18): `pt` is normalised to `pt_PT`.
#[test]
fn test_ac_020__unit__pt_normalises_to_pt_pt() {
    assert_eq!(normalise_language_code("pt"), "pt_PT");
}

// @AC-020:unit (BR-18): `pt_PT`, `pt_BR`, and `zh_TW` are kept as they are.
#[test]
fn test_ac_020__unit__regional_codes_are_kept() {
    assert_eq!(normalise_language_code("pt_PT"), "pt_PT");
    assert_eq!(normalise_language_code("pt_BR"), "pt_BR");
    assert_eq!(normalise_language_code("zh_TW"), "zh_TW");
}

// @AC-020:unit (BR-18): `LANG=de_DE.UTF-8` contributes its two-letter code `de`.
#[test]
fn test_ac_020__unit__lang_is_stripped_to_two_letter_code() {
    with_language_env(&[("LANG", "de_DE.UTF-8")], || {
        let list = resolve_languages(None);
        assert_eq!(list.first().map(String::as_str), Some("de"));
    });
}

// @AC-020:unit (BR-18): `LANG=C` is "no preference", so only the English fallback remains.
#[test]
fn test_ac_020__unit__lang_c_contributes_no_language() {
    with_language_env(&[("LANG", "C")], || {
        assert_eq!(resolve_languages(None), vec!["en".to_string()]);
    });
}

// @AC-021:unit (BR-18): `en` is always the last entry, whatever the other sources say.
#[test]
fn test_ac_021__unit__en_is_always_last() {
    with_language_env(&[("TLDR_LANGUAGE", "de"), ("LANG", "fr_FR.UTF-8")], || {
        let list = resolve_languages(None);
        assert_eq!(list.last().map(String::as_str), Some("en"));
    });
}

// @AC-021:unit (BR-18): with no language configured at all, `en` is the only entry.
#[test]
fn test_ac_021__unit__en_is_the_fallback_with_no_preference() {
    with_language_env(&[], || {
        assert_eq!(resolve_languages(None), vec!["en".to_string()]);
    });
}

// @AC-022:unit (BR-18): `--language fr` overrides `TLDR_LANGUAGE=de`, so `fr` is first.
#[test]
fn test_ac_022__unit__language_flag_overrides_tldr_language() {
    with_language_env(&[("TLDR_LANGUAGE", "de")], || {
        let list = resolve_languages(Some("fr"));
        assert_eq!(list.first().map(String::as_str), Some("fr"));
    });
}

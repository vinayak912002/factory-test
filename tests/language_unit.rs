use std::sync::Mutex;

use tldr::language::{normalise_language_code, resolve_languages};

/// `resolve_languages` reads `TLDR_LANGUAGE`, `LANGUAGE`, and `LANG` from the process
/// environment, so the tests that set them must not run concurrently.
static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Runs `body` with exactly the language variables in `vars` set, and the rest unset.
fn with_language_env<T>(vars: &[(&str, &str)], body: impl FnOnce() -> T) -> T {
    let _guard = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    for name in ["TLDR_LANGUAGE", "LANGUAGE", "LANG"] {
        std::env::remove_var(name);
    }
    for (name, value) in vars {
        std::env::set_var(name, value);
    }
    body()
}

/// @AC-020:unit — BR-18: with `TLDR_LANGUAGE=de` and no `--language`, the resolved list starts with `de`.
#[test]
fn ac_020__unit__tldr_language_de_is_first() {
    let languages = with_language_env(&[("TLDR_LANGUAGE", "de")], || resolve_languages(None));

    assert_eq!(languages.first().map(String::as_str), Some("de"));
}

/// @AC-020:unit — BR-18: `pt` is normalised to `pt_PT`; `pt_BR` and `zh_TW` are kept as-is.
#[test]
fn ac_020__unit__pt_normalises_to_pt_pt_and_regional_codes_are_kept() {
    assert_eq!(normalise_language_code("pt"), "pt_PT");
    assert_eq!(normalise_language_code("pt_BR"), "pt_BR");
    assert_eq!(normalise_language_code("zh_TW"), "zh_TW");
}

/// @AC-020:unit — BR-18: `LANG=C` is treated as "no preference", so it contributes no language and
/// only the final `en` fallback remains.
#[test]
fn ac_020__unit__lang_c_contributes_no_language() {
    let languages = with_language_env(&[("LANG", "C")], || resolve_languages(None));

    assert_eq!(languages, vec!["en".to_string()]);
}

/// @AC-020:unit — BR-18: `LANG=POSIX` is treated as "no preference", like `C`.
#[test]
fn ac_020__unit__lang_posix_contributes_no_language() {
    let languages = with_language_env(&[("LANG", "POSIX")], || resolve_languages(None));

    assert_eq!(languages, vec!["en".to_string()]);
}

/// @AC-021:unit — BR-18: `en` is always the final entry of the resolved list.
#[test]
fn ac_021__unit__en_is_always_last() {
    let languages = with_language_env(&[("LANG", "fr_FR.UTF-8")], || resolve_languages(Some("de")));

    assert_eq!(languages.last().map(String::as_str), Some("en"));
    assert_eq!(
        languages,
        vec!["de".to_string(), "fr".to_string(), "en".to_string()]
    );
}

/// @AC-021:unit — BR-18: with no language configured at all, the resolved list is just `en`.
#[test]
fn ac_021__unit__en_is_the_only_language_when_none_is_set() {
    let languages = with_language_env(&[], || resolve_languages(None));

    assert_eq!(languages, vec!["en".to_string()]);
}

/// @AC-021:unit — BR-18: when the user's language is already `en`, `en` appears once, at the end.
#[test]
fn ac_021__unit__en_is_not_duplicated() {
    let languages = with_language_env(&[("TLDR_LANGUAGE", "en")], || resolve_languages(None));

    assert_eq!(languages, vec!["en".to_string()]);
}

/// @AC-022:unit — BR-18: `--language fr` takes priority over `TLDR_LANGUAGE=de`, so `fr` is first.
#[test]
fn ac_022__unit__cli_language_overrides_tldr_language() {
    let languages = with_language_env(&[("TLDR_LANGUAGE", "de")], || resolve_languages(Some("fr")));

    assert_eq!(languages.first().map(String::as_str), Some("fr"));
}

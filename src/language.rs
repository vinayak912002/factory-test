const FALLBACK_LANGUAGE: &str = "en";

/// Resolves the ordered list of language codes to try (BR-18): `--language`, then
/// `TLDR_LANGUAGE`, then `LANGUAGE` entries, then `LANG`. Always ends with `en`.
pub fn resolve_languages(cli_lang: Option<&str>) -> Vec<String> {
    let mut raw: Vec<String> = Vec::new();

    if let Some(value) = cli_lang {
        raw.push(value.to_string());
    }
    if let Some(value) = non_empty_env("TLDR_LANGUAGE") {
        raw.push(value);
    }
    if let Some(value) = non_empty_env("LANGUAGE") {
        raw.extend(value.split(':').map(str::to_string));
    }
    if let Some(value) = non_empty_env("LANG") {
        let base = strip_encoding(&value);
        if base != "C" && base != "POSIX" {
            raw.push(base.to_string());
        }
    }

    let mut languages: Vec<String> = Vec::new();
    for code in raw.iter().filter(|code| !code.is_empty()) {
        let normalised = normalise_language_code(code);
        if !languages.contains(&normalised) {
            languages.push(normalised);
        }
    }
    if !languages.iter().any(|code| code == FALLBACK_LANGUAGE) {
        languages.push(FALLBACK_LANGUAGE.to_string());
    }
    languages
}

/// Strips the encoding suffix and maps a locale code to the language code used by the
/// pages: `pt` becomes `pt_PT`, `pt_PT`/`pt_BR`/`zh_TW` are kept, and anything else is
/// cut to its first two characters.
pub fn normalise_language_code(code: &str) -> String {
    let code = strip_encoding(code);
    match code {
        "pt" => "pt_PT".to_string(),
        "pt_PT" | "pt_BR" | "zh_TW" => code.to_string(),
        _ => code.chars().take(2).collect(),
    }
}

fn strip_encoding(value: &str) -> &str {
    value.split('.').next().unwrap_or(value)
}

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

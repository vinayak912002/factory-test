const ENGLISH: &str = "en";
const NO_PREFERENCE_LOCALES: [&str; 2] = ["C", "POSIX"];

pub fn normalise_language_code(code: &str) -> String {
    let base = code.split('.').next().unwrap_or_default();
    match base {
        "pt" => "pt_PT".to_string(),
        "pt_PT" | "pt_BR" | "zh_TW" => base.to_string(),
        _ => base.split('_').next().unwrap_or_default().to_string(),
    }
}

pub fn resolve_languages(cli_lang: Option<&str>) -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();
    candidates.extend(cli_lang.map(str::to_string));
    candidates.extend(std::env::var("TLDR_LANGUAGE").ok());
    if let Ok(value) = std::env::var("LANGUAGE") {
        candidates.extend(value.split(':').map(str::to_string));
    }
    if let Ok(lang) = std::env::var("LANG") {
        let stripped = lang.split('.').next().unwrap_or_default();
        if !NO_PREFERENCE_LOCALES.contains(&stripped) {
            candidates.push(lang);
        }
    }

    let mut languages: Vec<String> = Vec::new();
    for candidate in candidates {
        let code = normalise_language_code(&candidate);
        if code.is_empty() || code == ENGLISH || languages.contains(&code) {
            continue;
        }
        languages.push(code);
    }
    languages.push(ENGLISH.to_string());
    languages
}

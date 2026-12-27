//! 轻量级 i18n：内嵌 `locales/*.json`，按 `LC_ALL`、`LC_MESSAGES`、`LANG`
//! 自动选择语言，缺省回退英文。

use std::collections::HashMap;
use std::sync::OnceLock;

/// 内嵌语言目录：(locale 标识, JSON 源)。`en` 同时作为回退语言。
const LOCALES: &[(&str, &str)] = &[
    ("en", include_str!("../locales/en.json")),
    ("zh-CN", include_str!("../locales/zh-CN.json")),
    ("zh-TW", include_str!("../locales/zh-TW.json")),
    ("ja", include_str!("../locales/ja.json")),
    ("ko", include_str!("../locales/ko.json")),
    ("fr", include_str!("../locales/fr.json")),
    ("de", include_str!("../locales/de.json")),
    ("it", include_str!("../locales/it.json")),
    ("es", include_str!("../locales/es.json")),
    ("pt", include_str!("../locales/pt.json")),
    ("ru", include_str!("../locales/ru.json")),
    ("ar", include_str!("../locales/ar.json")),
    ("hi", include_str!("../locales/hi.json")),
    ("tr", include_str!("../locales/tr.json")),
    ("nl", include_str!("../locales/nl.json")),
    ("pl", include_str!("../locales/pl.json")),
    ("sv", include_str!("../locales/sv.json")),
    ("da", include_str!("../locales/da.json")),
    ("no", include_str!("../locales/no.json")),
    ("fi", include_str!("../locales/fi.json")),
    ("cs", include_str!("../locales/cs.json")),
    ("el", include_str!("../locales/el.json")),
    ("he", include_str!("../locales/he.json")),
    ("th", include_str!("../locales/th.json")),
    ("vi", include_str!("../locales/vi.json")),
    ("id", include_str!("../locales/id.json")),
    ("uk", include_str!("../locales/uk.json")),
    ("ro", include_str!("../locales/ro.json")),
    ("hu", include_str!("../locales/hu.json")),
    ("bg", include_str!("../locales/bg.json")),
    ("bn", include_str!("../locales/bn.json")),
    ("fa", include_str!("../locales/fa.json")),
    ("ur", include_str!("../locales/ur.json")),
    ("ms", include_str!("../locales/ms.json")),
];

struct Catalog {
    messages: HashMap<String, String>,
    fallback: HashMap<String, String>,
}

static CATALOG: OnceLock<Catalog> = OnceLock::new();

fn catalog() -> &'static Catalog {
    CATALOG.get_or_init(load_catalog)
}

fn parse(json: &str) -> HashMap<String, String> {
    serde_json::from_str(json).expect("invalid embedded locale file")
}

fn catalog_json(locale: &str) -> Option<&'static str> {
    LOCALES
        .iter()
        .find(|(code, _)| *code == locale)
        .map(|(_, json)| *json)
}

fn load_catalog() -> Catalog {
    let locale = detect_locale();
    let fallback = parse(catalog_json("en").expect("missing en locale"));
    let messages = if locale == "en" {
        fallback.clone()
    } else {
        parse(catalog_json(locale).unwrap_or_else(|| {
            catalog_json("en").expect("missing en locale")
        }))
    };
    Catalog { messages, fallback }
}

/// 从 locale 环境变量解析语言。
fn detect_locale() -> &'static str {
    let raw = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|var| std::env::var(var).ok().filter(|v| !v.is_empty()))
        .unwrap_or_default();
    normalize_locale(&raw)
}

fn normalize_locale(raw: &str) -> &'static str {
    let lower = raw.to_ascii_lowercase();
    let base = lower.split(['.', '@']).next().unwrap_or_default();
    let parts: Vec<&str> = base
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .collect();
    let lang = parts.first().copied().unwrap_or_default();
    let region = parts.get(1).copied().unwrap_or_default();
    match lang {
        "zh" => {
            if matches!(region, "tw" | "hk" | "mo") || parts.contains(&"hant") {
                "zh-TW"
            } else {
                "zh-CN"
            }
        }
        "en" => "en",
        "ja" => "ja",
        "ko" => "ko",
        "fr" => "fr",
        "de" => "de",
        "it" => "it",
        "es" => "es",
        "pt" => "pt",
        "ru" => "ru",
        "ar" => "ar",
        "hi" => "hi",
        "tr" => "tr",
        "nl" => "nl",
        "pl" => "pl",
        "sv" => "sv",
        "da" => "da",
        "no" | "nb" | "nn" => "no",
        "fi" => "fi",
        "cs" => "cs",
        "el" => "el",
        "he" | "iw" => "he",
        "th" => "th",
        "vi" => "vi",
        "id" | "in" => "id",
        "uk" => "uk",
        "ro" => "ro",
        "hu" => "hu",
        "bg" => "bg",
        "bn" => "bn",
        "fa" => "fa",
        "ur" => "ur",
        "ms" => "ms",
        _ => "en",
    }
}

/// 翻译指定 key；缺失时回退英文，再回退 key 本身。
pub fn t(key: &'static str) -> &'static str {
    let cat = catalog();
    if let Some(value) = cat.messages.get(key) {
        return value.as_str();
    }
    if let Some(value) = cat.fallback.get(key) {
        return value.as_str();
    }
    key
}

/// 翻译并替换 `{name}` 占位符。
pub fn tf(key: &'static str, vars: &[(&str, &str)]) -> String {
    let mut text = t(key).to_owned();
    for (name, value) in vars {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<&str> {
        let mut out = Vec::new();
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            rest = &rest[start..];
            if let Some(end) = rest.find('}') {
                out.push(&rest[..=end]);
                rest = &rest[end + 1..];
            } else {
                break;
            }
        }
        out.sort_unstable();
        out
    }

    #[test]
    fn normalize_locale_cases() {
        assert_eq!(normalize_locale("zh_CN.UTF-8"), "zh-CN");
        assert_eq!(normalize_locale("zh_SG.UTF-8"), "zh-CN");
        assert_eq!(normalize_locale("zh_TW.UTF-8"), "zh-TW");
        assert_eq!(normalize_locale("zh-Hant-HK"), "zh-TW");
        assert_eq!(normalize_locale("en_US.UTF-8"), "en");
        assert_eq!(normalize_locale("ja_JP.UTF-8"), "ja");
        assert_eq!(normalize_locale("ko_KR.UTF-8"), "ko");
        assert_eq!(normalize_locale("fr_FR.UTF-8"), "fr");
        assert_eq!(normalize_locale("de_DE.UTF-8"), "de");
        assert_eq!(normalize_locale("it_IT.UTF-8"), "it");
        assert_eq!(normalize_locale("es_MX.UTF-8"), "es");
        assert_eq!(normalize_locale("pt_BR.UTF-8"), "pt");
        assert_eq!(normalize_locale("ru_RU.UTF-8"), "ru");
        assert_eq!(normalize_locale("ar_SA.UTF-8"), "ar");
        assert_eq!(normalize_locale("hi_IN.UTF-8"), "hi");
        assert_eq!(normalize_locale("nb_NO.UTF-8"), "no");
        assert_eq!(normalize_locale("iw_IL.UTF-8"), "he");
        assert_eq!(normalize_locale("in_ID.UTF-8"), "id");
        assert_eq!(normalize_locale("bn_BD.UTF-8"), "bn");
        assert_eq!(normalize_locale("fa_IR.UTF-8"), "fa");
        assert_eq!(normalize_locale("ur_PK.UTF-8"), "ur");
        assert_eq!(normalize_locale("ms_MY.UTF-8"), "ms");
        assert_eq!(normalize_locale("C"), "en");
        assert_eq!(normalize_locale(""), "en");
    }

    #[test]
    fn catalogs_have_same_keys_and_placeholders() {
        let en = parse(catalog_json("en").unwrap());
        for (code, json) in LOCALES {
            let messages = parse(json);
            let mut en_keys: Vec<&String> = en.keys().collect();
            let mut keys: Vec<&String> = messages.keys().collect();
            en_keys.sort();
            keys.sort();
            assert_eq!(en_keys, keys, "locale {code} keys mismatch");
            for (key, en_text) in &en {
                let text = &messages[key];
                assert!(!text.trim().is_empty(), "locale {code} key {key} is empty");
                assert_eq!(
                    placeholders(en_text),
                    placeholders(text),
                    "locale {code} key {key} placeholders mismatch"
                );
            }
        }
    }

    #[test]
    fn tf_replaces_placeholders() {
        let text = tf("mark.success", &[("tag", "work"), ("path", "/tmp/work")]);
        assert!(text.contains("work"));
        assert!(text.contains("/tmp/work"));
        assert!(!text.contains("{tag}"));
    }
}

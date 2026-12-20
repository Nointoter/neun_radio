//! Чистые модели каталога и локальной библиотеки.
//!
//! Здесь нет DOM и сети: структуры разбираются из JSON Radio Browser,
//! сериализуются в localStorage и покрываются host-тестами.

use serde::{Deserialize, Deserializer, Serialize};

fn nullable_string<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

fn nullable_i64<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<i64>::deserialize(deserializer)?.unwrap_or(0))
}

/// Станция в том виде, в каком её отдаёт Radio Browser.
///
/// Неизвестные поля ответа игнорируются; `null` в строковых и числовых
/// полях превращается в пустую строку/ноль — API иногда так делает.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Station {
    #[serde(deserialize_with = "nullable_string")]
    pub stationuuid: String,
    #[serde(deserialize_with = "nullable_string")]
    pub name: String,
    #[serde(deserialize_with = "nullable_string")]
    pub url: String,
    #[serde(deserialize_with = "nullable_string")]
    pub url_resolved: String,
    #[serde(deserialize_with = "nullable_string")]
    pub favicon: String,
    #[serde(deserialize_with = "nullable_string")]
    pub tags: String,
    #[serde(deserialize_with = "nullable_string")]
    pub country: String,
    #[serde(deserialize_with = "nullable_string")]
    pub countrycode: String,
    #[serde(deserialize_with = "nullable_string")]
    pub state: String,
    #[serde(deserialize_with = "nullable_string")]
    pub language: String,
    #[serde(deserialize_with = "nullable_string")]
    pub codec: String,
    #[serde(deserialize_with = "nullable_i64")]
    pub bitrate: i64,
    #[serde(deserialize_with = "nullable_i64")]
    pub clickcount: i64,
    #[serde(deserialize_with = "nullable_i64")]
    pub lastcheckok: i64,
    #[serde(deserialize_with = "nullable_i64")]
    pub hls: i64,
}

impl Station {
    /// Устойчивый идентификатор для избранного, истории и сравнения.
    pub fn id(&self) -> &str {
        if self.stationuuid.trim().is_empty() {
            self.url.as_str()
        } else {
            self.stationuuid.as_str()
        }
    }

    /// Предпочитаем уже разрешённый URL, но умеем играть и исходный.
    pub fn best_url(&self) -> &str {
        let resolved = self.url_resolved.trim();
        if resolved.is_empty() {
            self.url.trim()
        } else {
            resolved
        }
    }

    /// HLS в HTMLAudioElement на Windows/Chromium не проигрывается нативно.
    pub fn is_hls(&self) -> bool {
        self.hls != 0 || self.best_url().to_ascii_lowercase().contains(".m3u8")
    }

    pub fn is_playable(&self) -> bool {
        !self.is_hls() && !self.best_url().is_empty()
    }

    /// Теги из строки `a,b, c` — без пустых и дублей, в исходном порядке.
    pub fn tag_list(&self) -> Vec<String> {
        let mut tags: Vec<String> = Vec::new();
        for raw in self.tags.split(',') {
            let tag = raw.trim();
            if !tag.is_empty() && !tags.iter().any(|existing| existing.eq_ignore_ascii_case(tag)) {
                tags.push(tag.to_string());
            }
        }
        tags
    }

    pub fn first_tags(&self, limit: usize) -> Vec<String> {
        self.tag_list().into_iter().take(limit).collect()
    }

    /// Человеческое место: русское название страны по ISO-коду, иначе
    /// название из каталога, иначе нейтральная подпись.
    pub fn place_name(&self) -> String {
        let code = self.countrycode.trim();
        if code.len() == 2 && code.chars().all(|c| c.is_ascii_alphabetic()) {
            let human = country_name(code);
            if !human.is_empty() && !human.eq_ignore_ascii_case(code) {
                return human;
            }
        }
        let country = self.country.trim();
        if !country.is_empty() {
            country.to_string()
        } else {
            "Интернет-радио".to_string()
        }
    }

    /// «MP3 · 128 kbps» (что есть, то и показываем).
    pub fn technical(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        let codec = self.codec.trim();
        if !codec.is_empty() {
            parts.push(codec.to_ascii_uppercase());
        }
        if self.bitrate > 0 {
            parts.push(format!("{} kbps", self.bitrate));
        }
        parts.join(" · ")
    }

    /// Оттенок заглушки логотипа: стабилен для станции и не требует картинки.
    pub fn hue(&self) -> u16 {
        let mut hash: u32 = 2166136261;
        for byte in self.id().bytes() {
            hash ^= byte as u32;
            hash = hash.wrapping_mul(16777619);
        }
        (hash % 360) as u16
    }
}

/// Русское название страны через системный ICU (`Intl.DisplayNames`).
/// На хосте (без браузера) возвращаем ISO-код — это нужно только тестам
/// и `cargo check`; в WASM работает полноценный перевод.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"
export function neunRadioCountryName(code) {
  try {
    const names = new Intl.DisplayNames(['ru'], { type: 'region' });
    return names.of(String(code).toUpperCase()) || String(code).toUpperCase();
  } catch (_) {
    return String(code).toUpperCase();
  }
}
"#)]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = neunRadioCountryName)]
    fn js_country_name(code: &str) -> String;
}

pub fn country_name(code: &str) -> String {
    let code = code.trim();
    #[cfg(target_arch = "wasm32")]
    {
        return js_country_name(code);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        code.to_ascii_uppercase()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub stations: i64,
    pub stations_broken: i64,
    pub tags: i64,
    pub clicks_last_hour: i64,
    pub clicks_last_day: i64,
    pub languages: i64,
    pub countries: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CountryCount {
    #[serde(deserialize_with = "nullable_string")]
    pub name: String,
    #[serde(deserialize_with = "nullable_i64")]
    pub stationcount: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TagCount {
    #[serde(deserialize_with = "nullable_string")]
    pub name: String,
    #[serde(deserialize_with = "nullable_i64")]
    pub stationcount: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryData {
    pub favorites: Vec<Station>,
    pub recent: Vec<Station>,
    pub last_station: Option<Station>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Option<String>,
    pub volume: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: None,
            volume: 0.78,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeCache {
    pub stats: Option<Stats>,
    pub top: Vec<Station>,
    pub countries: Vec<CountryCount>,
    pub tags: Vec<TagCount>,
}

/// «69 789»: тонкие неразрывные пробелы между разрядами.
pub fn format_count(value: i64) -> String {
    let negative = value < 0;
    let digits = value.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if negative {
        out.push('−');
    }
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push('\u{202F}');
        }
        out.push(ch);
    }
    out
}

/// Русское склонение: `plural_ru(2, "станция", "станции", "станций")`.
pub fn plural_ru(value: i64, one: &str, few: &str, many: &str) -> String {
    let n = value.unsigned_abs() % 100;
    let form = if (11..=14).contains(&n) {
        many
    } else {
        match n % 10 {
            1 => one,
            2..=4 => few,
            _ => many,
        }
    };
    format!("{} {form}", format_count(value))
}

pub fn stations_plural(count: usize) -> String {
    plural_ru(count as i64, "станция", "станции", "станций")
}

/// Английский тег из каталога — с заглавной буквы для человеческого вида.
pub fn capitalize_tag(tag: &str) -> String {
    let mut chars = tag.trim().chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nullable_station_json() {
        let raw = r#"[{
            "stationuuid":"abc-123","name":"Радио Тест","url":"http://old.example/stream",
            "url_resolved":"https://new.example/stream","favicon":null,"tags":"jazz, Jazz, swing",
            "country":"The Netherlands","countrycode":"NL","state":null,"language":"dutch",
            "codec":"MP3","bitrate":128,"clickcount":42,"lastcheckok":1,"hls":0,
            "votes":null,"homepage":"https://example.test","geo_lat":null
        }]"#;
        let list: Vec<Station> = serde_json::from_str(raw).expect("station json");
        let station = &list[0];
        assert_eq!(station.id(), "abc-123");
        assert_eq!(station.name, "Радио Тест");
        assert_eq!(station.best_url(), "https://new.example/stream");
        assert_eq!(station.favicon, "");
        assert_eq!(station.state, "");
        assert_eq!(station.tag_list(), vec!["jazz", "swing"]);
        assert!(station.is_playable());
        assert_eq!(station.technical(), "MP3 · 128 kbps");
    }

    #[test]
    fn missing_fields_and_null_numbers_are_safe() {
        let station: Station =
            serde_json::from_str(r#"{"name":"Без UUID","url":null,"bitrate":null}"#)
                .expect("minimal station");
        assert_eq!(station.stationuuid, "");
        assert_eq!(station.id(), "");
        assert_eq!(station.bitrate, 0);
        assert_eq!(station.best_url(), "");
        assert!(!station.is_playable());
        assert_eq!(station.technical(), "");
        assert_eq!(station.place_name(), "Интернет-радио");
    }

    #[test]
    fn id_falls_back_to_stream_url_without_uuid() {
        let station = Station {
            name: "Старая".into(),
            url: "https://legacy.example/live".into(),
            ..Station::default()
        };
        assert_eq!(station.id(), "https://legacy.example/live");
        assert_eq!(station.hue(), station.hue());
    }

    #[test]
    fn hls_and_m3u8_are_not_native_playable() {
        let flagged = Station {
            hls: 1,
            url: "https://example.test/live".into(),
            ..Station::default()
        };
        let by_ext = Station {
            url_resolved: "https://example.test/radio.M3U8?token=1".into(),
            ..Station::default()
        };
        let mp3 = Station {
            url: "https://example.test/live.mp3".into(),
            lastcheckok: 1,
            ..Station::default()
        };
        assert!(!flagged.is_playable());
        assert!(!by_ext.is_playable());
        assert!(mp3.is_playable());
    }

    #[test]
    fn fallback_url_prefers_original_when_resolved_is_empty() {
        let station = Station {
            url: " https://fallback.example/live ".into(),
            url_resolved: "   ".into(),
            ..Station::default()
        };
        assert_eq!(station.best_url(), "https://fallback.example/live");
    }

    #[test]
    fn place_name_uses_country_text_without_valid_code() {
        let station = Station {
            country: "Европа".into(),
            countrycode: "".into(),
            ..Station::default()
        };
        assert_eq!(station.place_name(), "Европа");
    }

    #[test]
    fn formats_counts_with_narrow_spaces() {
        assert_eq!(format_count(0), "0");
        assert_eq!(format_count(999), "999");
        assert_eq!(format_count(1000), "1\u{202F}000");
        assert_eq!(format_count(69789), "69\u{202F}789");
        assert_eq!(format_count(-1234), "−1\u{202F}234");
    }

    #[test]
    fn plural_rules_for_russian() {
        assert_eq!(plural_ru(1, "станция", "станции", "станций"), "1 станция");
        assert_eq!(plural_ru(2, "станция", "станции", "станций"), "2 станции");
        assert_eq!(plural_ru(5, "станция", "станции", "станций"), "5 станций");
        assert_eq!(plural_ru(11, "станция", "станции", "станций"), "11 станций");
        assert_eq!(plural_ru(12, "станция", "станции", "станций"), "12 станций");
        assert_eq!(plural_ru(21, "станция", "станции", "станций"), "21 станция");
        assert_eq!(plural_ru(22, "станция", "станции", "станций"), "22 станции");
        assert_eq!(plural_ru(112, "станция", "станции", "станций"), "112 станций");
    }

    #[test]
    fn capitalizes_tag_without_touching_rest() {
        assert_eq!(capitalize_tag("jazz"), "Jazz");
        assert_eq!(capitalize_tag("r&b"), "R&b");
        assert_eq!(capitalize_tag("  "), "");
    }
}

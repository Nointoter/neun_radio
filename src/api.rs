//! Тонкий клиент публичного API Radio Browser.
//!
//! Браузерный fetch живёт только на `wasm32`; на хосте остаются заглушки,
//! чтобы `cargo check --workspace` и тесты чистых функций работали без сети.

use crate::model::{CountryCount, Station, Stats, TagCount};
#[cfg(target_arch = "wasm32")]
use serde::Deserialize;

/// Склеивает базу узла и путь API ровно с одним слэшем.
pub fn join_url(base: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

/// Процентное кодирование сегмента пути: оставляем только RFC 3986 unreserved.
pub fn encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len() * 3);
    for byte in value.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(*byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Убираем неподдерживаемый HLS, пустые имена и дубли, сохраняя порядок API.
fn prepare_stations(mut list: Vec<Station>) -> Vec<Station> {
    let mut seen = std::collections::HashSet::new();
    list.retain(|station| {
        station.is_playable()
            && !station.name.trim().is_empty()
            && seen.insert(station.id().to_string())
    });
    list
}

fn path_search(query: &str) -> String {
    format!(
        "json/stations/byname/{}?order=clickcount&reverse=true&hidebroken=true&limit=48",
        encode_component(query)
    )
}

fn path_country(code: &str) -> String {
    format!(
        "json/stations/bycountrycodeexact/{}?order=clickcount&reverse=true&hidebroken=true&limit=80",
        encode_component(code)
    )
}

fn path_tag(tag: &str) -> String {
    format!(
        "json/stations/bytagexact/{}?order=clickcount&reverse=true&hidebroken=true&limit=80",
        encode_component(tag)
    )
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use gloo_net::http::Request;
    use gloo_timers::future::TimeoutFuture;
    use std::cell::Cell;
    use wasm_bindgen::JsCast;

    /// Сначала общий балансировщик, затем известные публичные узлы.
    /// Рабочий узел запоминается на время сессии.
    const BASES: [&str; 3] = [
        "https://all.api.radio-browser.info",
        "https://de1.api.radio-browser.info",
        "https://fi1.api.radio-browser.info",
    ];
    /// После холодного старта WebView2 первый DNS-запрос иногда не успевает.
    /// Три круга с паузами лечат такой кратковременный сбой без участия пользователя.
    const ROUNDS: usize = 3;

    thread_local! {
        static BASE_INDEX: Cell<usize> = const { Cell::new(0) };
    }

    fn js_error(error: wasm_bindgen::JsValue) -> String {
        if let Some(text) = error.as_string() {
            return text;
        }
        if let Ok(error) = error.clone().dyn_into::<js_sys::Error>() {
            return String::from(error.message());
        }
        "неизвестная ошибка".to_string()
    }

    /// На Android каталог идёт через Rust: системный WebView не всегда
    /// завершает TLS-рукопожатие с Radio Browser. Десктопный путь не меняем.
    fn use_native_catalog() -> bool {
        js_sys::eval(
            "Boolean(window.__TAURI_INTERNALS__ && \
             typeof window.__TAURI_INTERNALS__.invoke === 'function' && \
             /Android/i.test(navigator.userAgent))",
        )
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
    }

    async fn native_get_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
        let quoted =
            serde_json::to_string(path).map_err(|error| format!("Путь каталога: {error}"))?;
        let script =
            format!("window.__TAURI_INTERNALS__.invoke('radio_api_json', {{ path: {quoted} }})");
        let promise = js_sys::eval(&script)
            .map_err(|error| format!("Не удалось вызвать каталог: {}", js_error(error)))?;
        let promise: js_sys::Promise = promise
            .dyn_into()
            .map_err(|_| "Tauri не вернул Promise каталога.".to_string())?;
        let value = wasm_bindgen_futures::JsFuture::from(promise)
            .await
            .map_err(|error| format!("Нет связи с каталогом Radio Browser: {}", js_error(error)))?;
        let text = value
            .as_string()
            .ok_or_else(|| "Каталог вернул ответ не в виде JSON-текста.".to_string())?;
        serde_json::from_str(&text)
            .map_err(|error| format!("Не удалось разобрать ответ каталога: {error}"))
    }

    async fn get_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
        if use_native_catalog() {
            return native_get_json(path).await;
        }

        let start = BASE_INDEX.with(|cell| cell.get());
        let mut last_error = String::from("Нет связи с каталогом Radio Browser.");

        for round in 0..ROUNDS {
            for offset in 0..BASES.len() {
                let index = (start + offset) % BASES.len();
                let url = join_url(BASES[index], path);
                let response = Request::get(&url)
                    .header("Accept", "application/json")
                    .send()
                    .await;

                let response = match response {
                    Ok(response) => response,
                    Err(error) => {
                        last_error = format!("Нет связи с каталогом Radio Browser: {error}");
                        continue;
                    }
                };

                let status = response.status();
                if !(200..300).contains(&status) {
                    last_error = if status == 429 {
                        "Каталог перегружен запросами. Попробуйте через минуту.".to_string()
                    } else {
                        format!("Каталог Radio Browser ответил ошибкой {status}.")
                    };
                    continue;
                }

                match response.json::<T>().await {
                    Ok(value) => {
                        BASE_INDEX.with(|cell| cell.set(index));
                        return Ok(value);
                    }
                    Err(error) => {
                        last_error = format!("Не удалось разобрать ответ каталога: {error}");
                    }
                }
            }
            if round + 1 < ROUNDS {
                TimeoutFuture::new(if round == 0 { 350 } else { 900 }).await;
            }
        }

        Err(last_error)
    }

    pub async fn stats() -> Result<Stats, String> {
        get_json("json/stats").await
    }

    pub async fn top_stations() -> Result<Vec<Station>, String> {
        let list: Vec<Station> = get_json("json/stations/topclick/18?hidebroken=true").await?;
        Ok(prepare_stations(list))
    }

    pub async fn countries() -> Result<Vec<CountryCount>, String> {
        let mut list: Vec<CountryCount> = get_json("json/countrycodes").await?;
        list.retain(|item| item.stationcount > 0 && !item.name.trim().is_empty());
        list.sort_by(|a, b| b.stationcount.cmp(&a.stationcount));
        Ok(list)
    }

    pub async fn tags() -> Result<Vec<TagCount>, String> {
        let mut list: Vec<TagCount> =
            get_json("json/tags?order=stationcount&reverse=true&limit=28").await?;
        list.retain(|item| item.stationcount > 0 && !item.name.trim().is_empty());
        list.sort_by(|a, b| b.stationcount.cmp(&a.stationcount));
        Ok(list)
    }

    pub async fn search_by_name(query: &str) -> Result<Vec<Station>, String> {
        let list: Vec<Station> = get_json(&path_search(query.trim())).await?;
        Ok(prepare_stations(list))
    }

    pub async fn stations_by_country(code: &str) -> Result<Vec<Station>, String> {
        let list: Vec<Station> = get_json(&path_country(code.trim())).await?;
        Ok(prepare_stations(list))
    }

    pub async fn stations_by_tag(tag: &str) -> Result<Vec<Station>, String> {
        let list: Vec<Station> = get_json(&path_tag(tag.trim())).await?;
        Ok(prepare_stations(list))
    }

    #[derive(Deserialize)]
    struct UrlInfo {
        #[serde(default)]
        ok: bool,
        #[serde(default)]
        url: String,
    }

    /// `/json/url/{uuid}` засчитывает клик и возвращает актуальный адрес потока.
    pub async fn station_url(uuid: &str) -> Result<String, String> {
        let info: UrlInfo = get_json(&format!("json/url/{}", encode_component(uuid))).await?;
        if info.ok && !info.url.trim().is_empty() {
            Ok(info.url)
        } else {
            Err("Станция не отдала адрес потока.".to_string())
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;

    const OFF_WASM: &str = "Сеть Radio Browser доступна только в браузерной сборке.";

    pub async fn stats() -> Result<Stats, String> {
        Err(OFF_WASM.to_string())
    }
    pub async fn top_stations() -> Result<Vec<Station>, String> {
        Err(OFF_WASM.to_string())
    }
    pub async fn countries() -> Result<Vec<CountryCount>, String> {
        Err(OFF_WASM.to_string())
    }
    pub async fn tags() -> Result<Vec<TagCount>, String> {
        Err(OFF_WASM.to_string())
    }
    pub async fn search_by_name(_query: &str) -> Result<Vec<Station>, String> {
        Err(OFF_WASM.to_string())
    }
    pub async fn stations_by_country(_code: &str) -> Result<Vec<Station>, String> {
        Err(OFF_WASM.to_string())
    }
    pub async fn stations_by_tag(_tag: &str) -> Result<Vec<Station>, String> {
        Err(OFF_WASM.to_string())
    }
    pub async fn station_url(_uuid: &str) -> Result<String, String> {
        Err(OFF_WASM.to_string())
    }
}

pub use imp::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_path_segments() {
        assert_eq!(encode_component("Jazz"), "Jazz");
        assert_eq!(encode_component("jazz & blues"), "jazz%20%26%20blues");
        assert_eq!(encode_component("a/b?c=d"), "a%2Fb%3Fc%3Dd");
        assert_eq!(encode_component("Радио"), "%D0%A0%D0%B0%D0%B4%D0%B8%D0%BE");
    }

    #[test]
    fn joins_base_and_path_with_exactly_one_slash() {
        assert_eq!(
            join_url("https://all.api.radio-browser.info", "json/stats"),
            "https://all.api.radio-browser.info/json/stats"
        );
        assert_eq!(
            join_url("https://de1.api.radio-browser.info/", "/json/tags?limit=1"),
            "https://de1.api.radio-browser.info/json/tags?limit=1"
        );
    }

    #[test]
    fn search_path_is_encoded_and_limited() {
        let path = path_search("jazz & blues");
        assert!(path.starts_with("json/stations/byname/jazz%20%26%20blues?"));
        assert!(path.contains("hidebroken=true"));
        assert!(path.contains("limit=48"));
    }

    #[test]
    fn country_and_tag_paths_use_exact_endpoints() {
        let country = path_country("DE");
        assert!(country.starts_with("json/stations/bycountrycodeexact/DE?"));
        let tag = path_tag("hip hop");
        assert!(tag.starts_with("json/stations/bytagexact/hip%20hop?"));
        assert!(tag.contains("limit=80"));
    }

    #[test]
    fn prepare_removes_hls_broken_and_duplicates() {
        let make = |id: &str, name: &str, url: &str, hls: i64| Station {
            stationuuid: id.into(),
            name: name.into(),
            url: url.into(),
            hls,
            ..Station::default()
        };
        let list = vec![
            make("1", "One", "https://one.test/live", 0),
            make("1", "One duplicate", "https://one.test/live2", 0),
            make("2", "HLS", "https://two.test/live", 1),
            make("3", "", "https://three.test/live", 0),
            make("4", "Four", "https://four.test/live.m3u8", 0),
            make("5", "Five", "https://five.test/live", 0),
        ];
        let cleaned = prepare_stations(list);
        let names: Vec<&str> = cleaned.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, vec!["One", "Five"]);
    }
}

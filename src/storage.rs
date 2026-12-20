//! localStorage и тема документа. На хосте — безопасные заглушки.

use crate::model::{HomeCache, LibraryData, Settings};
use serde::de::DeserializeOwned;
use serde::Serialize;

pub const SETTINGS_KEY: &str = "neun-radio:settings:v1";
pub const LIBRARY_KEY: &str = "neun-radio:library:v1";
pub const CACHE_KEY: &str = "neun-radio:cache:v1";

#[cfg(target_arch = "wasm32")]
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn storage_get(_key: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        return local_storage()?.get_item(_key).ok()?;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

pub fn storage_set(_key: &str, _value: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = local_storage() {
        let _ = storage.set_item(_key, _value);
    }
}

fn load_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    let raw = storage_get(key)?;
    serde_json::from_str(&raw).ok()
}

fn save_json<T: Serialize>(key: &str, value: &T) {
    if let Ok(raw) = serde_json::to_string(value) {
        storage_set(key, &raw);
    }
}

pub fn load_settings() -> Settings {
    load_json::<Settings>(SETTINGS_KEY).unwrap_or_default()
}

pub fn save_settings(settings: &Settings) {
    save_json(SETTINGS_KEY, settings);
}

pub fn load_library() -> LibraryData {
    load_json::<LibraryData>(LIBRARY_KEY).unwrap_or_default()
}

pub fn save_library(library: &LibraryData) {
    save_json(LIBRARY_KEY, library);
}

pub fn load_cache() -> Option<HomeCache> {
    load_json::<HomeCache>(CACHE_KEY)
}

pub fn save_cache(cache: &HomeCache) {
    save_json(CACHE_KEY, cache);
}

/// Тема, уже применённая до отрисовки inline-скриптом из index.html.
pub fn initial_theme() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(root) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element())
            .and_then(|element| element.get_attribute("data-theme"))
        {
            if root == "light" || root == "dark" {
                return root;
            }
        }
    }
    "dark".to_string()
}

pub fn apply_theme(theme: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = theme;
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        if let Some(document) = window.document() {
            if let Some(root) = document.document_element() {
                let _ = root.set_attribute("data-theme", theme);
            }
            if let Ok(Some(meta)) = document.query_selector("meta[name=\"theme-color\"]") {
                let color = if theme == "light" { "#f4efe7" } else { "#0b0c12" };
                let _ = meta.set_attribute("content", color);
            }
        }
    }
}

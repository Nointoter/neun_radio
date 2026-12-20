//! Состояние приложения и все пользовательские действия.
//!
//! `AppState` — Copy-набор `RwSignal`, который кладётся в контекст Leptos.
//! Сетевые и медиа-операции запускаются отсюда, поэтому UI-компоненты
//! остаются декларативными и не держат собственной логики.

use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::model::{HomeCache, LibraryData, Settings, Station, Stats, CountryCount, TagCount};
use crate::{api, audio, storage};
use crate::audio::AudioHandlers;

const STREAM_ERROR: &str =
    "Поток не отвечает. Возможно, станция сейчас недоступна — попробуйте другую.";
const TIMEOUT_ERROR: &str =
    "Станция не ответила вовремя. Возможно, она сейчас недоступна — попробуйте другую.";
const INTERRUPTED_ERROR: &str = "Поток оборвался. Попробуйте другую станцию.";
const UNSUPPORTED_ERROR: &str =
    "Формат этого потока пока не поддерживается. Попробуйте MP3 или AAC.";
const HLS_ERROR: &str = "Этот поток использует HLS и пока не поддерживается в neunRadio.";
const HOME_EMPTY: &str = "Каталог вернул пустой список станций. Попробуйте обновить.";
const RECENT_LIMIT: usize = 24;
const SEARCH_DEBOUNCE_MS: u32 = 320;

static SEARCH_SEQ: AtomicU32 = AtomicU32::new(0);
static BROWSE_SEQ: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Discover,
    Search,
    Favorites,
    Recent,
}

#[derive(Clone, PartialEq, Debug)]
pub enum PlayerStatus {
    Idle,
    Loading,
    Playing,
    Paused,
    Error(String),
}

#[derive(Clone, PartialEq, Debug)]
pub enum BrowseKind {
    Country { code: String, name: String },
    Tag(String),
}

#[derive(Clone, PartialEq, Debug)]
pub struct BrowseView {
    pub kind: BrowseKind,
    pub stations: Vec<Station>,
    pub loading: bool,
    pub error: Option<String>,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub screen: RwSignal<Screen>,
    pub theme: RwSignal<String>,
    pub volume: RwSignal<f64>,

    pub favorites: RwSignal<Vec<Station>>,
    pub recent: RwSignal<Vec<Station>>,

    pub current: RwSignal<Option<Station>>,
    pub status: RwSignal<PlayerStatus>,

    pub stats: RwSignal<Option<Stats>>,
    pub top: RwSignal<Vec<Station>>,
    pub countries: RwSignal<Vec<CountryCount>>,
    pub tags: RwSignal<Vec<TagCount>>,
    pub home_loading: RwSignal<bool>,
    pub home_error: RwSignal<Option<String>>,

    pub query: RwSignal<String>,
    pub search_results: RwSignal<Vec<Station>>,
    pub search_loading: RwSignal<bool>,
    pub search_error: RwSignal<Option<String>>,
    pub search_ran: RwSignal<bool>,

    pub browse: RwSignal<Option<BrowseView>>,

}

impl AppState {
    pub fn new() -> Self {
        let settings = storage::load_settings();
        let library = storage::load_library();
        let cached = storage::load_cache();

        let theme = settings
            .theme
            .as_deref()
            .filter(|value| *value == "light" || *value == "dark")
            .map(str::to_string)
            .unwrap_or_else(storage::initial_theme);
        storage::apply_theme(&theme);

        let volume = if settings.volume.is_finite() {
            settings.volume.clamp(0.0, 1.0)
        } else {
            0.78
        };

        let has_last = library.last_station.is_some();
        let has_cached_top = cached.as_ref().is_some_and(|cache| !cache.top.is_empty());

        let state = Self {
            screen: RwSignal::new(Screen::Discover),
            theme: RwSignal::new(theme),
            volume: RwSignal::new(volume),
            favorites: RwSignal::new(library.favorites),
            recent: RwSignal::new(library.recent),
            current: RwSignal::new(library.last_station),
            status: RwSignal::new(if has_last {
                PlayerStatus::Paused
            } else {
                PlayerStatus::Idle
            }),
            stats: RwSignal::new(cached.as_ref().and_then(|cache| cache.stats.clone())),
            top: RwSignal::new(
                cached
                    .as_ref()
                    .map(|cache| cache.top.clone())
                    .unwrap_or_default(),
            ),
            countries: RwSignal::new(
                cached
                    .as_ref()
                    .map(|cache| cache.countries.clone())
                    .unwrap_or_default(),
            ),
            tags: RwSignal::new(
                cached
                    .as_ref()
                    .map(|cache| cache.tags.clone())
                    .unwrap_or_default(),
            ),
            home_loading: RwSignal::new(!has_cached_top),
            home_error: RwSignal::new(None),
            query: RwSignal::new(String::new()),
            search_results: RwSignal::new(Vec::new()),
            search_loading: RwSignal::new(false),
            search_error: RwSignal::new(None),
            search_ran: RwSignal::new(false),
            browse: RwSignal::new(None),
        };

        state.init_audio();
        state.load_home(false);
        state
    }

    fn init_audio(self) {
        let status = self.status;
        let current = self.current;

        let handlers = AudioHandlers {
            on_playing: Rc::new(move || {
                if current.with_untracked(|station| station.is_some()) {
                    status.set(PlayerStatus::Playing);
                }
            }),
            on_waiting: Rc::new(move || {
                if current.with_untracked(|station| station.is_some())
                    && status.get_untracked() == PlayerStatus::Playing
                {
                    status.set(PlayerStatus::Loading);
                }
            }),
            on_error: Rc::new(move |reason: String| {
                if current.with_untracked(|station| station.is_some())
                    && !matches!(
                        status.get_untracked(),
                        PlayerStatus::Paused | PlayerStatus::Idle
                    )
                {
                    let message = match reason.as_str() {
                        "timeout" => TIMEOUT_ERROR,
                        "unsupported" => UNSUPPORTED_ERROR,
                        "ended" | "decode" => INTERRUPTED_ERROR,
                        "autoplay" => "Не удалось запустить звук. Нажмите кнопку ещё раз.",
                        _ => STREAM_ERROR,
                    };
                    status.set(PlayerStatus::Error(message.to_string()));
                }
            }),
        };

        audio::init(handlers);
        audio::set_volume(self.volume.get_untracked());
    }

    // --- Навигация ---------------------------------------------------------

    pub fn navigate(self, screen: Screen) {
        if screen == Screen::Discover {
            self.browse.set(None);
            BROWSE_SEQ.fetch_add(1, Ordering::SeqCst);
        }
        self.screen.set(screen);

        // Пользователь набрал запрос в hero, но нажал «Поиск» в меню.
        if screen == Screen::Search
            && !self.query.get_untracked().trim().is_empty()
            && !self.search_ran.get_untracked()
            && !self.search_loading.get_untracked()
        {
            let query = self.query.get_untracked();
            self.search_now(&query, false);
        }
    }

    // --- Главная -----------------------------------------------------------

    /// Загружает четыре независимых блока каталога. Кэш показывается сразу,
    /// сеть обновляет его в фоне; ошибка заменяет контент только если его нет.
    pub fn load_home(self, _refresh: bool) {
        self.home_loading
            .set(self.top.get_untracked().is_empty());
        self.home_error.set(None);

        spawn_local(async move {
            let (stats_result, top_result, countries_result, tags_result) = futures::join!(
                api::stats(),
                api::top_stations(),
                api::countries(),
                api::tags()
            );

            match stats_result {
                Ok(stats) => self.stats.set(Some(stats)),
                Err(_) => {}
            }

            match top_result {
                Ok(list) if !list.is_empty() => {
                    self.top.set(list);
                    self.home_error.set(None);
                }
                Ok(_) => {
                    if self.top.with_untracked(|list| list.is_empty()) {
                        self.home_error.set(Some(HOME_EMPTY.to_string()));
                    }
                }
                Err(message) => {
                    if self.top.with_untracked(|list| list.is_empty()) {
                        self.home_error.set(Some(message));
                    }
                }
            }

            if let Ok(list) = countries_result {
                if !list.is_empty() {
                    self.countries.set(list);
                }
            }
            if let Ok(list) = tags_result {
                if !list.is_empty() {
                    self.tags.set(list);
                }
            }

            self.home_loading.set(false);

            let cache = HomeCache {
                stats: self.stats.get_untracked(),
                top: self.top.get_untracked(),
                countries: self.countries.get_untracked(),
                tags: self.tags.get_untracked(),
            };
            if !cache.top.is_empty() {
                storage::save_cache(&cache);
            }
        });
    }

    // --- Подборки по стране и жанру ---------------------------------------

    pub fn open_country(self, code: &str, name: &str) {
        self.screen.set(Screen::Discover);
        self.start_browse(BrowseKind::Country {
            code: code.to_string(),
            name: name.to_string(),
        });
    }

    pub fn open_tag(self, tag: &str) {
        self.screen.set(Screen::Discover);
        self.start_browse(BrowseKind::Tag(tag.to_string()));
    }

    fn start_browse(self, kind: BrowseKind) {
        let sequence = BROWSE_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
        self.browse.set(Some(BrowseView {
            kind: kind.clone(),
            stations: Vec::new(),
            loading: true,
            error: None,
        }));

        spawn_local(async move {
            let result = match &kind {
                BrowseKind::Country { code, .. } => api::stations_by_country(code).await,
                BrowseKind::Tag(tag) => api::stations_by_tag(tag).await,
            };

            if BROWSE_SEQ.load(Ordering::SeqCst) != sequence {
                return;
            }

            self.browse.update(|slot| {
                if let Some(view) = slot {
                    view.loading = false;
                    match result {
                        Ok(list) => {
                            view.stations = list;
                            view.error = None;
                        }
                        Err(message) => {
                            view.error = Some(message);
                        }
                    }
                }
            });
        });
    }

    pub fn close_browse(self) {
        BROWSE_SEQ.fetch_add(1, Ordering::SeqCst);
        self.browse.set(None);
    }

    pub fn browse_retry(self) {
        if let Some(view) = self.browse.get_untracked() {
            self.start_browse(view.kind);
        }
    }

    pub fn play_random(self) {
        let mut pool: Vec<Station> = self.top.get_untracked();
        if pool.is_empty() {
            pool = self.recent.get_untracked();
        }
        if pool.is_empty() {
            pool = self.favorites.get_untracked();
        }
        pool.retain(Station::is_playable);

        let current_id = self.current.get_untracked().map(|station| station.id().to_string());
        if let Some(id) = current_id {
            if pool.len() > 1 {
                pool.retain(|station| station.id() != id);
            }
        }
        if pool.is_empty() {
            return;
        }
        let index = (js_sys::Math::random() * pool.len() as f64).floor() as usize;
        if let Some(station) = pool.get(index.min(pool.len() - 1)).cloned() {
            self.play_station(station);
        }
    }

    // --- Поиск -------------------------------------------------------------

    /// Вызывается из формы героя: сразу переключает экран и запускает запрос.
    pub fn submit_search(self) {
        self.screen.set(Screen::Search);
        let query = self.query.get_untracked();
        self.search_now(&query, false);
    }

    /// Ввод в поле на странице поиска: обновить строку и запустить debounce.
    pub fn on_query_input(self, value: String) {
        self.query.set(value.clone());
        if self.screen.get_untracked() == Screen::Search {
            self.search_now(&value, true);
        }
    }

    fn search_now(self, query: &str, debounce: bool) {
        let query = query.trim().to_string();
        let sequence = SEARCH_SEQ.fetch_add(1, Ordering::SeqCst) + 1;

        if query.is_empty() {
            self.search_results.set(Vec::new());
            self.search_error.set(None);
            self.search_loading.set(false);
            self.search_ran.set(false);
            return;
        }

        self.search_loading.set(true);
        self.search_error.set(None);
        self.search_ran.set(false);

        spawn_local(async move {
            if debounce {
                sleep_ms(SEARCH_DEBOUNCE_MS).await;
            }
            if SEARCH_SEQ.load(Ordering::SeqCst) != sequence {
                return;
            }

            let result = api::search_by_name(&query).await;
            if SEARCH_SEQ.load(Ordering::SeqCst) != sequence {
                return;
            }

            self.search_loading.set(false);
            self.search_ran.set(true);
            match result {
                Ok(list) => {
                    self.search_results.set(list);
                    self.search_error.set(None);
                }
                Err(message) => {
                    self.search_results.set(Vec::new());
                    self.search_error.set(Some(message));
                }
            }
        });
    }

    pub fn search_retry(self) {
        let query = self.query.get_untracked();
        self.search_now(&query, false);
    }

    /// Сбросить поиск, не меняя экран: используется кнопкой «Очистить» в пустой выдаче.
    pub fn clear_search(self) {
        SEARCH_SEQ.fetch_add(1, Ordering::SeqCst);
        self.query.set(String::new());
        self.search_results.set(Vec::new());
        self.search_loading.set(false);
        self.search_error.set(None);
        self.search_ran.set(false);
    }

    // --- Библиотека и настройки -------------------------------------------

    fn persist_library(self) {
        storage::save_library(&LibraryData {
            favorites: self.favorites.get_untracked(),
            recent: self.recent.get_untracked(),
            last_station: self.current.get_untracked(),
        });
    }

    fn persist_settings(self) {
        storage::save_settings(&Settings {
            theme: Some(self.theme.get_untracked()),
            volume: self.volume.get_untracked(),
        });
    }

    pub fn toggle_favorite(self, station: &Station) {
        self.favorites.update(|list| {
            if let Some(position) = list.iter().position(|item| item.id() == station.id()) {
                list.remove(position);
            } else {
                list.insert(0, station.clone());
            }
        });
        self.persist_library();
    }

    pub fn clear_recent(self) {
        self.recent.set(Vec::new());
        self.persist_library();
    }

    fn remember_recent(self, station: &Station) {
        self.recent.update(|list| {
            list.retain(|item| item.id() != station.id());
            list.insert(0, station.clone());
            list.truncate(RECENT_LIMIT);
        });
        self.persist_library();
    }

    pub fn toggle_theme(self) {
        let next = if self.theme.get_untracked() == "light" {
            "dark"
        } else {
            "light"
        };
        self.theme.set(next.to_string());
        storage::apply_theme(next);
        self.persist_settings();
    }

    pub fn set_volume(self, volume: f64) {
        let volume = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.volume.set(volume);
        audio::set_volume(volume);
        self.persist_settings();
    }

    // --- Плеер -------------------------------------------------------------

    /// Обработчик клика по карточке: та же станция управляет паузой,
    /// другая — заменяет источник. Всё в одном синхронном вызове до await.
    pub fn play_station(self, station: Station) {
        let same = self
            .current
            .with_untracked(|current| current.as_ref().is_some_and(|item| item.id() == station.id()));

        if same {
            match self.status.get_untracked() {
                PlayerStatus::Playing | PlayerStatus::Loading => {
                    self.pause();
                    return;
                }
                PlayerStatus::Error(_) => {
                    self.play_fresh(station);
                    return;
                }
                PlayerStatus::Idle => {}
                // После паузы MSE-сессия закрыта. Радиоэфир — не файл:
                // при возврате честнее подключиться к актуальному потоку.
                PlayerStatus::Paused => {
                    self.play_fresh(station);
                    return;
                }
            }
        }
        self.play_fresh(station);
    }

    fn play_fresh(self, station: Station) {
        let url = station.best_url().to_string();
        let invalid = url.is_empty() || station.is_hls();

        self.current.set(Some(station.clone()));
        self.remember_recent(&station);

        if invalid {
            self.status.set(PlayerStatus::Error(HLS_ERROR.to_string()));
            return;
        }

        let id = station.id().to_string();
        self.status.set(PlayerStatus::Loading);

        // Сначала запускаем звук (user gesture ещё активен), затем
        // fire-and-forget уведомляет каталог о клике.
        audio::load_and_play(&url);
        spawn_local(async move {
            let _ = api::station_url(&id).await;
        });
    }

    pub fn pause(self) {
        if self.current.with_untracked(|station| station.is_some()) {
            // Ставим статус до события pause, чтобы обработчик не спорил.
            self.status.set(PlayerStatus::Paused);
            audio::pause();
        }
    }

    pub fn toggle_play(self) {
        let Some(station) = self.current.get_untracked() else {
            return;
        };
        match self.status.get_untracked() {
            PlayerStatus::Playing | PlayerStatus::Loading => self.pause(),
            PlayerStatus::Error(_) => self.play_fresh(station),
            PlayerStatus::Idle | PlayerStatus::Paused => self.play_fresh(station),
        }
    }

}

#[cfg(target_arch = "wasm32")]
async fn sleep_ms(ms: u32) {
    gloo_timers::future::TimeoutFuture::new(ms).await;
}

#[cfg(not(target_arch = "wasm32"))]
async fn sleep_ms(_ms: u32) {}

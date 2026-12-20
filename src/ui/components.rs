//! Переиспользуемые элементы: логотип станции, флаг, карточка, скелетоны.

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlImageElement;

use super::icons::{IconName, icon};
use crate::model::Station;
use crate::state::{AppState, PlayerStatus};

/// Картинка не загрузилась — прячем её, остаётся градиентная заглушка.
pub fn hide_broken_image(event: web_sys::ErrorEvent) {
    if let Some(target) = event.target() {
        if let Ok(image) = target.dyn_into::<HtmlImageElement>() {
            image.set_hidden(true);
        }
    }
}

fn normalized_image_url(raw: &str) -> String {
    let url = raw.trim();
    if let Some(rest) = url.strip_prefix("//") {
        format!("https://{rest}")
    } else {
        url.to_string()
    }
}

/// Флаг страны (flagcdn) с кодовой плашкой-заглушкой. На Windows эмодзи-флаги
/// не рисуются, поэтому используется картинка, а не символы.
#[component]
pub fn Flag(code: String) -> impl IntoView {
    let lowercase = code.trim().to_ascii_lowercase();
    let valid = lowercase.len() == 2 && lowercase.chars().all(|ch| ch.is_ascii_alphabetic());
    let uppercase = code.trim().to_ascii_uppercase();
    let image_url = format!("https://flagcdn.com/w80/{lowercase}.png");
    let image = if valid {
        view! {
            <img
                src=image_url
                alt=""
                loading="lazy"
                decoding="async"
                on:error=hide_broken_image
            />
        }
        .into_any()
    } else {
        ().into_any()
    };
    view! {
        <span class="flag" class:is-empty=!valid aria-hidden="true">
            <span class="flag-code">{uppercase}</span>
            {image}
        </span>
    }
}

/// Логотип станции: favicon поверх цветного градиента; при ошибке favicon
/// скрывается и остаётся иконка радио с индивидуальным оттенком.
#[component]
pub fn StationLogo(
    station: Station,
    #[prop(optional)] large: bool,
    #[prop(optional)] eager: bool,
) -> impl IntoView {
    let hue = station.hue();
    let favicon = normalized_image_url(&station.favicon);
    let loading = if eager { "eager" } else { "lazy" };
    let image = if favicon.is_empty() {
        ().into_any()
    } else {
        view! {
            <img
                class="logo-img"
                src=favicon
                alt=""
                loading=loading
                decoding="async"
                on:error=hide_broken_image
            />
        }
        .into_any()
    };
    view! {
        <span class="station-logo" class:is-large=large style=format!("--tone-h: {hue};")>
            <span class="logo-fallback">{icon(IconName::Radio)}</span>
            {image}
        </span>
    }
}

/// Карточка станции. Клик по основной части запускает/ставит на паузу,
/// отдельная звезда — независимая кнопка (никаких вложенных button).
#[component]
pub fn StationCard(station: Station) -> impl IntoView {
    let state = expect_context::<AppState>();
    let id = station.id().to_string();
    let name = if station.name.trim().is_empty() {
        "Без названия".to_string()
    } else {
        station.name.clone()
    };
    let place = station.place_name();
    let technical = station.technical();
    let tags = station
        .first_tags(2)
        .into_iter()
        .map(|tag| view! { <span class="tag-chip">{tag}</span> })
        .collect_view();
    let countrycode = station.countrycode.trim().to_string();
    let flag = if countrycode.len() == 2 {
        view! { <Flag code=countrycode.clone() /> }.into_any()
    } else {
        ().into_any()
    };
    let quality_view = if technical.is_empty() {
        ().into_any()
    } else {
        view! { <span class="station-quality">{technical}</span> }.into_any()
    };

    let station_click = station.clone();
    let station_fav = station.clone();

    let id_current = id.clone();
    let id_playing = id.clone();
    let id_loading = id.clone();
    let id_aria = id.clone();
    let id_fav_class = id.clone();
    let id_fav_pressed = id.clone();
    let id_fav_icon = id.clone();
    let id_fav_aria = id.clone();
    let name_aria = name.clone();
    let name_fav_aria = name.clone();

    let is_current_class = move || {
        state
            .current
            .with(|current| current.as_ref().is_some_and(|item| item.id() == id_current.as_str()))
    };
    let is_playing_class = move || {
        state.status.get() == PlayerStatus::Playing
            && state
                .current
                .with(|current| current.as_ref().is_some_and(|item| item.id() == id_playing.as_str()))
    };
    let is_loading_class = move || {
        state.status.get() == PlayerStatus::Loading
            && state
                .current
                .with(|current| current.as_ref().is_some_and(|item| item.id() == id_loading.as_str()))
    };
    let aria_label = move || {
        let current = state.current.with(|current| {
            current.as_ref().is_some_and(|item| item.id() == id_aria.as_str())
        });
        if current
            && matches!(
                state.status.get(),
                PlayerStatus::Playing | PlayerStatus::Loading
            )
        {
            format!("Пауза: {name_aria}")
        } else {
            format!("Слушать: {name_aria}")
        }
    };

    let is_fav_class = move || {
        state.favorites.with(|list| {
            list.iter()
                .any(|item| item.id() == id_fav_class.as_str())
        })
    };
    let is_fav_pressed = move || {
        state.favorites.with(|list| {
            list.iter()
                .any(|item| item.id() == id_fav_pressed.as_str())
        })
    };
    let fav_icon = move || {
        let on = state.favorites.with(|list| {
            list.iter()
                .any(|item| item.id() == id_fav_icon.as_str())
        });
        if on {
            icon(IconName::StarFilled)
        } else {
            icon(IconName::Star)
        }
    };
    let fav_aria = move || {
        let on = state.favorites.with(|list| {
            list.iter()
                .any(|item| item.id() == id_fav_aria.as_str())
        });
        if on {
            format!("Убрать из избранного: {name_fav_aria}")
        } else {
            format!("В избранное: {name_fav_aria}")
        }
    };

    view! {
        <article
            class="station-card"
            class:is-current=is_current_class
            class:is-playing=is_playing_class
            class:is-loading=is_loading_class
        >
            <button
                type="button"
                class="station-hit"
                aria-label=aria_label
                on:click=move |_| state.play_station(station_click.clone())
            >
                <StationLogo station=station.clone() />
                <span class="station-copy">
                    <span class="station-name">{name.clone()}</span>
                    <span class="station-meta">
                        {flag}
                        <span class="station-place">{place}</span>
                        {quality_view}
                    </span>
                    <span class="station-tags">{tags}</span>
                </span>
                <span class="station-action" aria-hidden="true">
                    <span class="action-play">{icon(IconName::Play)}</span>
                    <span class="mini-eq equalizer">
                        <i></i>
                        <i></i>
                        <i></i>
                        <i></i>
                    </span>
                    <span class="mini-spinner spinner"></span>
                </span>
            </button>
            <button
                type="button"
                class="card-fav"
                class:is-on=is_fav_class
                aria-label=fav_aria
                aria-pressed=is_fav_pressed
                title="В избранное"
                on:click=move |_| state.toggle_favorite(&station_fav)
            >
                {fav_icon}
            </button>
        </article>
    }
}

/// Сетка шиммер-карточек на время первой загрузки.
#[component]
pub fn SkeletonGrid(#[prop(default = 6)] count: usize) -> impl IntoView {
    view! {
        <div class="station-grid" aria-hidden="true">
            {(0..count)
                .map(|_| {
                    view! {
                        <div class="station-card skeleton">
                            <span class="skeleton-logo"></span>
                            <span class="skeleton-lines">
                                <span class="skeleton-line w70"></span>
                                <span class="skeleton-line w45"></span>
                                <span class="skeleton-line w55"></span>
                            </span>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

//! Нижняя панель плеера: текущая станция, управление, громкость.

use leptos::prelude::*;

use super::components::StationLogo;
use super::icons::{IconName, icon};
use crate::state::{AppState, PlayerStatus, Screen};

#[component]
pub fn PlayerDock() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <footer
            class="player"
            class:is-idle=move || state.current.with(|current| current.is_none())
            class:is-playing=move || state.status.get() == PlayerStatus::Playing
            class:is-loading=move || state.status.get() == PlayerStatus::Loading
            aria-label="Плеер"
        >
            {move || match state.current.get() {
                None => {
                    view! {
                        <div class="player-idle">
                            <span class="player-idle-icon">{icon(IconName::Radio)}</span>
                            <span class="player-idle-copy">
                                <strong>"Тишина в эфире"</strong>
                                <span>"Выберите станцию — и она зазвучит."</span>
                            </span>
                            <button
                                type="button"
                                class="text-btn"
                                on:click=move |_| state.navigate(Screen::Search)
                            >
                                <span>"Найти волну"</span>
                                {icon(IconName::ArrowRight)}
                            </button>
                        </div>
                    }
                    .into_any()
                }
                Some(station) => {
                    let id_for_status = station.id().to_string();
                    let id_for_class = id_for_status.clone();
                    let id_for_pressed = id_for_status.clone();
                    let id_for_icon = id_for_status.clone();
                    let id_for_aria = id_for_status.clone();
                    let name = if station.name.trim().is_empty() {
                        "Без названия".to_string()
                    } else {
                        station.name.clone()
                    };
                    let name_for_fav_aria = name.clone();
                    let place = station.place_name();
                    let technical = station.technical();
                    let station_for_logo = station.clone();
                    let station_for_fav = station.clone();

                    let status_text = move || match state.status.get() {
                        PlayerStatus::Playing => "В эфире",
                        PlayerStatus::Loading => "Настраиваем волну",
                        PlayerStatus::Paused => "Пауза",
                        PlayerStatus::Error(_) => "Нет сигнала",
                        PlayerStatus::Idle => "Готовы к эфиру",
                    };
                    let subline = move || match state.status.get() {
                        PlayerStatus::Error(message) => message,
                        _ => {
                            if technical.is_empty() {
                                place.clone()
                            } else {
                                format!("{place} · {technical}")
                            }
                        }
                    };
                    let is_current_fav = move || {
                        state.favorites.with(|list| {
                            list.iter()
                                .any(|item| item.id() == id_for_class.as_str())
                        })
                    };
                    let is_fav_pressed = move || {
                        state.favorites.with(|list| {
                            list.iter()
                                .any(|item| item.id() == id_for_pressed.as_str())
                        })
                    };
                    let fav_icon = move || {
                        let on = state.favorites.with(|list| {
                            list.iter()
                                .any(|item| item.id() == id_for_icon.as_str())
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
                                .any(|item| item.id() == id_for_aria.as_str())
                        });
                        if on {
                            format!("Убрать из избранного: {name_for_fav_aria}")
                        } else {
                            format!("В избранное: {name_for_fav_aria}")
                        }
                    };
                    view! {
                        <div class="player-now">
                            <StationLogo station=station_for_logo large=true eager=true />
                            <div class="player-copy">
                                <span class="player-eyebrow" aria-live="polite">
                                    <span
                                        class="player-dot"
                                        class:is-loading=move || state.status.get() == PlayerStatus::Loading
                                        class:is-error=move || {
                                            matches!(state.status.get(), PlayerStatus::Error(_))
                                        }
                                    ></span>
                                    <span>{status_text}</span>
                                </span>
                                <strong class="player-name" title=name.clone()>{name.clone()}</strong>
                                <span class="player-sub" title=name>{subline}</span>
                            </div>
                        </div>
                        <div class="player-center">
                            <span class="player-eq equalizer" aria-hidden="true">
                                <i></i>
                                <i></i>
                                <i></i>
                                <i></i>
                                <i></i>
                                <i></i>
                            </span>
                            <button
                                type="button"
                                class="player-toggle"
                                aria-label=move || match state.status.get() {
                                    PlayerStatus::Playing | PlayerStatus::Loading => {
                                        "Пауза или остановить подключение"
                                    }
                                    _ => "Включить станцию",
                                }
                                on:click=move |_| state.toggle_play()
                            >
                                {move || match state.status.get() {
                                    PlayerStatus::Loading => {
                                        view! { <span class="spinner spinner-lg"></span> }.into_any()
                                    }
                                    PlayerStatus::Playing => icon(IconName::Pause),
                                    _ => icon(IconName::Play),
                                }}
                            </button>
                            <span class="player-eq player-eq-right equalizer" aria-hidden="true">
                                <i></i>
                                <i></i>
                                <i></i>
                                <i></i>
                            </span>
                        </div>
                        <div class="player-side">
                            <button
                                type="button"
                                class="player-fav"
                                class:is-on=is_current_fav
                                aria-label=fav_aria
                                aria-pressed=is_fav_pressed
                                title="В избранное"
                                on:click=move |_| state.toggle_favorite(&station_for_fav)
                            >
                                {fav_icon}
                            </button>
                            <div class="player-volume">
                                <span class="volume-icon">{icon(IconName::Volume)}</span>
                                <input
                                    class="volume-range"
                                    type="range"
                                    min="0"
                                    max="100"
                                    step="1"
                                    aria-label="Громкость"
                                    prop:value=move || ((state.volume.get() * 100.0).round() as i32).to_string()
                                    on:input=move |event| {
                                        if let Ok(value) = event_target_value(&event).parse::<f64>() {
                                            state.set_volume(value / 100.0);
                                        }
                                    }
                                />
                                <span class="volume-value">
                                    {move || format!("{}%", (state.volume.get() * 100.0).round() as i32)}
                                </span>
                            </div>
                        </div>
                    }
                    .into_any()
                }
            }}
        </footer>
    }
}

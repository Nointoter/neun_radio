//! Боковая панель, мобильная шапка и нижние вкладки.

use leptos::prelude::*;

use super::icons::{IconName, brand_mark, icon};
use crate::state::{AppState, Screen};

fn nav_specs() -> [(Screen, IconName, &'static str); 4] {
    [
        (Screen::Discover, IconName::Compass, "Обзор"),
        (Screen::Search, IconName::Search, "Поиск"),
        (Screen::Favorites, IconName::Star, "Избранное"),
        (Screen::Recent, IconName::Clock, "Недавние"),
    ]
}

fn brand_word() -> impl IntoView {
    view! {
        <span class="brand-word">
            <span class="brand-neun">"neun"</span>
            <span class="brand-radio">"Radio"</span>
        </span>
    }
}

#[component]
pub fn Sidebar() -> impl IntoView {
    let state = expect_context::<AppState>();

    let nav = nav_specs()
        .into_iter()
        .map(|(screen, icon_name, label)| {
            let active = screen;
            let badge = match screen {
                Screen::Favorites => view! {
                    <span class="nav-badge">{move || state.favorites.with(|list| list.len())}</span>
                }
                .into_any(),
                Screen::Recent => view! {
                    <span class="nav-badge">{move || state.recent.with(|list| list.len())}</span>
                }
                .into_any(),
                _ => ().into_any(),
            };
            view! {
                <button
                    type="button"
                    class="nav-item"
                    class:is-active=move || state.screen.get() == active
                    on:click=move |_| state.navigate(screen)
                >
                    <span class="nav-icon">{icon(icon_name)}</span>
                    <span class="nav-label">{label}</span>
                    {badge}
                </button>
            }
            .into_any()
        })
        .collect_view();

    view! {
        <aside class="sidebar" aria-label="Навигация neunRadio">
            <button
                type="button"
                class="brand brand-sidebar"
                title="На главную"
                on:click=move |_| state.navigate(Screen::Discover)
            >
                {brand_mark()}
                {brand_word()}
            </button>
            <p class="sidebar-tagline">"Радио без границ"</p>

            <nav class="nav" aria-label="Разделы"> {nav} </nav>

            <div class="sidebar-bottom">
                <div class="source-card">
                    <span class="source-card-icon">{icon(IconName::Globe)}</span>
                    <span class="source-card-copy">
                        <span class="source-card-kicker">"Каталог"</span>
                        <strong>"Radio Browser"</strong>
                        <a
                            href="https://www.radio-browser.info"
                            target="_blank"
                            rel="noreferrer"
                        >
                            "сообщество · radio-browser.info"
                        </a>
                    </span>
                </div>
                <button
                    type="button"
                    class="theme-toggle"
                    title="Переключить светлую и тёмную тему"
                    on:click=move |_| state.toggle_theme()
                >
                    <span class="theme-toggle-icon">
                        {move || {
                            if state.theme.get() == "light" {
                                icon(IconName::Moon)
                            } else {
                                icon(IconName::Sun)
                            }
                        }}
                    </span>
                    <span>
                        {move || {
                            if state.theme.get() == "light" {
                                "Тёмная тема"
                            } else {
                                "Светлая тема"
                            }
                        }}
                    </span>
                </button>
            </div>
        </aside>
    }
}

#[component]
pub fn MobileHeader() -> impl IntoView {
    let state = expect_context::<AppState>();
    view! {
        <header class="mobile-head">
            <button
                type="button"
                class="brand"
                title="На главную"
                on:click=move |_| state.navigate(Screen::Discover)
            >
                {brand_mark()}
                {brand_word()}
            </button>
            <button
                type="button"
                class="icon-btn"
                aria-label=move || {
                    if state.theme.get() == "light" {
                        "Включить тёмную тему"
                    } else {
                        "Включить светлую тему"
                    }
                }
                on:click=move |_| state.toggle_theme()
            >
                {move || {
                    if state.theme.get() == "light" {
                        icon(IconName::Moon)
                    } else {
                        icon(IconName::Sun)
                    }
                }}
            </button>
        </header>
    }
}

#[component]
pub fn MobileNav() -> impl IntoView {
    let state = expect_context::<AppState>();
    let items = nav_specs()
        .into_iter()
        .map(|(screen, icon_name, label)| {
            let active = screen;
            view! {
                <button
                    type="button"
                    class="tab-item"
                    class:is-active=move || state.screen.get() == active
                    on:click=move |_| state.navigate(screen)
                >
                    <span class="tab-icon">{icon(icon_name)}</span>
                    <span class="tab-label">{label}</span>
                </button>
            }
        })
        .collect_view();

    view! { <nav class="tabbar" aria-label="Разделы"> {items} </nav> }
}

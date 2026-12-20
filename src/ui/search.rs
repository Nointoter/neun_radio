//! Страница поиска по названию станции с debounce и защитой от гонок.

use leptos::prelude::*;

use super::components::{SkeletonGrid, StationCard};
use super::icons::{IconName, icon};
use crate::model::{capitalize_tag, format_count, stations_plural};
use crate::state::AppState;

/// Подсказки, если теги каталога ещё не загрузились.
const FALLBACK_TAGS: [&str; 12] = [
    "jazz",
    "rock",
    "pop",
    "news",
    "classical",
    "electronic",
    "hip hop",
    "oldies",
    "reggae",
    "chillout",
    "ambient",
    "soul",
];

#[component]
pub fn SearchPage() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <div class="page page-search">
            <header class="page-head">
                <span class="section-eyebrow">"Поиск по каталогу"</span>
                <h1 class="page-title">"Что послушаем?"</h1>
                <p class="page-lead">
                    "Введите название станции — или начните с жанра. Поиск идёт по каталогу Radio Browser."
                </p>
            </header>

            <form
                class="search-page-form"
                role="search"
                on:submit=move |event| {
                    event.prevent_default();
                    state.submit_search();
                }
            >
                <span class="search-page-icon">{icon(IconName::Search)}</span>
                <input
                    class="search-page-input"
                    type="search"
                    name="q"
                    placeholder="Например, Jazz, Radio, Europa…"
                    aria-label="Название станции"
                    autocomplete="off"
                    prop:value=move || state.query.get()
                    on:input=move |event| state.on_query_input(event_target_value(&event))
                />
                <button
                    type="submit"
                    class="search-page-submit"
                    aria-label="Найти станции"
                    disabled=move || state.query.with(|query| query.trim().is_empty())
                >
                    {icon(IconName::ArrowRight)}
                </button>
            </form>

            {move || {
                let query = state.query.get();
                let trimmed = query.trim().to_string();

                if trimmed.is_empty() {
                    let suggestions = {
                        let tags = state.tags.get();
                        if tags.is_empty() {
                            FALLBACK_TAGS
                                .iter()
                                .map(|tag| (tag.to_string(), 0_i64))
                                .collect::<Vec<_>>()
                        } else {
                            tags.into_iter()
                                .take(14)
                                .map(|tag| (tag.name, tag.stationcount))
                                .collect::<Vec<_>>()
                        }
                    };
                    let pills = suggestions
                        .into_iter()
                        .map(|(raw_tag, count)| {
                            let label = capitalize_tag(&raw_tag);
                            let raw_for_click = raw_tag.clone();
                            let count_view = if count > 0 {
                                view! { <span class="tag-count">{format_count(count)}</span> }.into_any()
                            } else {
                                ().into_any()
                            };
                            view! {
                                <button
                                    type="button"
                                    class="tag-pill"
                                    on:click=move |_| state.open_tag(&raw_for_click)
                                >
                                    <span class="tag-hash">"#"</span>
                                    <span class="tag-name">{label}</span>
                                    {count_view}
                                </button>
                            }
                            .into_any()
                        })
                        .collect_view();

                    return view! {
                        <section class="search-suggest" aria-label="Популярные жанры">
                            <div class="search-suggest-head">
                                <span class="section-eyebrow">"С чего начать"</span>
                                <h2>"Популярные жанры"</h2>
                            </div>
                            <div class="tag-cloud">{pills}</div>
                            <div class="search-tip">
                                <span class="search-tip-icon">{icon(IconName::Radio)}</span>
                                <p>
                                    "Поиск работает по названию станции. Если не нашли — попробуйте одно короткое слово или откройте страну в обзоре."
                                </p>
                            </div>
                        </section>
                    }
                    .into_any();
                }

                if state.search_loading.get() {
                    return view! {
                        <section class="search-results" aria-busy="true">
                            <div class="results-head">
                                <div>
                                    <span class="section-eyebrow">"Результаты поиска"</span>
                                    <h2>"Ищем станции…"</h2>
                                </div>
                            </div>
                            <SkeletonGrid count=6 />
                        </section>
                    }
                    .into_any();
                }

                if let Some(message) = state.search_error.get() {
                    return view! {
                        <div class="notice notice-error" role="alert">
                            <span class="notice-icon">{icon(IconName::Radio)}</span>
                            <div class="notice-copy">
                                <strong>"Поиск не удался"</strong>
                                <span>{message}</span>
                            </div>
                            <button
                                type="button"
                                class="btn btn-small"
                                on:click=move |_| state.search_retry()
                            >
                                {icon(IconName::Refresh)}
                                <span>"Повторить"</span>
                            </button>
                        </div>
                    }
                    .into_any();
                }

                if !state.search_ran.get() {
                    return ().into_any();
                }

                let results = state.search_results.get();
                if results.is_empty() {
                    return view! {
                        <div class="empty-state">
                            <span class="empty-icon">{icon(IconName::Search)}</span>
                            <h2>"Ничего не нашлось"</h2>
                            <p>
                                {format!("По запросу «{trimmed}» нет доступных станций. Попробуйте написать короче — например, только жанр или город.")}
                            </p>
                            <button
                                type="button"
                                class="btn btn-accent"
                                on:click=move |_| state.clear_search()
                            >
                                {icon(IconName::Close)}
                                <span>"Очистить запрос"</span>
                            </button>
                        </div>
                    }
                    .into_any();
                }

                let heading = format!("{} по запросу «{trimmed}»", stations_plural(results.len()));
                return view! {
                    <section class="search-results">
                        <div class="results-head">
                            <div>
                                <span class="section-eyebrow">"Результаты поиска"</span>
                                <h2>{heading}</h2>
                            </div>
                        </div>
                        <div class="station-grid">
                            {results.into_iter().map(|station| view! { <StationCard station=station /> }).collect_view()}
                        </div>
                    </section>
                }
                .into_any();
            }}
        </div>
    }
}

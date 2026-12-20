//! Главный экран (hero, тренды, страны, жанры) и страница подборки.

use leptos::prelude::*;

use super::components::{Flag, SkeletonGrid, StationCard};
use super::icons::{IconName, icon};
use crate::model::{capitalize_tag, country_name, format_count, plural_ru, stations_plural};
use crate::state::{AppState, BrowseKind, Screen};

#[component]
pub fn DiscoverPage() -> impl IntoView {
    let state = expect_context::<AppState>();
    let show_all_countries = RwSignal::new(false);

    let hero_eyebrow = move || match state.stats.get() {
        Some(stats) => format!(
            "Прямой эфир · {}",
            plural_ru(stats.countries, "страна", "страны", "стран")
        ),
        None => "Прямой эфир по всему миру".to_string(),
    };
    let stations_stat = move || {
        state
            .stats
            .get()
            .map(|stats| format_count(stats.stations))
            .unwrap_or_else(|| "—".to_string())
    };
    let countries_stat = move || {
        state
            .stats
            .get()
            .map(|stats| format_count(stats.countries))
            .unwrap_or_else(|| "—".to_string())
    };
    let languages_stat = move || {
        state
            .stats
            .get()
            .map(|stats| format_count(stats.languages))
            .unwrap_or_else(|| "—".to_string())
    };

    view! {
        <div class="page page-discover">
            <section class="hero" aria-labelledby="hero-title">
                <div class="hero-copy">
                    <p class="hero-eyebrow">
                        <span class="live-dot"></span>
                        {hero_eyebrow}
                    </p>
                    <h1 class="hero-title" id="hero-title">
                        <span class="hero-title-line">"Весь мир."</span>
                        <span class="hero-title-accent">"Одна волна."</span>
                    </h1>
                    <p class="hero-lead">
                        "Тысячи радиостанций из десятков стран — в одном тихом месте. Найдите свой жанр, город или голос и просто слушайте."
                    </p>

                    <form
                        class="hero-search"
                        role="search"
                        on:submit=move |event| {
                            event.prevent_default();
                            state.submit_search();
                        }
                    >
                        <span class="hero-search-icon">{icon(IconName::Search)}</span>
                        <input
                            class="hero-search-input"
                            type="search"
                            name="q"
                            placeholder="Название станции, например «Jazz»"
                            aria-label="Поиск станции по названию"
                            autocomplete="off"
                            prop:value=move || state.query.get()
                            on:input=move |event| state.on_query_input(event_target_value(&event))
                        />
                        <button
                            type="submit"
                            class="hero-search-submit"
                            aria-label="Найти станции"
                            disabled=move || state.query.with(|query| query.trim().is_empty())
                        >
                            {icon(IconName::ArrowRight)}
                        </button>
                    </form>

                    <div class="hero-actions">
                        <button
                            type="button"
                            class="btn btn-accent"
                            disabled=move || state.top.with(|list| list.is_empty())
                            on:click=move |_| state.play_random()
                        >
                            {icon(IconName::Shuffle)}
                            <span>"Случайная волна"</span>
                        </button>
                        <button
                            type="button"
                            class="btn btn-ghost"
                            on:click=move |_| state.navigate(Screen::Search)
                        >
                            {icon(IconName::Search)}
                            <span>"Найти станцию"</span>
                        </button>
                    </div>

                    <div class="hero-stats" aria-label="Каталог Radio Browser в цифрах">
                        <div class="hero-stat">
                            <strong>{stations_stat}</strong>
                            <span>"станций"</span>
                        </div>
                        <div class="hero-stat">
                            <strong>{countries_stat}</strong>
                            <span>"стран"</span>
                        </div>
                        <div class="hero-stat">
                            <strong>{languages_stat}</strong>
                            <span>"языков"</span>
                        </div>
                    </div>
                </div>

                <div class="hero-orbit" aria-hidden="true">
                    <div class="orbit-glow"></div>
                    <div class="orbit-ring ring-outer"></div>
                    <div class="orbit-ring ring-middle"></div>
                    <div class="orbit-ring ring-inner"></div>
                    <div class="orbit-axis axis-h"></div>
                    <div class="orbit-axis axis-v"></div>
                    <div class="orbit-core">{icon(IconName::Radio)}</div>
                    <span class="orbit-city city-berlin">"Берлин"</span>
                    <span class="orbit-city city-tokyo">"Токио"</span>
                    <span class="orbit-city city-lagos">"Лагос"</span>
                    <span class="orbit-city city-rio">"Рио"</span>
                    <span class="orbit-dot dot-a"></span>
                    <span class="orbit-dot dot-b"></span>
                    <span class="orbit-dot dot-c"></span>
                </div>
            </section>

            {move || {
                state
                    .home_error
                    .get()
                    .map(|message| {
                        view! {
                            <div class="notice notice-error" role="alert">
                                <span class="notice-icon">{icon(IconName::Radio)}</span>
                                <div class="notice-copy">
                                    <strong>"Каталог не отвечает"</strong>
                                    <span>{message}</span>
                                </div>
                                <button
                                    type="button"
                                    class="btn btn-small"
                                    on:click=move |_| state.load_home(true)
                                >
                                    {icon(IconName::Refresh)}
                                    <span>"Повторить"</span>
                                </button>
                            </div>
                        }
                    })
            }}

            <section class="section" aria-labelledby="trending-title">
                <div class="section-head">
                    <div>
                        <span class="section-eyebrow">"Выбор слушателей"</span>
                        <h2 id="trending-title">"Сейчас в тренде"</h2>
                    </div>
                    <span class="section-mark">{icon(IconName::Radio)}</span>
                </div>
                {move || {
                    let top = state.top.get();
                    if !top.is_empty() {
                        view! {
                            <div class="station-grid">
                                {top.into_iter().map(|station| view! { <StationCard station=station /> }).collect_view()}
                            </div>
                        }
                        .into_any()
                    } else if state.home_loading.get() {
                        view! { <SkeletonGrid count=6 /> }.into_any()
                    } else {
                        view! {
                            <p class="section-empty">
                                "Пока не удалось получить список станций. Попробуйте обновить каталог."
                            </p>
                        }
                        .into_any()
                    }
                }}
            </section>

            {move || {
                let countries = state.countries.get();
                if countries.is_empty() {
                    return ().into_any();
                }
                let all = show_all_countries.get();
                let tiles = countries
                    .iter()
                    .filter(|country| country.stationcount > 0)
                    .enumerate()
                    .filter(|(index, _)| all || *index < 12)
                    .map(|(_, country)| {
                        let name = country_name(&country.name);
                        let code_for_flag = country.name.clone();
                        let code_for_click = country.name.clone();
                        let name_for_click = name.clone();
                        let count = plural_ru(country.stationcount, "станция", "станции", "станций");
                        view! {
                            <button
                                type="button"
                                class="country-tile"
                                on:click=move |_| state.open_country(&code_for_click, &name_for_click)
                            >
                                <Flag code=code_for_flag />
                                <span class="country-copy">
                                    <span class="country-name">{name}</span>
                                    <span class="country-count">{count}</span>
                                </span>
                                <span class="country-arrow">{icon(IconName::ArrowRight)}</span>
                            </button>
                        }
                        .into_any()
                    })
                    .collect_view();

                view! {
                    <section class="section" aria-labelledby="countries-title">
                        <div class="section-head">
                            <div>
                                <span class="section-eyebrow">"География звука"</span>
                                <h2 id="countries-title">"Страны и регионы"</h2>
                            </div>
                            <button
                                type="button"
                                class="text-btn"
                                aria-expanded=move || show_all_countries.get()
                                on:click=move |_| show_all_countries.update(|value| *value = !*value)
                            >
                                <span>
                                    {move || {
                                        if show_all_countries.get() { "Свернуть" } else { "Все страны" }
                                    }}
                                </span>
                                {icon(IconName::ArrowRight)}
                            </button>
                        </div>
                        <div class="country-grid">{tiles}</div>
                    </section>
                }
                .into_any()
            }}

            {move || {
                let tags = state.tags.get();
                if tags.is_empty() {
                    return ().into_any();
                }
                let pills = tags
                    .iter()
                    .take(24)
                    .map(|tag| {
                        let raw_for_click = tag.name.clone();
                        let label = capitalize_tag(&tag.name);
                        let title = format!(
                            "{} — {}",
                            label,
                            plural_ru(tag.stationcount, "станция", "станции", "станций")
                        );
                        view! {
                            <button
                                type="button"
                                class="tag-pill"
                                title=title
                                on:click=move |_| state.open_tag(&raw_for_click)
                            >
                                <span class="tag-hash">"#"</span>
                                <span class="tag-name">{label}</span>
                                <span class="tag-count">{format_count(tag.stationcount)}</span>
                            </button>
                        }
                        .into_any()
                    })
                    .collect_view();

                view! {
                    <section class="section" aria-labelledby="tags-title">
                        <div class="section-head">
                            <div>
                                <span class="section-eyebrow">"На любой вкус"</span>
                                <h2 id="tags-title">"Жанры"</h2>
                            </div>
                            <span class="section-mark">{icon(IconName::Shuffle)}</span>
                        </div>
                        <div class="tag-cloud">{pills}</div>
                    </section>
                }
                .into_any()
            }}

            <p class="source-note">
                <span class="source-note-icon">{icon(IconName::Globe)}</span>
                <span>
                    "Станции собраны краудсорсинговым каталогом "
                    <a href="https://www.radio-browser.info" target="_blank" rel="noreferrer">
                        "Radio Browser"
                    </a>
                    ". Нажмите на станцию — и она зазвучит прямо в приложении."
                </span>
            </p>
        </div>
    }
}

/// Подборка по стране или жанру. Живёт внутри экрана «Обзор».
#[component]
pub fn BrowsePage() -> impl IntoView {
    let state = expect_context::<AppState>();

    view! {
        <div class="page page-browse">
            {move || {
                let Some(view) = state.browse.get() else {
                    return ().into_any();
                };

                let (eyebrow, title, emblem) = match &view.kind {
                    BrowseKind::Country { code, name } => (
                        "Страна",
                        name.clone(),
                        view! {
                            <span class="browse-emblem is-flag"><Flag code=code.clone() /></span>
                        }
                        .into_any(),
                    ),
                    BrowseKind::Tag(tag) => (
                        "Жанр",
                        format!("#{}", capitalize_tag(tag)),
                        view! { <span class="browse-emblem is-tag">"#"</span> }.into_any(),
                    ),
                };

                let subtitle = if view.loading {
                    "Собираем станции из каталога…".to_string()
                } else if view.error.is_some() {
                    "Не удалось получить подборку.".to_string()
                } else {
                    format!(
                        "{} · сначала самые популярные",
                        stations_plural(view.stations.len())
                    )
                };

                let body: AnyView = if view.loading {
                    view! { <SkeletonGrid count=9 /> }.into_any()
                } else if let Some(message) = view.error.clone() {
                    view! {
                        <div class="notice notice-error" role="alert">
                            <span class="notice-icon">{icon(IconName::Radio)}</span>
                            <div class="notice-copy">
                                <strong>"Подборка не загрузилась"</strong>
                                <span>{message}</span>
                            </div>
                            <button
                                type="button"
                                class="btn btn-small"
                                on:click=move |_| state.browse_retry()
                            >
                                {icon(IconName::Refresh)}
                                <span>"Повторить"</span>
                            </button>
                        </div>
                    }
                    .into_any()
                } else if view.stations.is_empty() {
                    view! {
                        <div class="empty-state">
                            <span class="empty-icon">{icon(IconName::Radio)}</span>
                            <h2>"Здесь пока тихо"</h2>
                            <p>"В этой подборке нет доступных станций в формате, который умеет играть приложение."</p>
                            <button
                                type="button"
                                class="btn btn-accent"
                                on:click=move |_| state.close_browse()
                            >
                                {icon(IconName::ArrowLeft)}
                                <span>"К другим волнам"</span>
                            </button>
                        </div>
                    }
                    .into_any()
                } else {
                    let stations = view.stations;
                    view! {
                        <div class="station-grid">
                            {stations.into_iter().map(|station| view! { <StationCard station=station /> }).collect_view()}
                        </div>
                    }
                    .into_any()
                };

                view! {
                    <div class="browse-inner">
                        <button
                            type="button"
                            class="back-btn"
                            on:click=move |_| state.close_browse()
                        >
                            {icon(IconName::ArrowLeft)}
                            <span>"К обзору"</span>
                        </button>
                        <header class="browse-head">
                            {emblem}
                            <div class="browse-copy">
                                <span class="section-eyebrow">{eyebrow}</span>
                                <h1 class="page-title">{title}</h1>
                                <p class="page-lead">{subtitle}</p>
                            </div>
                        </header>
                        {body}
                    </div>
                }
                .into_any()
            }}
        </div>
    }
}

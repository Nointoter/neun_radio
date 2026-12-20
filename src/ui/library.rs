//! Избранное и недавние станции. Данные — только localStorage.

use leptos::prelude::*;

use super::components::StationCard;
use super::icons::{IconName, icon};
use crate::model::stations_plural;
use crate::state::{AppState, Screen};

#[component]
pub fn LibraryPage(#[prop(optional)] favorites: bool) -> impl IntoView {
    let state = expect_context::<AppState>();

    let count = move || {
        if favorites {
            state.favorites.with(|list| list.len())
        } else {
            state.recent.with(|list| list.len())
        }
    };

    let clear_button: AnyView = if favorites {
        ().into_any()
    } else {
        view! {
            <button
                type="button"
                class="btn btn-small btn-quiet-danger"
                disabled=move || state.recent.with(|list| list.is_empty())
                on:click=move |_| state.clear_recent()
            >
                {icon(IconName::Close)}
                <span>"Очистить историю"</span>
            </button>
        }
        .into_any()
    };

    view! {
        <div class="page page-library">
            <header class="page-head">
                <span class="section-eyebrow">
                    {if favorites { "Личная коллекция" } else { "История прослушивания" }}
                </span>
                <h1 class="page-title">
                    {if favorites { "Избранное" } else { "Недавние" }}
                </h1>
                <p class="page-lead">
                    {if favorites {
                        "Волны, к которым хочется вернуться. Список хранится на этом устройстве."
                    } else {
                        "Станции, которые вы включали. Последние 24 — на этом устройстве, без облака и аккаунта."
                    }}
                </p>
                <div class="library-tools">
                    <span class="count-pill">{move || stations_plural(count())}</span>
                    {clear_button}
                </div>
            </header>

            {move || {
                let list = if favorites {
                    state.favorites.get()
                } else {
                    state.recent.get()
                };

                if list.is_empty() {
                    let (empty_icon, title, text, cta) = if favorites {
                        (
                            IconName::Star,
                            "Пока пусто",
                            "Ставьте звёздочку на понравившиеся станции — они останутся здесь и в следующий раз.",
                            "Открыть мир",
                        )
                    } else {
                        (
                            IconName::Clock,
                            "Вы ещё не включали радио",
                            "Включённые станции появятся здесь автоматически. Загляните в обзор или найдите что-нибудь по вкусу.",
                            "Найти свою волну",
                        )
                    };
                    return view! {
                        <div class="empty-state">
                            <span class="empty-icon">{icon(empty_icon)}</span>
                            <h2>{title}</h2>
                            <p>{text}</p>
                            <button
                                type="button"
                                class="btn btn-accent"
                                on:click=move |_| state.navigate(Screen::Discover)
                            >
                                {icon(IconName::Compass)}
                                <span>{cta}</span>
                            </button>
                        </div>
                    }
                    .into_any();
                }

                view! {
                    <div class="station-grid">
                        {list.into_iter().map(|station| view! { <StationCard station=station /> }).collect_view()}
                    </div>
                }
                .into_any()
            }}

            <p class="library-note">
                {icon(IconName::Globe)}
                <span>"Избранное и история не покидают ваше устройство. Станции и их логотипы загружаются из Radio Browser и с сайтов вещателей."</span>
            </p>
        </div>
    }
}

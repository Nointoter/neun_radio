//! Инлайновые SVG-иконки и логотип. Без внешних шрифтов и картинок.

use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconName {
    Compass,
    Search,
    Star,
    StarFilled,
    Clock,
    Play,
    Pause,
    Volume,
    Refresh,
    ArrowLeft,
    ArrowRight,
    Sun,
    Moon,
    Shuffle,
    Radio,
    Close,
    Globe,
}

pub fn icon(name: IconName) -> AnyView {
    let body: AnyView = match name {
        IconName::Compass => view! {
            <circle cx="12" cy="12" r="9"></circle>
            <path d="m15.5 8.5-2.1 4.9-4.9 2.1 2.1-4.9 4.9-2.1Z"></path>
        }
        .into_any(),
        IconName::Search => view! {
            <circle cx="11" cy="11" r="7"></circle>
            <path d="m16.5 16.5 4.5 4.5"></path>
        }
        .into_any(),
        IconName::Star => view! {
            <path d="m12 3.3 2.7 5.5 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.7l6.1-.9L12 3.3Z"></path>
        }
        .into_any(),
        IconName::StarFilled => view! {
            <path
                d="m12 3.3 2.7 5.5 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.7l6.1-.9L12 3.3Z"
                fill="currentColor"
                stroke="none"
            ></path>
        }
        .into_any(),
        IconName::Clock => view! {
            <circle cx="12" cy="12" r="9"></circle>
            <path d="M12 7v5l3.2 2"></path>
        }
        .into_any(),
        IconName::Play => view! {
            <path d="M8 5.3v13.4l11-6.7-11-6.7Z" fill="currentColor" stroke="none"></path>
        }
        .into_any(),
        IconName::Pause => view! {
            <rect x="7" y="5" width="3.5" height="14" rx="1.2" fill="currentColor" stroke="none"></rect>
            <rect
                x="13.5"
                y="5"
                width="3.5"
                height="14"
                rx="1.2"
                fill="currentColor"
                stroke="none"
            ></rect>
        }
        .into_any(),
        IconName::Volume => view! {
            <path d="M4 9.5h3l4.5-3.7v12.4L7 14.5H4z"></path>
            <path d="M15 9a4.2 4.2 0 0 1 0 6"></path>
            <path d="M17.7 6.4a8 8 0 0 1 0 11.2"></path>
        }
        .into_any(),
        IconName::Refresh => view! {
            <path d="M20 11a8 8 0 0 0-14.7-4.2L4 8M4 4v4h4"></path>
            <path d="M4 13a8 8 0 0 0 14.7 4.2L20 16M20 20v-4h-4"></path>
        }
        .into_any(),
        IconName::ArrowLeft => view! {
            <path d="M19 12H5M11 18l-6-6 6-6"></path>
        }
        .into_any(),
        IconName::ArrowRight => view! {
            <path d="M5 12h14M13 6l6 6-6 6"></path>
        }
        .into_any(),
        IconName::Sun => view! {
            <circle cx="12" cy="12" r="4.2"></circle>
            <path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M18.7 5.3l-1.4 1.4M6.7 17.3l-1.4 1.4"></path>
        }
        .into_any(),
        IconName::Moon => view! {
            <path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a7.5 7.5 0 1 0 10.5 10.5z"></path>
        }
        .into_any(),
        IconName::Shuffle => view! {
            <path d="M16 3h5v5M4 20 21 3M21 16v5h-5M15 15l6 6M4 4l5 5"></path>
        }
        .into_any(),
        IconName::Radio => view! {
            <circle cx="12" cy="12" r="2.2" fill="currentColor" stroke="none"></circle>
            <path d="M8.3 8.3a5.2 5.2 0 0 0 0 7.4M15.7 8.3a5.2 5.2 0 0 1 0 7.4"></path>
            <path d="M5.2 5.2a9.6 9.6 0 0 0 0 13.6M18.8 5.2a9.6 9.6 0 0 1 0 13.6"></path>
        }
        .into_any(),
        IconName::Close => view! {
            <path d="M6 6l12 12M18 6 6 18"></path>
        }
        .into_any(),
        IconName::Globe => view! {
            <circle cx="12" cy="12" r="9"></circle>
            <path d="M3 12h18M12 3c2.5 2.7 3.8 5.7 3.8 9s-1.3 6.3-3.8 9c-2.5-2.7-3.8-5.7-3.8-9S9.5 5.7 12 3Z"></path>
        }
        .into_any(),
    };

    view! {
        <svg
            class="icon"
            viewBox="0 0 24 24"
            aria-hidden="true"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            {body}
        </svg>
    }
    .into_any()
}

/// Знак станции: тёплый квадрат с точкой-передатчиком и двумя дугами.
pub fn brand_mark() -> impl IntoView {
    view! {
        <span class="brand-mark" aria-hidden="true">
            <svg viewBox="0 0 48 48" focusable="false">
                <circle cx="14" cy="24" r="3.8" fill="currentColor"></circle>
                <path
                    d="M21.5 16.5c4.6 4.1 4.6 10.9 0 15"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="3.2"
                    stroke-linecap="round"
                ></path>
                <path
                    d="M28.5 11.5c8.2 6.7 8.2 18.3 0 25"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="3.2"
                    stroke-linecap="round"
                ></path>
            </svg>
        </span>
    }
}

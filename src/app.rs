//! Корневой компонент: контекст состояния, каркас и переключение экранов.

use leptos::prelude::*;

use crate::state::{AppState, Screen};
use crate::ui::{BrowsePage, DiscoverPage, LibraryPage, MobileHeader, MobileNav, PlayerDock, SearchPage, Sidebar};

#[component]
pub fn App() -> impl IntoView {
    let state = AppState::new();
    provide_context(state);

    let page = move || match state.screen.get() {
        Screen::Discover => {
            if state.browse.with(|browse| browse.is_some()) {
                view! { <BrowsePage /> }.into_any()
            } else {
                view! { <DiscoverPage /> }.into_any()
            }
        }
        Screen::Search => view! { <SearchPage /> }.into_any(),
        Screen::Favorites => view! { <LibraryPage favorites=true /> }.into_any(),
        Screen::Recent => view! { <LibraryPage /> }.into_any(),
    };

    view! {
        <a class="skip-link" href="#main-content">"К содержанию"</a>
        <div class="app">
            <Sidebar />
            <div class="workspace">
                <MobileHeader />
                <main class="content" id="main-content" tabindex="-1">
                    {page}
                </main>
                <PlayerDock />
                <MobileNav />
            </div>
        </div>
    }
}

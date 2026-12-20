//! Мост между состоянием приложения и сетевым аудиодвижком.
//!
//! Сам движок живёт в `src/audio_engine.js`: он забирает поток обычным
//! `fetch` и подаёт байты в `MediaSource`. Этот модуль только передаёт
//! команды и держит Rust-колбэки живыми, пока работает WebView.

use std::rc::Rc;

#[derive(Clone)]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub struct AudioHandlers {
    pub on_playing: Rc<dyn Fn()>,
    pub on_waiting: Rc<dyn Fn()>,
    /// Аргумент — короткий код причины: `network`, `timeout`, `decode`,
    /// `unsupported`, `ended` или `autoplay`.
    pub on_error: Rc<dyn Fn(String)>,
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::AudioHandlers;
    use std::cell::RefCell;
    use std::rc::Rc;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;

    #[wasm_bindgen::prelude::wasm_bindgen(module = "/src/audio_engine.js")]
    extern "C" {
        #[wasm_bindgen(js_name = startAudio)]
        fn start_audio(
            url: &str,
            on_playing: &js_sys::Function,
            on_waiting: &js_sys::Function,
            on_error: &js_sys::Function,
        );
        #[wasm_bindgen(js_name = pauseAudio)]
        fn pause_audio();
        #[wasm_bindgen(js_name = setAudioVolume)]
        fn set_audio_volume(volume: f64);
    }

    struct Callbacks {
        playing: Closure<dyn FnMut()>,
        waiting: Closure<dyn FnMut()>,
        error: Closure<dyn FnMut(String)>,
    }

    thread_local! {
        static CALLBACKS: RefCell<Option<Rc<Callbacks>>> = const { RefCell::new(None) };
    }

    pub fn init(handlers: AudioHandlers) {
        let AudioHandlers {
            on_playing,
            on_waiting,
            on_error,
        } = handlers;
        let callbacks = Rc::new(Callbacks {
            playing: Closure::new(move || on_playing()),
            waiting: Closure::new(move || on_waiting()),
            error: Closure::new(move |reason: String| on_error(reason)),
        });
        CALLBACKS.with(|slot| *slot.borrow_mut() = Some(callbacks));
    }

    /// Начать новый поток. Предыдущий движок останавливает сам.
    pub fn load_and_play(url: &str) {
        CALLBACKS.with(|slot| {
            let callbacks = slot.borrow().clone();
            if let Some(callbacks) = callbacks {
                start_audio(
                    url,
                    callbacks.playing.as_ref().unchecked_ref(),
                    callbacks.waiting.as_ref().unchecked_ref(),
                    callbacks.error.as_ref().unchecked_ref(),
                );
            }
        });
    }

    pub fn pause() {
        pause_audio();
    }

    pub fn set_volume(volume: f64) {
        set_audio_volume(volume);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::AudioHandlers;

    pub fn init(_handlers: AudioHandlers) {}
    pub fn load_and_play(_url: &str) {}
    pub fn pause() {}
    pub fn set_volume(_volume: f64) {}
}

pub use imp::{init, load_and_play, pause, set_volume};

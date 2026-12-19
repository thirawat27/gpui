//! Exercises document-owned foreground wake delivery with real browser workers.
//!
//! The browser harness hides and restores the document while background tasks
//! post foreground work through the production dispatcher.

use gpui::{BackgroundExecutor, ForegroundExecutor};
use gpui_platform_web::WebDispatcher;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::prelude::*;

fn main() {}

#[wasm_bindgen]
pub struct WakerLifecycle {
    foreground: ForegroundExecutor,
    background: BackgroundExecutor,
    submitted: Arc<AtomicUsize>,
    delivered: Arc<AtomicUsize>,
}

impl Default for WakerLifecycle {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl WakerLifecycle {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let window = web_sys::window().expect("browser window");
        let dispatcher = Arc::new(WebDispatcher::new(window, true));
        let foreground = ForegroundExecutor::new(dispatcher);
        let background = foreground.background_executor();
        Self {
            foreground,
            background,
            submitted: Arc::new(AtomicUsize::new(0)),
            delivered: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn post(&self, count: usize) {
        for _ in 0..count {
            let foreground = self.foreground.to_send();
            let submitted = self.submitted.clone();
            let delivered = self.delivered.clone();
            self.background
                .spawn(async move {
                    foreground
                        .spawn(async move {
                            assert!(
                                web_sys::window().is_some(),
                                "foreground task ran off-thread"
                            );
                            delivered.fetch_add(1, Ordering::SeqCst);
                        })
                        .detach();
                    submitted.fetch_add(1, Ordering::SeqCst);
                })
                .detach();
        }
    }

    pub fn submitted(&self) -> usize {
        self.submitted.load(Ordering::SeqCst)
    }

    pub fn delivered(&self) -> usize {
        self.delivered.load(Ordering::SeqCst)
    }
}

//! What a browser knows of a page, one Blitz draws in a canvas or one it
//! draws itself.
//!
//! There is no keyboard frame to observe, but a keyboard shrinks the visual
//! viewport and leaves the layout one, which the canvas fills, as it was.
//! Safari also pans the visual viewport down to the focused field: the canvas
//! is moved down with the pan (so its stylesheet gives it a `position`),
//! which keeps the top of the screen in sight,
//! and the keyboard's top edge is the visual viewport's height, measured from
//! the canvas's top. Chrome's VirtualKeyboard API would say the same, but
//! Safari has none.

use std::time::Duration;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

/// Resolves after `time`, by `setTimeout`.
pub async fn timeout(time: Duration) {
    let ms = time.as_millis().min(i32::MAX as u128) as i32;
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// The browser's `prefers-reduced-motion`.
pub fn still() -> Option<bool> {
    let query = "(prefers-reduced-motion: reduce)";
    let list = web_sys::window()?.match_media(query).ok()??;
    Some(list.matches())
}

/// The keyboard to pretend is up, in CSS pixels, to try one where there is
/// none: `?UNIT_KEYBOARD=336` in the page's address, as the environment
/// variable is on a desktop.
fn pretended(window: &web_sys::Window) -> f64 {
    let search = window.location().search().unwrap_or_default();
    search
        .trim_start_matches('?')
        .split('&')
        .find_map(|p| p.strip_prefix("UNIT_KEYBOARD="))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0.0)
}

pub fn observe() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(viewport) = window.visual_viewport() else {
        return;
    };
    let pretend = pretended(&window);
    let follow = {
        let viewport = viewport.clone();
        move || {
            let Some(document) = window.document() else {
                return;
            };
            let canvas = document
                .query_selector("canvas")
                .ok()
                .flatten()
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
            // A pinch shrinks the visual viewport too, and is no keyboard.
            let zoomed = (viewport.scale() - 1.0).abs() > 0.01;
            let pan = if zoomed {
                0.0
            } else {
                viewport.offset_top().max(0.0)
            };
            let whole = match &canvas {
                Some(canvas) => {
                    let _ = canvas.style().set_property("top", &format!("{pan}px"));
                    canvas.client_height()
                }
                // A page the browser draws itself is scrolled back.
                None => {
                    if pan > 0.0 {
                        window.scroll_to_with_x_and_y(0.0, 0.0);
                    }
                    document.document_element().map_or(0, |e| e.client_height())
                }
            };
            let (shown, whole) = (viewport.height() - pretend, f64::from(whole));
            crate::host::keyboard_moved(if zoomed || whole - shown < 1.0 {
                f64::INFINITY
            } else {
                shown
            });
        }
    };
    follow();
    let follow = Closure::<dyn FnMut()>::new(follow);
    let f: &JsValue = follow.as_ref();
    for name in ["resize", "scroll"] {
        let _ = viewport.add_event_listener_with_callback(name, f.unchecked_ref());
    }
    // Observed for the life of the app.
    follow.forget();
}

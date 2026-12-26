//! What a browser knows of a page Blitz draws in a canvas.
//!
//! There is no keyboard frame to observe, but a keyboard shrinks the visual
//! viewport and leaves the layout one, which the canvas fills, as it was.
//! Safari also pans the visual viewport down to the focused field: the canvas
//! is moved down with the pan, which keeps the top of the screen in sight,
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

pub fn observe() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(viewport) = window.visual_viewport() else {
        return;
    };
    let follow = {
        let viewport = viewport.clone();
        move || {
            let Some(canvas) = window
                .document()
                .and_then(|d| d.query_selector("canvas").ok().flatten())
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                return;
            };
            // A pinch shrinks the visual viewport too, and is no keyboard.
            let zoomed = (viewport.scale() - 1.0).abs() > 0.01;
            let pan = if zoomed {
                0.0
            } else {
                viewport.offset_top().max(0.0)
            };
            let _ = canvas.style().set_property("top", &format!("{pan}px"));
            let (shown, whole) = (viewport.height(), f64::from(canvas.client_height()));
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

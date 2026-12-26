//! The gallery drawn into a PNG by the renderer its window draws with
//! (vello-gpu), with no window: the look, to put beside another.
//!
//! ```sh
//! cargo run -p unit-gallery --example shot -- out.png               # the top of the page
//! cargo run -p unit-gallery --example shot -- out.png .gallery-scene  # from that element down
//! UNIT_SHOT_SIZE=760x420 UNIT_SHOT_SCALE=2 UNIT_APPEARANCE=dark UNIT_DENSITY=touch UNIT_THEME=soft \
//!     UNIT_SHOT_SCROLL=.gallery-scene-page:120 \
//!     cargo run -p unit-gallery --example shot -- out.png .gallery-scene
//! ```
//!
//! It needs a GPU, as the window does. What moves stands still, as under
//! test, unless something is pressed: `UNIT_SHOT_PRESS` names an element
//! (`[aria-label="More"]`, or `.unit-button ~ Toast` for the one that reads
//! so) to press first, or several (`a then b`), each
//! pressed once the last has settled, and the page is then drawn as it is
//! `UNIT_SHOT_AFTER` seconds after the last (0.08, say: a change part-way),
//! its motion running. With `UNIT_SHOT_HOLD` set the press is held, not let go.
//! `UNIT_SHOT_DRAG=60,0` draws it that far right and down first.
//! `UNIT_SHOT_FINGER` makes the presses a finger's. `UNIT_SHOT_WHEEL` names an
//! element and how far the wheel turns over it after the presses
//! (`.unit-menu:200`: an open menu scrolled down 200). `UNIT_GLASS` draws the
//! theme with its floats and bars of glass, `UNIT_SHOT_SIZE=402x874` is a
//! phone, and `UNIT_PAGE=kit/tab-bar` one of the kit's pages.

use std::sync::Arc;
use std::task::{Context, Waker};

use anyrender::render_to_buffer;
use anyrender_vello_gpu::VelloGpuImageRenderer;
use atomic_refcell::AtomicRefCell;
use blitz_dom::{Document, DocumentConfig};
use blitz_traits::events::{
    BlitzPointerEvent, BlitzPointerId, BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase,
    BlitzWheelSource, MouseEventButton, MouseEventButtons, PointerCoords, PointerDetails, UiEvent,
};
use blitz_traits::shell::{ColorScheme, Viewport};
use dioxus::prelude::*;
use dioxus_native::DioxusDocument;
use keyboard_types::Modifiers;

#[derive(Props, Clone, PartialEq)]
struct Window {
    width: f64,
    height: f64,
    moving: bool,
}

/// A pointer at `x`, `y` in the window, the page scrolled down by `scrolled`.
fn pointer(x: f32, y: f32, scrolled: f32, buttons: MouseEventButtons) -> BlitzPointerEvent {
    BlitzPointerEvent {
        // `UNIT_SHOT_FINGER`: a finger's presses, not the mouse's.
        id: if std::env::var_os("UNIT_SHOT_FINGER").is_some() {
            BlitzPointerId::finger(1)
        } else {
            BlitzPointerId::MOUSE
        },
        is_primary: true,
        coords: PointerCoords {
            page_x: x,
            page_y: y + scrolled,
            screen_x: x,
            screen_y: y,
            client_x: x,
            client_y: y,
        },
        button: MouseEventButton::Main,
        buttons,
        mods: Modifiers::empty(),
        details: PointerDetails::default(),
        element: Default::default(),
        active_pointers: Arc::new(AtomicRefCell::new(Vec::new())),
    }
}

#[allow(non_snake_case)]
fn Sized(window: Window) -> Element {
    rsx! {
        unit_gallery::GallerySized { width: window.width, height: window.height, moving: window.moving }
    }
}

/// The first element matching `spec`: a selector alone, or `selector ~ text` for the first
/// such element reading that.
fn find(doc: &blitz_dom::BaseDocument, spec: &str) -> blitz_traits::node_id::NodeId {
    let (selector, text) = match spec.split_once(" ~ ") {
        Some((selector, text)) => (selector, Some(text)),
        None => (spec, None),
    };
    doc.query_selector_all(selector)
        .ok()
        .into_iter()
        .flatten()
        .find(|id| text.is_none_or(|text| doc.get_node(*id).unwrap().text_content().trim() == text))
        .unwrap_or_else(|| panic!("nothing matches {spec}"))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().expect("usage: shot <out.png> [selector]");
    let from = args.next();
    let env = |name: &str| std::env::var(name).unwrap_or_default();
    let (width, height) = env("UNIT_SHOT_SIZE")
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
        .unwrap_or((760u32, 600u32));
    let scale: f64 = env("UNIT_SHOT_SCALE").parse().unwrap_or(2.0);
    let scheme = match env("UNIT_APPEARANCE").as_str() {
        "dark" => ColorScheme::Dark,
        _ => ColorScheme::Light,
    };
    let (w, h) = (
        (f64::from(width) * scale) as u32,
        (f64::from(height) * scale) as u32,
    );

    let vdom = VirtualDom::new_with_props(
        Sized,
        Window {
            width: f64::from(width),
            height: f64::from(height),
            moving: !env("UNIT_SHOT_PRESS").is_empty(),
        },
    );
    let mut doc = DioxusDocument::new(vdom, DocumentConfig::default());
    doc.inner
        .borrow_mut()
        .set_viewport(Viewport::new(w, h, scale as f32, scheme));
    doc.initial_build();
    let settle = |doc: &mut DioxusDocument| {
        for _ in 0..3 {
            Document::poll(doc, Some(Context::from_waker(Waker::noop())));
            doc.inner.borrow_mut().resolve(0.0);
        }
    };
    settle(&mut doc);

    if let Some(selector) = from {
        let mut inner = doc.inner.borrow_mut();
        let node = find(&inner, &selector);
        let top = inner.get_client_bounding_rect(node).unwrap().y;
        inner.scroll_viewport_by(0.0, -(top - 12.0));
        drop(inner);
        settle(&mut doc);
    }

    // `UNIT_SHOT_SCROLL=.gallery-scene-page:120`: that element, scrolled down so far.
    if let Some((selector, by)) = env("UNIT_SHOT_SCROLL").rsplit_once(':') {
        let mut inner = doc.inner.borrow_mut();
        if let (Ok(Some(node)), Ok(by)) = (inner.query_selector(selector), by.parse::<f64>()) {
            inner.scroll_node_by(node, 0.0, -by);
        }
        drop(inner);
        settle(&mut doc);
    }

    // A press, and the page a moment after it.
    // Presses, one after another has settled, and the page a moment after the last.
    let presses = env("UNIT_SHOT_PRESS");
    let mut now = 0.0;
    let at = |doc: &mut DioxusDocument, seconds: f64| {
        for _ in 0..3 {
            Document::poll(doc, Some(Context::from_waker(Waker::noop())));
            doc.inner.borrow_mut().resolve(seconds);
        }
    };
    let presses: Vec<&str> = presses.split(" then ").filter(|p| !p.is_empty()).collect();
    for (i, press) in presses.iter().enumerate() {
        let last = i + 1 == presses.len();
        let (x, y, scrolled) = {
            let inner = doc.inner.borrow();
            let node = find(&inner, press.strip_prefix("menu:").unwrap_or(press));
            let r = inner.get_client_bounding_rect(node).unwrap();
            (
                (r.x + r.width / 2.0) as f32,
                (r.y + r.height / 2.0) as f32,
                inner.viewport_scroll().y as f32,
            )
        };
        // `menu:selector`: the secondary button, which asks for a context menu.
        let secondary = press.starts_with("menu:");
        let event = |buttons| {
            let mut event = pointer(x, y, scrolled, buttons);
            if secondary {
                event.button = MouseEventButton::Secondary;
            }
            event
        };
        doc.handle_ui_event(UiEvent::PointerMove(event(MouseEventButtons::None)));
        // The pointer is over it a frame before it presses, as a hand's is.
        at(&mut doc, now);
        doc.handle_ui_event(UiEvent::PointerDown(event(if secondary {
            MouseEventButtons::Secondary
        } else {
            MouseEventButtons::Primary
        })));
        at(&mut doc, now);
        // `UNIT_SHOT_DRAG=60,0`: the last press, drawn that far over a fifth
        // of a second, in the system's time.
        if let (true, Some((dx, dy))) = (
            last,
            env("UNIT_SHOT_DRAG")
                .split_once(',')
                .and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?))),
        ) {
            const STEPS: u8 = 12;
            for i in 1..=STEPS {
                let part = f32::from(i) / f32::from(STEPS);
                let to = pointer(
                    x + dx * part,
                    y + dy * part,
                    scrolled,
                    MouseEventButtons::Primary,
                );
                doc.handle_ui_event(UiEvent::PointerMove(to));
                std::thread::sleep(std::time::Duration::from_millis(16));
                now += 0.016;
                at(&mut doc, now);
            }
        }
        // `UNIT_SHOT_HOLD`: the last press is not let go.
        if !last || env("UNIT_SHOT_HOLD").is_empty() {
            doc.handle_ui_event(UiEvent::PointerUp(event(MouseEventButtons::None)));
            at(&mut doc, now);
        }
        now += if last {
            let after: f64 = env("UNIT_SHOT_AFTER").parse().unwrap_or(10.0);
            // What unit moves itself, a lens, goes by the system's clock: it
            // is given the same time, up to where it has come to rest.
            let from = std::time::Instant::now();
            while from.elapsed().as_secs_f64() < after.min(1.5) {
                std::thread::sleep(std::time::Duration::from_millis(8));
                at(&mut doc, now + from.elapsed().as_secs_f64());
            }
            after
        } else {
            // What times itself by the system's clock, not the page's, has
            // settled too: a menu takes no pointer while it pours.
            std::thread::sleep(std::time::Duration::from_millis(300));
            10.0
        };
        at(&mut doc, now);
    }

    // `UNIT_SHOT_WHEEL=.unit-menu:200`: the wheel over that element, so far down.
    if let Some((selector, by)) = env("UNIT_SHOT_WHEEL").rsplit_once(':') {
        let (x, y, scrolled) = {
            let inner = doc.inner.borrow();
            let r = inner
                .get_client_bounding_rect(find(&inner, selector))
                .unwrap();
            (
                (r.x + r.width / 2.0) as f32,
                (r.y + r.height / 2.0) as f32,
                inner.viewport_scroll().y as f32,
            )
        };
        let over = pointer(x, y, scrolled, MouseEventButtons::None);
        let coords = over.coords;
        doc.handle_ui_event(UiEvent::PointerMove(over));
        doc.handle_ui_event(UiEvent::Wheel(BlitzWheelEvent {
            delta: BlitzWheelDelta::Pixels(0.0, -by.parse::<f64>().unwrap_or(0.0)),
            phase: BlitzWheelPhase::Moved,
            source: BlitzWheelSource::Unknown,
            coords,
            buttons: MouseEventButtons::None,
            mods: Modifiers::empty(),
            element: Default::default(),
        }));
        at(&mut doc, now);
    }

    let buffer = render_to_buffer::<VelloGpuImageRenderer, _>(
        |scene| blitz_paint::paint_scene(scene, &mut doc.inner.borrow_mut(), scale, w, h, 0, 0),
        w,
        h,
    );
    image::save_buffer(&out, &buffer, w, h, image::ColorType::Rgba8).expect("the image is written");
}

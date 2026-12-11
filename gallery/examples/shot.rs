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
//! test.

use std::task::{Context, Waker};

use anyrender::render_to_buffer;
use anyrender_vello_gpu::VelloGpuImageRenderer;
use blitz_dom::{Document, DocumentConfig};
use blitz_traits::shell::{ColorScheme, Viewport};
use dioxus::prelude::*;
use dioxus_native::DioxusDocument;

#[derive(Props, Clone, PartialEq)]
struct Window {
    width: f64,
    height: f64,
}

#[allow(non_snake_case)]
fn Sized(window: Window) -> Element {
    rsx! {
        unit_gallery::GallerySized { width: window.width, height: window.height }
    }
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
        let node = inner
            .query_selector(&selector)
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("nothing matches {selector}"));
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

    let buffer = render_to_buffer::<VelloGpuImageRenderer, _>(
        |scene| blitz_paint::paint_scene(scene, &mut doc.inner.borrow_mut(), scale, w, h, 0, 0),
        w,
        h,
    );
    image::save_buffer(&out, &buffer, w, h, image::ColorType::Rgba8).expect("the image is written");
}

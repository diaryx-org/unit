//! unit's `Frame` laid out by Blitz with no window: what it shows and where,
//! by the window's room and never its platform.

use std::task::{Context, Waker};

use blitz_dom::{Document, DocumentConfig};
use blitz_traits::shell::{ColorScheme, Viewport};
use dioxus::prelude::*;
use dioxus_native::DioxusDocument;
use unit::{Density, Insets, Theme, Window};
use unit_gallery::framed::Framed;

#[derive(Props, Clone, PartialEq)]
struct Asked {
    window: Window,
    theme: Theme,
    editor: bool,
}

#[allow(non_snake_case)]
fn Page(asked: Asked) -> Element {
    let density = if asked.window.touch {
        Density::Touch
    } else {
        Density::Regular
    };
    rsx! { Framed { told: asked.window, density, theme: asked.theme, editor: asked.editor } }
}

fn page(window: Window, theme: Theme, editor: bool) -> DioxusDocument {
    let vdom = VirtualDom::new_with_props(
        Page,
        Asked {
            window,
            theme,
            editor,
        },
    );
    let config = DocumentConfig {
        font_ctx: Some(blitz_dom::build_single_font_ctx(include_bytes!(
            "../blitz/InterVariable.ttf"
        ))),
        ..Default::default()
    };
    let mut doc = DioxusDocument::new(vdom, config);
    doc.inner.borrow_mut().set_viewport(Viewport::new(
        window.width as u32,
        window.height as u32,
        1.0,
        ColorScheme::Light,
    ));
    doc.initial_build();
    for _ in 0..3 {
        Document::poll(&mut doc, Some(Context::from_waker(Waker::noop())));
        doc.inner.borrow_mut().resolve(0.0);
    }
    doc
}

/// Left, top, width and height of what `selector` finds, if it is there.
fn rect(doc: &DioxusDocument, selector: &str) -> Option<(f64, f64, f64, f64)> {
    let inner = doc.inner.borrow();
    let node = inner.query_selector(selector).unwrap()?;
    let r = inner.get_client_bounding_rect(node)?;
    Some((r.x, r.y, r.width, r.height))
}

fn phone(keyboard: f64) -> Window {
    Window {
        width: 393.0,
        height: 852.0,
        safe: Insets {
            top: 59.0,
            bottom: 34.0,
            ..Insets::default()
        },
        keyboard,
        touch: true,
    }
}

fn desktop() -> Window {
    Window {
        width: 1000.0,
        height: 700.0,
        ..Window::default()
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.6
}

#[test]
fn a_phone_has_a_dock_and_a_desktop_a_sidebar_in_every_theme() {
    for theme in Theme::all() {
        let name = theme.name;
        let doc = page(phone(0.0), theme.clone(), false);
        assert!(rect(&doc, ".unit-sidebar").is_none(), "{name}");
        let dock = rect(&doc, ".unit-dock-items").expect(name);
        assert!(dock.1 + dock.3 <= 852.0 - 34.0 + 0.6, "{name}: {dock:?}");
        let doc = page(desktop(), theme, false);
        assert!(rect(&doc, ".unit-dock").is_none(), "{name}");
        let side = rect(&doc, ".unit-sidebar").expect(name);
        assert!(
            near(side.2, 264.0) && near(side.3, 700.0),
            "{name}: {side:?}"
        );
        let bar = rect(&doc, ".unit-navbar").expect(name);
        assert!(near(bar.0, 264.0) && near(bar.2, 736.0), "{name}: {bar:?}");
    }
}

#[test]
fn a_tablet_has_a_sidebar_and_a_phone_on_its_side_a_dock() {
    let tablet = Window {
        width: 1133.0,
        height: 744.0,
        touch: true,
        ..Window::default()
    };
    assert!(rect(&page(tablet, Theme::ios(), false), ".unit-sidebar").is_some());
    let sideways = Window {
        width: 852.0,
        height: 393.0,
        touch: true,
        ..Window::default()
    };
    let doc = page(sideways, Theme::ios(), false);
    assert!(rect(&doc, ".unit-sidebar").is_none());
    let dock = rect(&doc, ".unit-dock").unwrap();
    assert!(near(dock.2, 480.0) && near(dock.0, 186.0), "{dock:?}");
}

/// What `use_room` says the bars cover is what they are laid out to: the
/// page's own box ends where each begins, floating or flat.
#[test]
fn the_room_a_page_reads_is_what_the_bars_leave() {
    for theme in Theme::all() {
        let name = theme.name;
        for window in [phone(0.0), phone(336.0), desktop()] {
            let doc = page(window, theme.clone(), true);
            let own = rect(&doc, ".framed-own").unwrap();
            let top = rect(&doc, ".unit-navbar").unwrap();
            let foot = rect(&doc, ".unit-toolbar").unwrap();
            // A bar that floats keeps its margin on the page's side too.
            let margin = if window.touch {
                theme.shape.bar_inset
            } else {
                0.0
            };
            let at = format!("{name}, {window:?}: page {own:?}, top {top:?}, foot {foot:?}");
            assert!(near(own.1, top.1 + top.3 + margin), "{at}");
            assert!(near(own.1 + own.3, foot.1 - margin), "{at}");
        }
    }
}

#[test]
fn the_dock_goes_and_the_toolbar_rises_with_the_keyboard() {
    let doc = page(phone(336.0), Theme::ios(), true);
    assert!(rect(&doc, ".unit-dock").is_none());
    let bar = rect(&doc, ".unit-toolbar").unwrap();
    assert!(near(bar.1 + bar.3 + 8.0, 852.0 - 336.0), "{bar:?}");
}

#[test]
fn a_lists_last_row_scrolls_clear_of_the_dock() {
    let doc = page(phone(0.0), Theme::ios(), false);
    let inner = doc.inner.borrow();
    let scroll = inner.query_selector(".unit-frame-scroll").unwrap().unwrap();
    let node = inner.get_node(scroll).unwrap();
    let padding = node.final_layout().padding;
    assert!(near(f64::from(padding.top), 59.0 + 44.0 + 16.0));
    assert!(near(f64::from(padding.bottom), 34.0 + 54.0 + 16.0));
}

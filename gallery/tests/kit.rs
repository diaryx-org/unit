//! The kit laid out by Blitz with no window: what it shows is the size
//! UiUi's is, and its pages are gone to and come back from.

use std::sync::Arc;
use std::task::{Context, Waker};

use atomic_refcell::AtomicRefCell;
use blitz_dom::{Document, DocumentConfig};
use blitz_traits::events::{
    BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
    PointerDetails, UiEvent,
};
use blitz_traits::node_id::NodeId;
use blitz_traits::shell::{ColorScheme, Viewport};
use dioxus::prelude::*;
use dioxus_native::DioxusDocument;
use keyboard_types::Modifiers;
use unit::prelude::*;
use unit_gallery::kit::{Demo, Kit};

#[derive(Props, Clone, PartialEq)]
struct Asked {
    first: Option<Demo>,
    width: f64,
}

#[allow(non_snake_case)]
fn Page(asked: Asked) -> Element {
    rsx! {
        UnitRoot { theme: Theme::ios(), density: Density::Touch, motion: MotionSetting::Reduced,
            Tell { width: asked.width }
            Kit { first: asked.first, dark: false, ondark: |_| {} }
        }
    }
}

#[component]
fn Tell(width: f64) -> Element {
    use_unit().set_viewport(width, HEIGHT);
    rsx! {}
}

const HEIGHT: f64 = 874.0;

fn settle(doc: &mut DioxusDocument) {
    for _ in 0..3 {
        Document::poll(doc, Some(Context::from_waker(Waker::noop())));
        doc.inner.borrow_mut().resolve(0.0);
    }
}

fn page(first: Option<Demo>, width: f64) -> DioxusDocument {
    let config = DocumentConfig {
        font_ctx: Some(blitz_dom::build_single_font_ctx(include_bytes!(
            "../blitz/InterVariable.ttf"
        ))),
        ..Default::default()
    };
    let mut doc = DioxusDocument::new(
        VirtualDom::new_with_props(Page, Asked { first, width }),
        config,
    );
    doc.inner.borrow_mut().set_viewport(Viewport::new(
        width as u32,
        HEIGHT as u32,
        1.0,
        ColorScheme::Light,
    ));
    doc.initial_build();
    settle(&mut doc);
    doc
}

/// The elements `selector` finds that read `text`, or all of them.
fn all(doc: &DioxusDocument, selector: &str, text: Option<&str>) -> Vec<NodeId> {
    let inner = doc.inner.borrow();
    let found = inner.query_selector_all(selector).unwrap();
    found
        .into_iter()
        .filter(|id| text.is_none_or(|t| inner.get_node(*id).unwrap().text_content().trim() == t))
        .collect()
}

/// Left, top, width and height.
fn rect(doc: &DioxusDocument, node: NodeId) -> (f64, f64, f64, f64) {
    let r = doc.inner.borrow().get_client_bounding_rect(node).unwrap();
    (r.x, r.y, r.width, r.height)
}

fn press(doc: &mut DioxusDocument, selector: &str, text: Option<&str>) {
    let node = *all(doc, selector, text).first().expect(selector);
    let (x, y, w, h) = rect(doc, node);
    let (x, y) = ((x + w / 2.0) as f32, (y + h / 2.0) as f32);
    let at = |buttons| BlitzPointerEvent {
        id: BlitzPointerId::MOUSE,
        is_primary: true,
        coords: PointerCoords {
            page_x: x,
            page_y: y,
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
    };
    doc.handle_ui_event(UiEvent::PointerMove(at(MouseEventButtons::None)));
    doc.handle_ui_event(UiEvent::PointerDown(at(MouseEventButtons::Primary)));
    settle(doc);
    doc.handle_ui_event(UiEvent::PointerUp(at(MouseEventButtons::None)));
    settle(doc);
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.1
}

#[test]
fn a_page_is_pushed_over_the_list_and_goes_back() {
    let mut doc = page(None, 402.0);
    let away = |doc: &DioxusDocument| all(doc, ".kit-page[aria-hidden]", None).len() == 1;
    assert!(away(&doc));
    press(&mut doc, ".unit-row", Some("Alert"));
    assert!(!away(&doc));
    assert_eq!(all(&doc, ".kit-bar-title", Some("Alert")).len(), 1);
    press(&mut doc, ".kit-bar [aria-label=\"Back\"]", None);
    assert!(away(&doc));
}

#[test]
fn a_wide_window_has_the_list_beside_the_page() {
    let doc = page(None, 1100.0);
    let (list, page) = (
        rect(&doc, all(&doc, ".kit-list", None)[0]),
        rect(&doc, all(&doc, ".kit-page", None)[0]),
    );
    assert!(list.0 + list.2 <= page.0 + 1.0, "{list:?} {page:?}");
    assert!(all(&doc, ".kit-bar [aria-label=\"Back\"]", None).is_empty());
}

/// UiUi's: 86 to a place and 16 more, 62 high, in the middle.
#[test]
fn a_tab_bar_of_glass_is_as_long_as_its_places_need() {
    let mut doc = page(Some(Demo::TabBar), 402.0);
    let bar = rect(&doc, all(&doc, ".unit-tabbar-pane", None)[0]);
    assert!(near(bar.2, 274.0) && near(bar.3, 62.0), "{bar:?}");
    assert!(near(bar.0, 64.0), "{bar:?}");
    press(&mut doc, "[aria-label=\"Search\"]", None);
    assert_eq!(
        all(&doc, ".kit-caption-state", Some("Selected: Search")).len(),
        1
    );
}

/// UiUi's: 320 wide, its buttons 48 high and side by side while there are two
/// and their words fit.
#[test]
fn an_alert_lays_its_buttons_side_by_side_or_stacks_them() {
    for (name, stacked) in [
        ("One Action", false),
        ("Two Actions", false),
        ("Three Actions", true),
        ("Long Action Titles", true),
    ] {
        let mut doc = page(Some(Demo::Alert), 402.0);
        press(&mut doc, ".unit-row", Some(name));
        let alert = rect(&doc, all(&doc, ".unit-alert", None)[0]);
        assert!(near(alert.2, 320.0), "{name}: {alert:?}");
        let buttons: Vec<_> = all(&doc, ".unit-alert button", None)
            .into_iter()
            .map(|b| rect(&doc, b))
            .collect();
        for b in &buttons {
            assert!(near(b.3, 48.0), "{name}: {buttons:?}");
            let wide = if buttons.len() == 1 || stacked {
                288.0
            } else {
                140.0
            };
            assert!(near(b.2, wide), "{name}: {buttons:?}");
        }
        if let [a, b, ..] = buttons[..] {
            assert_eq!(b.1 > a.1 + 1.0, stacked, "{name}: {buttons:?}");
        }
    }
}

#[test]
fn an_alert_answers_and_goes_and_its_disabled_button_does_neither() {
    let mut doc = page(Some(Demo::Alert), 402.0);
    press(&mut doc, ".unit-row", Some("Disabled Action"));
    press(&mut doc, ".unit-alert button", Some("Continue"));
    let shown = |doc: &DioxusDocument| {
        let place = ".kit-page .unit-modal-place[style*=\"display: none\"]";
        all(doc, place, None).is_empty()
    };
    assert!(shown(&doc));
    press(&mut doc, ".unit-alert button", Some("Cancel"));
    assert!(!shown(&doc));
    assert_eq!(
        all(&doc, ".unit-section-footer", Some("Chose “Cancel”.")).len(),
        1
    );
}

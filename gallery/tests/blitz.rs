//! The gallery laid out by Blitz with no window, and pressed, tapped and
//! typed at as a window's events would: what breaks Blitz's layout, a
//! control that a finger cannot press, or a tree that assistive tech cannot
//! read breaks here, in a test.

use std::cell::RefCell;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use accesskit::{Node, NodeId as AxId, Role, Toggled};
use atomic_refcell::AtomicRefCell;
use blitz_dom::{Document, DocumentConfig};
use blitz_traits::events::{
    BlitzKeyEvent, BlitzPointerEvent, BlitzPointerId, KeyState, MouseEventButton,
    MouseEventButtons, PointerCoords, PointerDetails, UiEvent,
};
use blitz_traits::node_id::NodeId;
use blitz_traits::shell::{ColorScheme, Viewport};
use dioxus::prelude::*;
use dioxus_native::DioxusDocument;
use keyboard_types::{Code, Key, Location, Modifiers, NamedKey};

/// A page in the face the canvas build carries, for every family a stylesheet
/// names, and none of the machine's: how wide a word is, and so whether a
/// label fits, is then the same on every machine. CI's own face is wider.
fn in_inter() -> DocumentConfig {
    DocumentConfig {
        font_ctx: Some(blitz_dom::build_single_font_ctx(include_bytes!(
            "../blitz/InterVariable.ttf"
        ))),
        ..Default::default()
    }
}

/// A window's size, as its host tells unit.
#[derive(Props, Clone, PartialEq)]
struct Window {
    width: f64,
    height: f64,
}

/// The gallery, told its window's size.
#[allow(non_snake_case)]
fn Sized(window: Window) -> Element {
    rsx! {
        unit_gallery::GallerySized { width: window.width, height: window.height }
    }
}

/// The gallery, `width` × `height` CSS pixels, built and laid out.
fn page(width: u32, height: u32) -> DioxusDocument {
    let vdom = VirtualDom::new_with_props(
        Sized,
        Window {
            width: width as f64,
            height: height as f64,
        },
    );
    let mut doc = DioxusDocument::new(vdom, in_inter());
    doc.inner
        .borrow_mut()
        .set_viewport(Viewport::new(width, height, 1.0, ColorScheme::Light));
    doc.initial_build();
    settle(&mut doc);
    doc
}

/// Poll the page and lay it out, as a window's turn and its next frame do.
fn settle(doc: &mut DioxusDocument) {
    for _ in 0..3 {
        Document::poll(doc, Some(Context::from_waker(Waker::noop())));
        doc.inner.borrow_mut().resolve(0.0);
    }
}

/// The first element matching `selector` whose text is `text`.
fn find(doc: &DioxusDocument, selector: &str, text: &str) -> NodeId {
    let inner = doc.inner.borrow();
    let all = inner.query_selector_all(selector).unwrap();
    let text_of = |id: NodeId| inner.get_node(id).unwrap().text_content();
    // Exactly, or after a mark drawn before it: a checkbox's tick.
    *all.iter()
        .find(|&&id| text_of(id).trim() == text)
        .or_else(|| all.iter().find(|&&id| text_of(id).trim().ends_with(text)))
        .unwrap_or_else(|| panic!("no {selector} reading {text:?}"))
}

/// The box of `node`. A box under a hidden one keeps the box it last had:
/// ask whether the box that is hidden is displayed.: left, top, width, height.
fn rect(doc: &DioxusDocument, node: NodeId) -> (f64, f64, f64, f64) {
    let r = doc.inner.borrow().get_client_bounding_rect(node).unwrap();
    (r.x, r.y, r.width, r.height)
}

fn pointer(id: BlitzPointerId, x: f64, y: f64, buttons: MouseEventButtons) -> BlitzPointerEvent {
    let (x, y) = (x as f32, y as f32);
    BlitzPointerEvent {
        id,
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
    }
}

/// A press and release at the middle of `node`, by `id`: the mouse or a
/// finger.
fn tap_by(doc: &mut DioxusDocument, node: NodeId, id: BlitzPointerId) {
    let (x, y, w, h) = rect(doc, node);
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    doc.handle_ui_event(UiEvent::PointerMove(pointer(
        id,
        x,
        y,
        MouseEventButtons::None,
    )));
    doc.handle_ui_event(UiEvent::PointerDown(pointer(
        id,
        x,
        y,
        MouseEventButtons::Primary,
    )));
    settle(doc);
    doc.handle_ui_event(UiEvent::PointerUp(pointer(
        id,
        x,
        y,
        MouseEventButtons::None,
    )));
    settle(doc);
}

fn click(doc: &mut DioxusDocument, node: NodeId) {
    tap_by(doc, node, BlitzPointerId::MOUSE);
}

fn tap(doc: &mut DioxusDocument, node: NodeId) {
    tap_by(doc, node, BlitzPointerId::finger(1));
}

fn key(doc: &mut DioxusDocument, key: Key) {
    let event = |state| BlitzKeyEvent {
        key: key.clone(),
        code: Code::Unidentified,
        modifiers: Modifiers::empty(),
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state,
        text: None,
    };
    doc.handle_ui_event(UiEvent::KeyDown(event(KeyState::Pressed)));
    doc.handle_ui_event(UiEvent::KeyUp(event(KeyState::Released)));
    settle(doc);
}

/// What the gallery says the last control did.
fn said(doc: &DioxusDocument) -> String {
    let inner = doc.inner.borrow();
    let node = inner.query_selector(".gallery-said").unwrap().unwrap();
    inner
        .get_node(node)
        .unwrap()
        .text_content()
        .trim()
        .to_string()
}

fn displayed(doc: &DioxusDocument, node: NodeId) -> bool {
    let (_, _, w, h) = rect(doc, node);
    w > 0.0 && h > 0.0
}

#[test]
fn the_gallery_lays_out_on_a_desktop_and_a_phone() {
    for (w, h) in [(1200, 800), (390, 844)] {
        let doc = page(w, h);
        let root = doc
            .inner
            .borrow()
            .query_selector(".unit-root")
            .unwrap()
            .unwrap();
        let (_, _, rw, _) = rect(&doc, root);
        assert_eq!(rw, w as f64, "the root fills the page's width");
    }
}

#[test]
fn a_button_is_pressed_by_the_mouse_and_by_a_finger() {
    let mut doc = page(1200, 800);
    let primary = find(&doc, "button", "Primary");
    click(&mut doc, primary);
    assert_eq!(said(&doc), "Primary pressed.");
    let ghost = find(&doc, "button", "Ghost");
    tap(&mut doc, ghost);
    assert_eq!(said(&doc), "Ghost pressed.");
    let disabled = find(&doc, "button", "Disabled");
    click(&mut doc, disabled);
    assert_eq!(
        said(&doc),
        "Ghost pressed.",
        "a disabled button does nothing"
    );
}

#[test]
fn a_menu_opens_under_its_button_inside_the_page_and_picks() {
    for finger in [false, true] {
        let mut doc = page(1200, 800);
        let edit = find(&doc, "button", "Edit");
        let (bx, by, _, bh) = rect(&doc, edit);
        if finger {
            tap(&mut doc, edit)
        } else {
            click(&mut doc, edit)
        }
        let menu = doc
            .inner
            .borrow()
            .query_selector(".unit-menu")
            .unwrap()
            .unwrap();
        assert!(displayed(&doc, menu), "the menu is shown");
        let (mx, my, mw, mh) = rect(&doc, menu);
        assert_eq!(mx, bx, "under the button's left edge");
        assert!(
            (my - (by + bh)).abs() < 4.0,
            "under the button: {my} vs {}",
            by + bh
        );
        assert!(mx + mw <= 1200.0 && my + mh <= 800.0);
        let copy = find(&doc, ".unit-item", "Copy⌘C");
        if finger {
            tap(&mut doc, copy)
        } else {
            click(&mut doc, copy)
        }
        assert_eq!(said(&doc), "Menu item 2 chosen.");
        assert!(!displayed(&doc, menu), "the menu closed");
    }
}

/// A mouse's press opens a menu button's menu, to be dragged down and let go
/// on an item. A finger's press opens nothing: it may be setting off to
/// scroll the toolbar the button is in, and the menu is its tap's.
#[test]
fn a_menu_button_opens_on_a_mouses_press_and_a_fingers_tap() {
    let mut doc = page(1200, 800);
    let edit = find(&doc, "button", "Edit");
    let (x, y, w, h) = rect(&doc, edit);
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    let down = |doc: &mut DioxusDocument, id| {
        doc.handle_ui_event(UiEvent::PointerDown(pointer(
            id,
            x,
            y,
            MouseEventButtons::Primary,
        )));
        settle(doc);
    };
    let up = |doc: &mut DioxusDocument, id, y| {
        doc.handle_ui_event(UiEvent::PointerUp(pointer(
            id,
            x,
            y,
            MouseEventButtons::None,
        )));
        settle(doc);
    };
    let finger = BlitzPointerId::finger(1);

    // A finger's tap opens it, and not before it lifts.
    down(&mut doc, finger);
    assert!(!menu_open(&doc), "a finger's press opens nothing");
    up(&mut doc, finger, y);
    assert!(menu_open(&doc), "a finger's tap opens the menu");
    key(&mut doc, Key::Named(NamedKey::Escape));
    assert!(!menu_open(&doc));

    // The mouse opens it as it goes down.
    down(&mut doc, BlitzPointerId::MOUSE);
    assert!(menu_open(&doc), "a mouse's press opens the menu");
    up(&mut doc, BlitzPointerId::MOUSE, y);
    assert!(
        menu_open(&doc),
        "and its release on the button leaves it open"
    );
    key(&mut doc, Key::Named(NamedKey::Escape));

    // A finger that drags away opens nothing, down or lifted.
    down(&mut doc, finger);
    assert!(!menu_open(&doc));
    for step in 1..=6 {
        doc.handle_ui_event(UiEvent::PointerMove(pointer(
            finger,
            x,
            y + step as f64 * 10.0,
            MouseEventButtons::Primary,
        )));
        settle(&mut doc);
    }
    up(&mut doc, finger, y + 60.0);
    assert!(!menu_open(&doc), "nor does its drag");
}

/// A mouse let go on an item picks it, wherever it was pressed: it is
/// dragged there from the menu's button. A finger picks only the item it
/// came down on: one that has moved was scrolling the menu, or trying to.
#[test]
fn a_finger_that_moves_across_a_menu_picks_nothing() {
    for finger in [true, false] {
        let mut doc = page(1200, 800);
        let edit = find(&doc, "button", "Edit");
        if finger {
            tap(&mut doc, edit)
        } else {
            click(&mut doc, edit)
        }
        assert!(menu_open(&doc));
        let had = said(&doc);
        let id = if finger {
            BlitzPointerId::finger(1)
        } else {
            BlitzPointerId::MOUSE
        };
        let (x, y, w, h) = rect(&doc, find(&doc, ".unit-item", "Copy⌘C"));
        let (x, y) = (x + w / 2.0, y + h / 2.0);
        // Down on the item above, across to this one, and up.
        doc.handle_ui_event(UiEvent::PointerDown(pointer(
            id,
            x,
            y - h,
            MouseEventButtons::Primary,
        )));
        settle(&mut doc);
        for step in 1..=4 {
            doc.handle_ui_event(UiEvent::PointerMove(pointer(
                id,
                x,
                y - h + h * step as f64 / 4.0,
                MouseEventButtons::Primary,
            )));
            settle(&mut doc);
        }
        doc.handle_ui_event(UiEvent::PointerUp(pointer(
            id,
            x,
            y,
            MouseEventButtons::None,
        )));
        settle(&mut doc);
        if finger {
            assert_eq!(said(&doc), had, "a finger's drag picks no item");
            assert!(menu_open(&doc), "and leaves the menu open");
        } else {
            assert_eq!(said(&doc), "Menu item 2 chosen.");
        }
    }
}

#[test]
fn a_press_outside_a_menu_closes_it_and_presses_nothing() {
    let mut doc = page(1200, 800);
    let edit = find(&doc, "button", "Edit");
    click(&mut doc, edit);
    let primary = find(&doc, "button", "Primary");
    click(&mut doc, primary);
    let menu = doc
        .inner
        .borrow()
        .query_selector(".unit-menu")
        .unwrap()
        .unwrap();
    assert!(!displayed(&doc, menu));
    assert_eq!(said(&doc), "Nothing yet.");
}

#[test]
fn a_submenu_opens_beside_its_item() {
    let mut doc = page(1200, 800);
    let edit = find(&doc, "button", "Edit");
    click(&mut doc, edit);
    let heading = find(&doc, ".unit-item", "Heading");
    let (hx, hy, hw, hh) = rect(&doc, heading);
    doc.handle_ui_event(UiEvent::PointerMove(pointer(
        BlitzPointerId::MOUSE,
        hx + hw / 2.0,
        hy + hh / 2.0,
        MouseEventButtons::None,
    )));
    settle(&mut doc);
    let inner = doc.inner.borrow();
    let levels = inner.query_selector_all(".unit-menu").unwrap();
    drop(inner);
    let (px, _, pw, _) = rect(&doc, levels[0]);
    let (sx, sy, _, sh) = rect(&doc, levels[1]);
    assert!(displayed(&doc, levels[1]), "the submenu is shown");
    assert!(sx > px + pw - 10.0, "beside its parent");
    // Its first item level with the parent's, unless that would take it past
    // the window's bottom: then as far up as keeps it inside.
    let level = (sy - (hy - 5.0)).abs() < 3.0;
    let kept_in = sy < hy && sy + sh <= 800.0 && sy + sh > 800.0 - 20.0;
    assert!(level || kept_in, "{sy} {sh} by {hy}");
}

#[test]
fn a_dialog_opens_centred_and_its_buttons_answer() {
    let mut doc = page(1200, 800);
    let confirm = find(&doc, "button", "Confirm…");
    click(&mut doc, confirm);
    let place = doc
        .inner
        .borrow()
        .query_selector(".unit-dialog-place")
        .unwrap()
        .unwrap();
    let dialog = doc
        .inner
        .borrow()
        .query_selector(".unit-dialog-place .unit-dialog")
        .unwrap()
        .unwrap();
    assert!(displayed(&doc, dialog));
    let (dx, dy, dw, dh) = rect(&doc, dialog);
    assert!(
        (dx + dw / 2.0 - 600.0).abs() < 2.0,
        "centred across: {dx} + {dw}/2"
    );
    assert!(
        (dy + dh / 2.0 - 400.0).abs() < 2.0,
        "and down, as a modal is: {dy} + {dh}/2"
    );
    let delete = find(&doc, ".unit-dialog-place button", "Delete");
    tap(&mut doc, delete);
    assert_eq!(said(&doc), "The alert answered Ok(\"\").");
    assert!(!displayed(&doc, place));
}

#[test]
fn a_press_on_a_dialogs_scrim_cancels_it_and_the_wheel_there_scrolls_nothing() {
    use blitz_traits::events::{
        BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource,
    };
    let mut doc = page(1200, 800);
    let confirm = find(&doc, "button", "Confirm…");
    click(&mut doc, confirm);
    let place = first(&doc, ".unit-dialog-place");
    assert!(displayed(&doc, place));
    // The wheel over the scrim: the page under it stays where it was.
    let before = doc.inner.borrow().viewport_scroll().y;
    let (x, y) = (100.0f32, 700.0f32);
    doc.handle_ui_event(UiEvent::PointerMove(pointer(
        BlitzPointerId::MOUSE,
        100.0,
        700.0,
        MouseEventButtons::None,
    )));
    doc.handle_ui_event(UiEvent::Wheel(BlitzWheelEvent {
        delta: BlitzWheelDelta::Pixels(0.0, -200.0),
        phase: BlitzWheelPhase::Moved,
        source: BlitzWheelSource::Unknown,
        coords: PointerCoords {
            page_x: x,
            page_y: y + before as f32,
            screen_x: x,
            screen_y: y,
            client_x: x,
            client_y: y,
        },
        buttons: MouseEventButtons::None,
        mods: Modifiers::empty(),
        element: Default::default(),
    }));
    settle(&mut doc);
    assert_eq!(
        doc.inner.borrow().viewport_scroll().y,
        before,
        "the page stayed"
    );
    // A press on the scrim, beside the dialog: Cancel, as Escape is.
    click_at(&mut doc, 100.0, 700.0, Modifiers::empty());
    assert_eq!(said(&doc), "The alert answered Cancel.");
    assert!(!displayed(&doc, place));
    assert_eq!(
        said(&doc),
        "The alert answered Cancel.",
        "and nothing under it was pressed"
    );
    // The same above an action sheet.
    let actions = find(&doc, "button", "Actions…");
    click(&mut doc, actions);
    click_at(&mut doc, 600.0, 100.0, Modifiers::empty());
    assert_eq!(said(&doc), "Action None chosen.");
}

#[test]
fn a_dialog_fits_a_phone() {
    let mut doc = page(390, 844);
    let confirm = find(&doc, "button", "Confirm…");
    tap(&mut doc, confirm);
    let dialog = doc
        .inner
        .borrow()
        .query_selector(".unit-dialog-place .unit-dialog")
        .unwrap()
        .unwrap();
    let (dx, _, dw, _) = rect(&doc, dialog);
    assert!(dx >= 0.0 && dx + dw <= 390.0, "{dx} + {dw}");
}

#[test]
fn a_modal_of_the_pages_own_opens_and_closes() {
    let mut doc = page(1200, 800);
    let open = find(&doc, "button", "Modal…");
    click(&mut doc, open);
    let modal = doc
        .inner
        .borrow()
        .query_selector(".unit-modal-place")
        .unwrap()
        .unwrap();
    assert!(displayed(&doc, modal));
    let done = find(&doc, ".unit-modal button", "Done");
    click(&mut doc, done);
    assert_eq!(said(&doc), "Modal done.");
    assert!(!displayed(&doc, modal));
}

#[test]
fn checkboxes_switches_and_radios_change_on_a_tap() {
    let mut doc = page(1200, 800);
    let check = find(&doc, "[role=checkbox]", "Check spelling");
    let attr = |doc: &DioxusDocument, n: NodeId, a: &str| {
        let inner = doc.inner.borrow();
        let el = inner.get_node(n).unwrap();
        el.element_data().and_then(|e| {
            e.attrs()
                .iter()
                .find(|x| &*x.name.local == a)
                .map(|x| x.value.clone())
        })
    };
    assert_eq!(attr(&doc, check, "aria-checked").as_deref(), Some("true"));
    tap(&mut doc, check);
    assert_eq!(attr(&doc, check, "aria-checked").as_deref(), Some("false"));
    let large = find(&doc, "[role=radio]", "Large");
    tap(&mut doc, large);
    assert_eq!(attr(&doc, large, "aria-checked").as_deref(), Some("true"));
}

#[test]
fn a_swatch_and_a_step_change_on_a_tap() {
    let mut doc = page(1200, 800);
    let only = |doc: &DioxusDocument, selector: &str| {
        doc.inner
            .borrow()
            .query_selector(selector)
            .unwrap()
            .unwrap_or_else(|| panic!("no {selector}"))
    };
    let sky = only(&doc, "[role=radio][aria-label=Sky]");
    assert_eq!(attr(&doc, sky, "aria-checked").as_deref(), Some("false"));
    tap(&mut doc, sky);
    assert_eq!(attr(&doc, sky, "aria-checked").as_deref(), Some("true"));
    // Random moves the choice on from Sky to Ink.
    let random = only(&doc, ".unit-swatch-action");
    tap(&mut doc, random);
    let ink = only(&doc, "[role=radio][aria-label=Ink]");
    assert_eq!(attr(&doc, ink, "aria-checked").as_deref(), Some("true"));
    // The stepper's second half is +.
    let stepper = only(&doc, "[role=spinbutton]");
    assert_eq!(
        attr(&doc, stepper, "aria-valuetext").as_deref(),
        Some("9:00")
    );
    let plus = doc.inner.borrow().query_selector_all(".unit-step").unwrap()[1];
    tap(&mut doc, plus);
    assert_eq!(
        attr(&doc, stepper, "aria-valuetext").as_deref(),
        Some("10:00")
    );
    // Its keys, once it is pressed: Down steps back.
    key(&mut doc, Key::Named(NamedKey::ArrowDown));
    assert_eq!(
        attr(&doc, stepper, "aria-valuetext").as_deref(),
        Some("9:00")
    );
}

#[test]
fn a_tree_row_shows_its_count_and_opens_its_menu_on_a_right_click() {
    let mut doc = page(1200, 800);
    let journal = doc
        .inner
        .borrow()
        .query_selector("[role=treeitem][aria-label=Journal]")
        .unwrap()
        .unwrap();
    assert!(
        doc.inner
            .borrow()
            .get_node(journal)
            .unwrap()
            .text_content()
            .contains('2')
    );
    let (x, y, w, h) = rect(&doc, journal);
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    let mut right = pointer(BlitzPointerId::MOUSE, x, y, MouseEventButtons::Secondary);
    right.button = MouseEventButton::Secondary;
    doc.handle_ui_event(UiEvent::PointerDown(right.clone()));
    doc.handle_ui_event(UiEvent::PointerUp(right));
    settle(&mut doc);
    assert_eq!(said(&doc), "Journal's menu.");
}

#[test]
fn touch_density_draws_menu_rows_the_height_their_geometry_assumes() {
    let mut doc = page(390, 844);
    let touch = find(&doc, ".unit-segment", "Touch");
    tap(&mut doc, touch);
    let edit = find(&doc, "button", "Edit");
    tap(&mut doc, edit);
    let cut = find(&doc, ".unit-item", "Cut⌘X");
    let (_, _, w, h) = rect(&doc, cut);
    assert_eq!(h, unit::menu::Sizes::TOUCH.item);
    let menu = doc
        .inner
        .borrow()
        .query_selector(".unit-menu")
        .unwrap()
        .unwrap();
    let (mx, _, mw, _) = rect(&doc, menu);
    assert!(mx >= 0.0 && mx + mw <= 390.0, "inside a phone's width");
    assert!(w > 0.0);
}

/// A menu too tall for the page scrolls, and the next one opened starts at
/// its first row: the level's element is the same one, and would otherwise
/// keep how far the last was scrolled, with its rows out of its top.
#[test]
fn a_menu_opens_at_its_first_row_after_one_that_was_scrolled() {
    // A page too short for the menu, scrolled to its button — under the
    // gallery's own bar, which stays put — so that the menu has no room
    // above the button either.
    let mut doc = page(1200, 150);
    let edit = find(&doc, "button", "Edit");
    let (_, y, _, _) = rect(&doc, edit);
    let to = blitz_dom::Point {
        x: 0.0,
        y: y - 120.0,
    };
    doc.inner.borrow_mut().set_viewport_scroll(to);
    settle(&mut doc);
    let scrolled = doc.inner.borrow().viewport_scroll().y as f32;
    // A click at a place in the window, the page scrolled as it is.
    let click_at = |doc: &mut DioxusDocument, x: f64, y: f64| {
        for (step, buttons) in [
            (0, MouseEventButtons::None),
            (1, MouseEventButtons::Primary),
            (2, MouseEventButtons::None),
        ] {
            let mut at = pointer(BlitzPointerId::MOUSE, x, y, buttons);
            at.coords.page_y += scrolled;
            doc.handle_ui_event(match step {
                0 => UiEvent::PointerMove(at),
                1 => UiEvent::PointerDown(at),
                _ => UiEvent::PointerUp(at),
            });
            settle(doc);
        }
    };
    let press = |doc: &mut DioxusDocument| {
        let (x, y, w, h) = rect(doc, edit);
        click_at(doc, x + w / 2.0, y + h / 2.0);
    };
    // The menu's box and its first row's.
    let boxes = |doc: &DioxusDocument| {
        let inner = doc.inner.borrow();
        let menu = inner.query_selector(".unit-menu").unwrap().unwrap();
        let row = inner.query_selector(".unit-item").unwrap().unwrap();
        drop(inner);
        (rect(doc, menu), rect(doc, row))
    };
    press(&mut doc);
    let ((_, my, _, mh), (_, ry, _, _)) = boxes(&doc);
    assert!(mh < 150.0, "as tall as the page has room for: {mh}");
    assert!(ry >= my, "its first row in it: {ry} in {my}");
    // A finger drags its rows up, as far as it goes and no further, lights
    // none of them as it passes, and scrolls nothing behind the menu.
    let (mx, my, mw, mh) = boxes(&doc).0;
    let before = doc.inner.borrow().viewport_scroll().y;
    let first = ry;
    {
        let id = BlitzPointerId::finger(1);
        let (x, y) = (mx + mw / 2.0, my + mh - 12.0);
        for (i, dy) in [0.0, -20.0, -40.0, -60.0, -80.0].into_iter().enumerate() {
            let mut at = pointer(id, x, y + dy, MouseEventButtons::Primary);
            at.coords.page_y += scrolled;
            doc.handle_ui_event(if i == 0 {
                UiEvent::PointerDown(at)
            } else {
                UiEvent::PointerMove(at)
            });
            settle(&mut doc);
        }
        let ((_, my, _, _), (_, ry, _, _)) = boxes(&doc);
        // Past its end by now, where it gives less than the finger asks.
        let pulled = ry;
        assert!(
            pulled < first - 20.0 && pulled > first - 80.0,
            "its rows follow the finger, and stretch past their end: {first} -> {pulled}"
        );
        assert!(ry < my, "its first row is above it: {ry} over {my}");
        let lit = doc.inner.borrow().query_selector(".unit-item.hot").unwrap();
        assert_eq!(lit, None, "a finger scrolling lights no row");
        let mut at = pointer(id, x, y - 80.0, MouseEventButtons::None);
        at.coords.page_y += scrolled;
        doc.handle_ui_event(UiEvent::PointerUp(at));
        settle(&mut doc);
        assert!(menu_open(&doc), "and its lift chooses nothing");
        // A frame at a time, on the page's timer.
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            settle(&mut doc);
        }
        let ry = boxes(&doc).1.1;
        assert!(
            ry > pulled && ry < first,
            "let go, they spring back to their end: {pulled} -> {ry}"
        );
    }
    assert_eq!(
        doc.inner.borrow().viewport_scroll().y,
        before,
        "the page behind a menu stays where it is"
    );
    // A press outside it closes it, and one on its button opens it again.
    let menu = doc
        .inner
        .borrow()
        .query_selector(".unit-menu")
        .unwrap()
        .unwrap();
    click_at(&mut doc, 20.0, 140.0);
    assert!(!displayed(&doc, menu), "closed");
    press(&mut doc);
    assert!(displayed(&doc, menu), "open again");
    let ((_, my, _, _), (_, ry, _, _)) = boxes(&doc);
    assert!(ry >= my, "opened again at its first row: {ry} in {my}");
}

/// A key at the page, where Blitz sends it: to its focused element, or the
/// document's root with none.
#[test]
fn the_arrows_move_a_list_after_it_is_pressed() {
    let mut doc = page(1200, 800);
    let cherry = find(&doc, "[role=option]", "Cherry");
    click(&mut doc, cherry);
    key(&mut doc, Key::Named(NamedKey::ArrowDown));
    let damson = find(&doc, "[role=option]", "Damson");
    let inner = doc.inner.borrow();
    let selected = inner
        .get_node(damson)
        .unwrap()
        .element_data()
        .and_then(|e| {
            e.attrs()
                .iter()
                .find(|a| &*a.name.local == "aria-selected")
                .map(|a| a.value.clone())
        });
    assert_eq!(selected.as_deref(), Some("true"));
}

/// A toolbar's button that refuses the keys is pressed, and the keys stay
/// with the control that had them, as a host's editor keeps its own.
#[test]
fn a_button_that_refuses_the_keys_leaves_them_where_they_were() {
    let mut doc = page(1200, 800);
    let cherry = find(&doc, "[role=option]", "Cherry");
    click(&mut doc, cherry);
    let italic = find(&doc, "button", "I");
    click(&mut doc, italic);
    assert_eq!(said(&doc), "Italic on.");
    assert!(!class_of(&doc, italic).contains("unit-focused"));
    key(&mut doc, Key::Named(NamedKey::ArrowDown));
    let damson = find(&doc, "[role=option]", "Damson");
    assert_eq!(attr(&doc, damson, "aria-selected").as_deref(), Some("true"));
    assert_eq!(
        said(&doc),
        "Italic on.",
        "the list had the arrow, not the button"
    );
}

/// So does the page's own that refuses them: a Return after it is the
/// editor's, and does not press it again.
#[test]
fn a_pressable_that_refuses_the_keys_leaves_them_where_they_were() {
    let mut doc = page(1200, 800);
    let cherry = find(&doc, "[role=option]", "Cherry");
    click(&mut doc, cherry);
    let tool = find(&doc, "[role=button]", "Tool");
    for by in [click, tap] {
        by(&mut doc, tool);
        assert_eq!(said(&doc), "Tool pressed.");
        assert_ne!(doc.inner.borrow().get_focussed_node_id(), Some(tool));
    }
    let bold = find(&doc, "button", "Default");
    click(&mut doc, bold);
    click(&mut doc, tool);
    key(&mut doc, Key::Named(NamedKey::Enter));
    assert_eq!(said(&doc), "Default pressed.", "the button kept the keys");
    assert!(attr(&doc, tool, "data-unit-focused").is_none());
}

/// An element of the page's own keeps the box model the page gave it:
/// unit sets `border-box` on its own elements, not on the host's.
#[test]
fn the_pages_own_elements_keep_their_box() {
    let doc = page(1200, 800);
    let own = doc
        .inner
        .borrow()
        .query_selector(".gallery-own")
        .unwrap()
        .unwrap();
    let (_, _, w, _) = rect(&doc, own);
    assert_eq!(w, 120.0, "a width of 100 and padding of 10 each side");
}

fn attr(doc: &DioxusDocument, node: NodeId, name: &str) -> Option<String> {
    let inner = doc.inner.borrow();
    inner.get_node(node)?.element_data().and_then(|e| {
        e.attrs()
            .iter()
            .find(|a| &*a.name.local == name)
            .map(|a| a.value.to_string())
    })
}

fn class_of(doc: &DioxusDocument, node: NodeId) -> String {
    attr(doc, node, "class").unwrap_or_default()
}

/// The accessibility tree Blitz builds for the page, by node.
fn tree(doc: &DioxusDocument) -> Vec<(AxId, Node)> {
    doc.inner.borrow().build_accessibility_tree().nodes
}

fn with_role(nodes: &[(AxId, Node)], role: Role) -> Vec<&Node> {
    nodes
        .iter()
        .map(|(_, n)| n)
        .filter(|n| n.role() == role)
        .collect()
}

#[test]
fn assistive_tech_reads_every_control_as_what_it_is() {
    let mut doc = page(1200, 800);
    let nodes = tree(&doc);
    for role in [
        Role::Button,
        Role::CheckBox,
        Role::Switch,
        Role::RadioGroup,
        Role::RadioButton,
        Role::Slider,
        Role::TabList,
        Role::Tab,
        Role::TabPanel,
        Role::ListBox,
        Role::ListBoxOption,
        Role::ProgressIndicator,
        Role::TextInput,
    ] {
        assert!(
            !with_role(&nodes, role).is_empty(),
            "no {role:?} in the tree"
        );
    }
    // A closed dialog is hidden, and out of the tree.
    assert!(with_role(&nodes, Role::Dialog).is_empty());
    let bold = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|n| n.label() == Some("Bold"));
    assert!(bold.is_some(), "the toggle is named by its label");
    // The Navigation card's tabs, read by their text; the tab bar's are
    // named by their labels.
    let bar = ["Shelf", "Search", "Share"];
    let tabs: Vec<_> = with_role(&nodes, Role::Tab)
        .into_iter()
        .filter(|n| n.label().is_none_or(|l| !bar.contains(&l)))
        .collect();
    assert_eq!(
        tabs.iter()
            .filter(|n| n.is_selected() == Some(true))
            .count(),
        1
    );
    // An open modal dialog is read, and the page behind it is not: what it
    // covers cannot be reached until it closes.
    let confirm = find(&doc, "button", "Confirm…");
    click(&mut doc, confirm);
    let nodes = tree(&doc);
    let dialogs = with_role(&nodes, Role::Dialog);
    assert_eq!(dialogs.len(), 1, "only the open dialog is in the tree");
    assert!(dialogs[0].is_modal());
    assert!(
        with_role(&nodes, Role::CheckBox).is_empty(),
        "the page's controls are behind it"
    );
}

/// The states ARIA gives a control — ticked, pressed, its value — read as
/// AccessKit's.
#[test]
fn assistive_tech_reads_each_controls_state() {
    let doc = page(1200, 800);
    let nodes = tree(&doc);
    let checks = with_role(&nodes, Role::CheckBox);
    assert!(
        checks.iter().any(|n| n.toggled() == Some(Toggled::True)),
        "a ticked box"
    );
    let switches = with_role(&nodes, Role::Switch);
    assert!(
        switches.iter().any(|n| n.toggled() == Some(Toggled::False)),
        "a switch off"
    );
    // The tree's nodes come in no order: find the slider by its name.
    let slider = with_role(&nodes, Role::Slider)
        .into_iter()
        .find(|n| n.label() == Some("Volume") && n.value() == Some("40%"))
        .expect("the volume slider, its value as words");
    assert_eq!(slider.numeric_value(), Some(0.4));
    assert_eq!(slider.max_numeric_value(), Some(1.0));
}

/// The first element matching `selector` named `label` by `aria-label`.
fn labelled(doc: &DioxusDocument, selector: &str, label: &str) -> NodeId {
    let all = doc.inner.borrow().query_selector_all(selector).unwrap();
    *all.iter()
        .find(|&&id| attr(doc, id, "aria-label").as_deref() == Some(label))
        .unwrap_or_else(|| panic!("no {selector} labelled {label:?}"))
}

/// The first icon under `node`: its stroke and its class.
fn icon_under(doc: &DioxusDocument, node: NodeId) -> (String, String) {
    let svg = {
        let inner = doc.inner.borrow();
        let all = inner.query_selector_all(".unit-svg").unwrap();
        *all.iter()
            .find(|&&id| {
                let mut n = inner.get_node(id).unwrap().parent;
                while let Some(p) = n {
                    if p == node {
                        return true;
                    }
                    n = inner.get_node(p).unwrap().parent;
                }
                false
            })
            .expect("an icon under the node")
    };
    (attr(doc, svg, "stroke").unwrap(), class_of(doc, svg))
}

#[test]
fn an_icon_is_stroked_in_its_buttons_colour_and_the_button_named_by_its_label() {
    let mut doc = page(1200, 800);
    let share = labelled(&doc, "button", "Share");
    assert_eq!(
        icon_under(&doc, share),
        ("currentColor".into(), "unit-svg".into()),
        "in the button's text colour"
    );
    let (_, _, w, h) = rect(&doc, share);
    assert_eq!(w, h, "an icon alone draws its button square");
    tap(&mut doc, share);
    assert_eq!(said(&doc), "Share pressed.");
    let nodes = tree(&doc);
    assert!(
        with_role(&nodes, Role::Button)
            .iter()
            .any(|n| n.label() == Some("Share")),
        "the icon's button is read by its label"
    );
    let add = find(&doc, "button", "Add");
    assert_eq!(icon_under(&doc, add).0, "currentColor");
}

#[test]
fn a_destructive_menu_item_is_drawn_in_the_danger_colour_with_its_icon() {
    let mut doc = page(1200, 800);
    let edit = find(&doc, "button", "Edit");
    click(&mut doc, edit);
    let delete = labelled(&doc, ".unit-item", "Delete");
    assert!(class_of(&doc, delete).contains("danger"));
    assert_eq!(
        icon_under(&doc, delete),
        ("currentColor".into(), "unit-svg unit-ink-danger".into())
    );
    let (_, _, w, _) = rect(&doc, delete);
    let level = doc
        .inner
        .borrow()
        .query_selector(".unit-menu")
        .unwrap()
        .unwrap();
    let (_, _, lw, _) = rect(&doc, level);
    assert!(w < lw, "the item and its icon fit in the level");
}

#[test]
fn a_row_is_pressed_by_a_finger_and_read_as_a_button_with_its_value() {
    let mut doc = page(1200, 800);
    let row = labelled(&doc, ".unit-row", "Appearance, System");
    tap(&mut doc, row);
    assert_eq!(said(&doc), "Appearance opened.");
    let signout = labelled(&doc, ".unit-row", "Sign Out");
    assert!(class_of(&doc, signout).contains("danger"));
    click(&mut doc, signout);
    assert_eq!(said(&doc), "Signed out.");
    let nodes = tree(&doc);
    assert!(
        with_role(&nodes, Role::Button)
            .iter()
            .any(|n| n.label() == Some("Appearance, System")),
        "a row that opens something is read as a button, with its value"
    );
}

#[test]
fn a_rows_choice_of_one_ticks_the_row_pressed_and_reads_as_radios() {
    let mut doc = page(1200, 800);
    let org = labelled(&doc, ".unit-row", "Org");
    assert_eq!(attr(&doc, org, "aria-checked").as_deref(), Some("false"));
    tap(&mut doc, org);
    let org = labelled(&doc, ".unit-row", "Org");
    assert_eq!(attr(&doc, org, "aria-checked").as_deref(), Some("true"));
    let md = labelled(&doc, ".unit-row", "Markdown");
    assert_eq!(attr(&doc, md, "aria-checked").as_deref(), Some("false"));
    let nodes = tree(&doc);
    let on: Vec<_> = with_role(&nodes, Role::RadioButton)
        .into_iter()
        .filter(|n| n.label() == Some("Org"))
        .collect();
    assert_eq!(on.len(), 1);
    assert_eq!(on[0].toggled(), Some(Toggled::True));
}

#[test]
fn a_row_holds_a_field_at_its_right_and_is_a_fingers_height_at_touch_density() {
    let mut doc = page(390, 844);
    let touch = find(&doc, ".unit-segment", "Touch");
    tap(&mut doc, touch);
    let row = labelled(&doc, ".unit-row", "Name");
    let (rx, _, rw, rh) = rect(&doc, row);
    assert!(rh >= 44.0, "a row {rh} tall");
    // The inline field, in the row, not the Text card's.
    let field = doc
        .inner
        .borrow()
        .query_selector("input.unit-inline")
        .unwrap()
        .unwrap();
    let (fx, _, fw, _) = rect(&doc, field);
    assert!(fw > 40.0, "the field has room: {fw}");
    assert!(fx > rx + 40.0, "the field sits right of the title");
    assert!(fx + fw <= rx + rw, "and inside the row");
}

/// A finger pressed at `(x, y)`, moved by `dy` in steps, and lifted.
fn drag_by(doc: &mut DioxusDocument, x: f64, y: f64, dy: f64) {
    let id = BlitzPointerId::finger(1);
    doc.handle_ui_event(UiEvent::PointerDown(pointer(
        id,
        x,
        y,
        MouseEventButtons::Primary,
    )));
    settle(doc);
    for i in 1..=5 {
        let at = y + dy * i as f64 / 5.0;
        doc.handle_ui_event(UiEvent::PointerMove(pointer(
            id,
            x,
            at,
            MouseEventButtons::Primary,
        )));
        settle(doc);
    }
    doc.handle_ui_event(UiEvent::PointerUp(pointer(
        id,
        x,
        y + dy,
        MouseEventButtons::None,
    )));
    settle(doc);
}

fn sheet_open(doc: &DioxusDocument) -> bool {
    let place = doc
        .inner
        .borrow()
        .query_selector(".unit-sheet-place")
        .unwrap()
        .unwrap();
    displayed(doc, place)
}

fn sheet_panel(doc: &DioxusDocument) -> NodeId {
    doc.inner
        .borrow()
        .query_selector(".unit-sheet")
        .unwrap()
        .unwrap()
}

#[test]
fn a_sheet_dragged_down_far_enough_closes_and_a_short_drag_springs_back() {
    let mut doc = page(390, 844);
    let open = find(&doc, "button", "Sheet…");
    tap(&mut doc, open);
    assert!(sheet_open(&doc));
    let grabber = doc
        .inner
        .borrow()
        .query_selector(".unit-sheet-grabber")
        .unwrap()
        .unwrap();
    let (gx, gy, gw, gh) = rect(&doc, grabber);
    let (_, top, _, _) = rect(&doc, sheet_panel(&doc));
    drag_by(&mut doc, gx + gw / 2.0, gy + gh / 2.0, 30.0);
    assert!(sheet_open(&doc), "a short drag leaves it open");
    let (_, after, _, _) = rect(&doc, sheet_panel(&doc));
    assert_eq!(after, top, "and back where it was");
    drag_by(&mut doc, gx + gw / 2.0, gy + gh / 2.0, 160.0);
    assert!(!sheet_open(&doc), "a long one closes it");
}

#[test]
fn a_sheets_title_bar_has_cancel_and_done() {
    let mut doc = page(390, 844);
    let open = find(&doc, "button", "Sheet…");
    tap(&mut doc, open);
    let done = find(&doc, ".unit-sheet button", "Done");
    tap(&mut doc, done);
    assert!(!sheet_open(&doc));
    assert_eq!(said(&doc), "Sheet done.");
    let open = find(&doc, "button", "Sheet…");
    tap(&mut doc, open);
    let cancel = find(&doc, ".unit-sheet button", "Cancel");
    tap(&mut doc, cancel);
    assert!(!sheet_open(&doc));
    assert_eq!(said(&doc), "Sheet done.", "Cancel is not Done");
}

#[test]
fn a_sheet_keeps_off_the_home_indicator_and_sits_on_the_keyboard() {
    let mut doc = page(390, 844);
    let open = find(&doc, "button", "Sheet…");
    let phone = find(&doc, ".unit-segment", "Phone");
    tap(&mut doc, phone);
    tap(&mut doc, open);
    let panel = sheet_panel(&doc);
    let (_, y, _, h) = rect(&doc, panel);
    assert_eq!(y + h, 844.0, "the sheet runs to the bottom edge");
    let body = doc
        .inner
        .borrow()
        .query_selector(".unit-sheet .unit-modal-body")
        .unwrap()
        .unwrap();
    let (_, by, _, bh) = rect(&doc, body);
    assert!(
        by + bh <= 844.0 - 34.0,
        "its content clears the home indicator"
    );
    // The keyboard, up.
    let cancel = find(&doc, ".unit-sheet button", "Cancel");
    tap(&mut doc, cancel);
    let keyboard = find(&doc, ".unit-segment", "Keyboard");
    tap(&mut doc, keyboard);
    let open = find(&doc, "button", "Sheet…");
    tap(&mut doc, open);
    let (_, y, _, h) = rect(&doc, sheet_panel(&doc));
    assert_eq!(y + h, 844.0 - 336.0, "the sheet sits on the keyboard");
}

/// A sheet taller than the window lets it be scrolls what is under its title
/// bar, to its end, and Done stays where it was.
#[test]
fn a_sheets_title_bar_stays_while_its_content_scrolls() {
    let mut doc = page(390, 110);
    let open = find(&doc, "button", "Sheet…");
    click(&mut doc, open);
    let panel = sheet_panel(&doc);
    let done = find(&doc, ".unit-sheet button", "Done");
    let one = |doc: &DioxusDocument, selector: &str| {
        let inner = doc.inner.borrow();
        inner.query_selector(selector).unwrap().unwrap()
    };
    let scroller = one(&doc, ".unit-sheet .unit-modal-scroll");
    let body = one(&doc, ".unit-sheet .unit-modal-body");
    let (head_was, body_was) = (rect(&doc, done), rect(&doc, body));
    {
        let mut inner = doc.inner.borrow_mut();
        inner.scroll_node_by(scroller, 0.0, -10_000.0);
        inner.scroll_node_by(panel, 0.0, -10_000.0);
    }
    settle(&mut doc);
    let offset = |node| doc.inner.borrow().get_node(node).unwrap().scroll_offset().y;
    assert!(offset(scroller) > 0.0, "the content scrolls");
    assert_eq!(offset(panel), 0.0, "the panel does not");
    assert_eq!(rect(&doc, done), head_was, "Done stays");
    let (_, y, _, h) = rect(&doc, body);
    assert_eq!(h, body_was.3, "the content keeps its height");
    // Its end, scrolled to, is in the panel.
    assert_eq!(y, body_was.1 - offset(scroller), "the content moved");
    let end = y + h;
    let (_, py, _, ph) = rect(&doc, panel);
    assert!(end <= py + ph, "the end at {end}, in {py} + {ph}");
}

#[test]
fn a_toast_sits_above_the_keyboard() {
    let mut doc = page(390, 844);
    let keyboard = find(&doc, ".unit-segment", "Keyboard");
    tap(&mut doc, keyboard);
    let toast = find(&doc, "button", "Toast");
    tap(&mut doc, toast);
    let shown = doc
        .inner
        .borrow()
        .query_selector(".unit-toast")
        .unwrap()
        .unwrap();
    let (_, y, _, h) = rect(&doc, shown);
    assert!(
        y + h <= 844.0 - 336.0,
        "the toast's bottom {} is under the keyboard",
        y + h
    );
}

/// A finger down at the middle of `node`, held `ms` with the page polled
/// meanwhile, then lifted.
fn hold(doc: &mut DioxusDocument, node: NodeId, ms: u64) -> bool {
    let (x, y, w, h) = rect(doc, node);
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    let id = BlitzPointerId::finger(1);
    doc.handle_ui_event(UiEvent::PointerDown(pointer(
        id,
        x,
        y,
        MouseEventButtons::Primary,
    )));
    settle(doc);
    std::thread::sleep(std::time::Duration::from_millis(ms));
    settle(doc);
    let open_before_lift = menu_open(doc);
    doc.handle_ui_event(UiEvent::PointerUp(pointer(
        id,
        x,
        y,
        MouseEventButtons::None,
    )));
    settle(doc);
    open_before_lift
}

fn menu_open(doc: &DioxusDocument) -> bool {
    let menu = doc
        .inner
        .borrow()
        .query_selector(".unit-menu")
        .unwrap()
        .unwrap();
    displayed(doc, menu)
}

#[test]
fn a_finger_held_still_opens_the_context_menu_while_it_is_down_and_lifting_picks_nothing() {
    let mut doc = page(390, 844);
    let area = find(
        &doc,
        ".unit-callout",
        "Right-click or hold here for a context menu.",
    );
    assert!(
        hold(&mut doc, area, 650),
        "the menu opens before the finger lifts"
    );
    assert!(menu_open(&doc), "and stays open when it lifts");
    assert_eq!(said(&doc), "Nothing yet.", "lifting chose nothing");
}

#[test]
fn a_tap_is_not_a_hold_and_a_hold_is_not_a_tap() {
    let mut doc = page(390, 844);
    let area = find(&doc, ".unit-callout", "Tap or hold here.");
    tap(&mut doc, area);
    assert_eq!(said(&doc), "Tapped, not held.");
    hold(&mut doc, area, 650);
    assert_eq!(
        said(&doc),
        "Held.",
        "the click that ends a hold is not a tap"
    );
}

#[test]
fn the_mouse_held_down_is_not_a_long_press() {
    let mut doc = page(1200, 800);
    let area = find(&doc, ".unit-callout", "Tap or hold here.");
    let (x, y, w, h) = rect(&doc, area);
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    doc.handle_ui_event(UiEvent::PointerDown(pointer(
        BlitzPointerId::MOUSE,
        x,
        y,
        MouseEventButtons::Primary,
    )));
    settle(&mut doc);
    std::thread::sleep(std::time::Duration::from_millis(650));
    settle(&mut doc);
    doc.handle_ui_event(UiEvent::PointerUp(pointer(
        BlitzPointerId::MOUSE,
        x,
        y,
        MouseEventButtons::None,
    )));
    settle(&mut doc);
    assert_eq!(said(&doc), "Tapped, not held.");
}

fn actions_open(doc: &DioxusDocument) -> bool {
    let place = doc
        .inner
        .borrow()
        .query_selector(".unit-actions-place")
        .unwrap()
        .unwrap();
    displayed(doc, place)
}

#[test]
fn an_action_sheet_rises_from_the_bottom_and_picks_or_cancels() {
    let mut doc = page(390, 844);
    let open = find(&doc, "button", "Actions…");
    tap(&mut doc, open);
    assert!(actions_open(&doc));
    let cancel = find(&doc, ".unit-actions-cancel", "Cancel");
    let (_, y, _, h) = rect(&doc, cancel);
    assert_eq!(y + h, 844.0 - 8.0, "Cancel sits at the bottom");
    let delete = find(&doc, ".unit-action", "Delete");
    assert!(class_of(&doc, delete).contains("danger"));
    tap(&mut doc, delete);
    assert!(!actions_open(&doc));
    assert_eq!(said(&doc), "Action Some(3) chosen.");

    let open = find(&doc, "button", "Actions…");
    tap(&mut doc, open);
    tap(&mut doc, cancel);
    assert_eq!(said(&doc), "Action None chosen.");

    // A press on the scrim cancels it, and Escape does.
    let open = find(&doc, "button", "Actions…");
    tap(&mut doc, open);
    let backdrop = doc
        .inner
        .borrow()
        .query_selector(".unit-backdrop")
        .unwrap()
        .unwrap();
    doc.handle_ui_event(UiEvent::PointerDown(pointer(
        BlitzPointerId::finger(1),
        195.0,
        40.0,
        MouseEventButtons::Primary,
    )));
    settle(&mut doc);
    let _ = backdrop;
    assert!(!actions_open(&doc), "a press above the sheet cancels it");
    let open = find(&doc, "button", "Actions…");
    tap(&mut doc, open);
    key(&mut doc, Key::Named(NamedKey::Escape));
    assert!(!actions_open(&doc));
}

#[test]
fn assistive_tech_reads_an_action_sheet_as_a_modal_menu() {
    let mut doc = page(390, 844);
    let open = find(&doc, "button", "Actions…");
    tap(&mut doc, open);
    let nodes = tree(&doc);
    let items = with_role(&nodes, Role::MenuItem);
    for label in ["Share", "Duplicate", "Delete"] {
        assert!(
            items.iter().any(|n| n.label() == Some(label)),
            "{label} is a menu item"
        );
    }
    assert!(
        with_role(&nodes, Role::Dialog)
            .iter()
            .any(|n| n.is_modal() && n.label() == Some("The entry")),
        "the sheet is a modal named by its title"
    );
}

#[test]
fn a_callout_is_acted_on_and_put_away() {
    let mut doc = page(1200, 800);
    let show = find(&doc, ".unit-callout button", "Show me");
    tap(&mut doc, show);
    assert_eq!(said(&doc), "Tip shown.");
    let dismiss = labelled(&doc, ".unit-callout button", "Dismiss");
    click(&mut doc, dismiss);
    let titles: Vec<String> = doc
        .inner
        .borrow()
        .query_selector_all(".unit-callout-title")
        .unwrap()
        .iter()
        .map(|&id| doc.inner.borrow().get_node(id).unwrap().text_content())
        .collect();
    assert!(!titles.iter().any(|t| t == "A tip"), "{titles:?}");
}

#[test]
fn a_nav_bar_goes_back_and_keeps_below_the_status_bar() {
    let mut doc = page(390, 844);
    let back = labelled(&doc, "button", "Back to Library");
    tap(&mut doc, back);
    assert_eq!(said(&doc), "Back to Library pressed.");
    let bar = doc
        .inner
        .borrow()
        .query_selector(".unit-navbar")
        .unwrap()
        .unwrap();
    let row = doc
        .inner
        .borrow()
        .query_selector(".unit-navbar-row")
        .unwrap()
        .unwrap();
    let (_, top, _, _) = rect(&doc, bar);
    let (_, row_top, _, _) = rect(&doc, row);
    assert_eq!(row_top, top, "no status bar, no room for one");
    let phone = find(&doc, ".unit-segment", "Phone");
    tap(&mut doc, phone);
    let (_, top, _, _) = rect(&doc, bar);
    let (_, row_top, _, _) = rect(&doc, row);
    assert_eq!(row_top - top, 47.0, "the bar's row clears the status bar");
    let nodes = tree(&doc);
    assert!(
        with_role(&nodes, Role::Toolbar)
            .iter()
            .any(|n| n.label() == Some("Entries"))
    );
}

#[test]
fn a_tab_bar_picks_a_place_by_a_tap_and_the_arrows() {
    let mut doc = page(390, 844);
    let search = labelled(&doc, ".unit-tabbar-item", "Search");
    tap(&mut doc, search);
    let search = labelled(&doc, ".unit-tabbar-item", "Search");
    assert_eq!(attr(&doc, search, "aria-selected").as_deref(), Some("true"));
    key(&mut doc, Key::Named(NamedKey::ArrowRight));
    let share = labelled(&doc, ".unit-tabbar-item", "Share");
    assert_eq!(attr(&doc, share, "aria-selected").as_deref(), Some("true"));
    let nodes = tree(&doc);
    let tabs: Vec<_> = with_role(&nodes, Role::Tab)
        .into_iter()
        .filter(|n| n.label() == Some("Share"))
        .collect();
    assert_eq!(tabs.len(), 1);
    assert_eq!(tabs[0].is_selected(), Some(true));
}

#[test]
fn a_tree_opens_by_its_arrow_and_the_keys_and_reads_its_levels() {
    let mut doc = page(1200, 800);
    let count = |doc: &DioxusDocument| {
        doc.inner
            .borrow()
            .query_selector_all(".unit-tree-row")
            .unwrap()
            .len()
    };
    assert_eq!(count(&doc), 2);
    let arrow = doc
        .inner
        .borrow()
        .query_selector(".unit-tree-row .unit-tree-arrow")
        .unwrap()
        .unwrap();
    click(&mut doc, arrow);
    assert_eq!(count(&doc), 4, "Journal open, its two rows under it");
    let journal = labelled(&doc, ".unit-tree-row", "Journal");
    assert_eq!(
        attr(&doc, journal, "aria-selected").as_deref(),
        Some("false"),
        "opening is not choosing"
    );
    let drafts = labelled(&doc, ".unit-tree-row", "Drafts");
    let (jx, _, _, _) = rect(&doc, journal);
    let (dx, _, _, _) = rect(&doc, drafts);
    assert_eq!(dx, jx, "a row's indent is inside its box");
    click(&mut doc, drafts);
    let drafts = labelled(&doc, ".unit-tree-row", "Drafts");
    assert_eq!(attr(&doc, drafts, "aria-selected").as_deref(), Some("true"));
    let nodes = tree(&doc);
    let items = with_role(&nodes, Role::TreeItem);
    let d = items
        .iter()
        .find(|n| n.label() == Some("Drafts"))
        .expect("Drafts in the tree");
    // AccessKit counts levels from 0: aria-level 2.
    assert_eq!(d.level(), Some(1));
    let j = items
        .iter()
        .find(|n| n.label() == Some("Journal"))
        .expect("Journal in the tree");
    assert_eq!(j.is_expanded(), Some(true));
    // The Left arrow closes Journal once it has the keys.
    let journal = labelled(&doc, ".unit-tree-row", "Journal");
    click(&mut doc, journal);
    key(&mut doc, Key::Named(NamedKey::ArrowLeft));
    assert_eq!(count(&doc), 2);
}

#[test]
fn a_pressed_row_holds_a_control_beside_it_that_is_pressed_on_its_own() {
    let mut doc = page(390, 844);
    let remove = find(&doc, ".unit-row-pair button", "Remove");
    tap(&mut doc, remove);
    assert_eq!(said(&doc), "Archive removed.", "Remove, not the row");
    let row = labelled(&doc, ".unit-row", "Archive");
    tap(&mut doc, row);
    assert_eq!(said(&doc), "Archive opened.");
    let (rx, _, rw, _) = rect(&doc, row);
    let (bx, _, _, _) = rect(&doc, remove);
    assert!(bx >= rx + rw, "Remove sits beside the row, not in it");
    let dot = doc
        .inner
        .borrow()
        .query_selector(".unit-row .gallery-dot")
        .unwrap();
    assert!(dot.is_some(), "the row's own leading element is in it");
    let nodes = tree(&doc);
    let buttons = with_role(&nodes, Role::Button);
    assert!(buttons.iter().any(|n| n.label() == Some("Archive")));
}

#[test]
fn a_sheet_mounted_only_while_open_is_laid_out_and_closes() {
    let mut doc = page(390, 844);
    let open = find(&doc, "button", "Mounted sheet…");
    tap(&mut doc, open);
    let place = doc
        .inner
        .borrow()
        .query_selector(".gallery-mounted")
        .unwrap()
        .expect("the page's class on the modal's layer");
    assert!(class_of(&doc, place).contains("unit-modal-place"));
    let panel = doc
        .inner
        .borrow()
        .query_selector(".gallery-mounted .unit-sheet")
        .unwrap()
        .unwrap();
    let (_, y, w, h) = rect(&doc, panel);
    assert_eq!(w, 390.0, "laid out the frame it was mounted in");
    assert_eq!(y + h, 844.0, "along the bottom");
    key(&mut doc, Key::Named(NamedKey::Escape));
    assert!(
        doc.inner
            .borrow()
            .query_selector(".gallery-mounted")
            .unwrap()
            .is_none(),
        "Escape closed it, and the page took it out"
    );
}

/// Each of `text`'s characters typed, as a keyboard types them into the
/// field that has the keys.
fn type_text(doc: &mut DioxusDocument, text: &str) {
    for c in text.chars() {
        let event = |state| BlitzKeyEvent {
            key: Key::Character(c.to_string()),
            code: Code::Unidentified,
            modifiers: Modifiers::empty(),
            location: Location::Standard,
            is_auto_repeating: false,
            is_composing: false,
            state,
            text: Some(c.to_string().into()),
        };
        doc.handle_ui_event(UiEvent::KeyDown(event(KeyState::Pressed)));
        doc.handle_ui_event(UiEvent::KeyUp(event(KeyState::Released)));
        settle(doc);
    }
}

#[test]
fn a_row_is_set_in_by_its_depth_and_reads_its_note() {
    let doc = page(1200, 800);
    let x = |title| rect(&doc, find(&doc, ".unit-row-title", title)).0;
    let (part, chapter, scene) = (x("Part One"), x("The Harbour"), x("Low tide"));
    assert!((chapter - part - 16.0).abs() < 0.5, "{part} {chapter}");
    assert!((scene - chapter - 16.0).abs() < 0.5, "{chapter} {scene}");
    let note = find(
        &doc,
        ".unit-row-note",
        "\u{201c}The boats lean over on the mud.\u{201d}",
    );
    assert!(displayed(&doc, note));
}

#[test]
fn a_fields_action_waits_for_its_text_and_is_pressed_by_return_too() {
    let mut doc = page(1200, 800);
    let add = find(&doc, ".unit-field-action button", "Add");
    assert!(
        attr(&doc, add, "disabled").is_some(),
        "greyed while the field is empty"
    );
    let field = doc
        .inner
        .borrow()
        .query_selector("input[aria-label='Add a reader']")
        .unwrap()
        .unwrap();
    click(&mut doc, field);
    type_text(&mut doc, "Ana");
    let add = find(&doc, ".unit-field-action button", "Add");
    assert!(attr(&doc, add, "disabled").is_none());
    click(&mut doc, add);
    assert_eq!(said(&doc), "Added Ana.");
    click(&mut doc, field);
    type_text(&mut doc, "Bo");
    key(&mut doc, Key::Named(NamedKey::Enter));
    assert_eq!(said(&doc), "Added Bo.");
}

#[test]
fn a_password_is_shown_by_its_eye_and_hidden_again() {
    let mut doc = page(1200, 800);
    let field = labelled(&doc, "input", "Password");
    assert_eq!(attr(&doc, field, "type").as_deref(), Some("password"));
    click(&mut doc, field);
    type_text(&mut doc, "hunter2");
    let eye = labelled(&doc, ".unit-field-action button", "Show password");
    assert_eq!(attr(&doc, eye, "aria-pressed").as_deref(), Some("false"));
    click(&mut doc, eye);
    let field = labelled(&doc, "input", "Password");
    assert_eq!(
        attr(&doc, field, "type").as_deref(),
        Some("text"),
        "shown as text"
    );
    let eye = labelled(&doc, ".unit-field-action button", "Hide password");
    assert_eq!(attr(&doc, eye, "aria-pressed").as_deref(), Some("true"));
    click(&mut doc, eye);
    let field = labelled(&doc, "input", "Password");
    assert_eq!(
        attr(&doc, field, "type").as_deref(),
        Some("password"),
        "hidden again"
    );
    // The field kept its text throughout.
    click(&mut doc, field);
    key(&mut doc, Key::Named(NamedKey::End));
    type_text(&mut doc, "!");
    let said = {
        let inner = doc.inner.borrow();
        let all = inner.query_selector_all(".unit-card .unit-text").unwrap();
        all.iter()
            .map(|&n| inner.get_node(n).unwrap().text_content())
            .find(|t| t.contains("Your password"))
            .unwrap()
    };
    assert!(said.contains("8 characters"), "{said}");
}

#[test]
fn a_file_button_opens_the_picker_and_hears_the_files_chosen() {
    let mut doc = page(1200, 800);
    let input = labelled(&doc, "input", "Choose Pictures…");
    assert_eq!(attr(&doc, input, "type").as_deref(), Some("file"));
    assert_eq!(attr(&doc, input, "accept").as_deref(), Some("image/*"));
    // The face is drawn as a button's, out of assistive tech's way; the
    // input, over it, is what is pressed and read.
    let face = find(&doc, ".unit-file-button > .unit-button", "Choose Pictures…");
    assert_eq!(attr(&doc, face, "aria-hidden").as_deref(), Some("true"));
    let (fx, fy, fw, fh) = rect(&doc, face);
    let (ix, iy, iw, ih) = rect(&doc, input);
    assert!(
        (ix - fx).abs() < 0.5
            && (iy - fy).abs() < 0.5
            && (iw - fw).abs() < 0.5
            && (ih - fh).abs() < 0.5,
        "the input covers the face: {:?} over {:?}",
        (ix, iy, iw, ih),
        (fx, fy, fw, fh)
    );
    // Pressed here, with no system to show a picker, the press is answered
    // as a picker dismissed.
    click(&mut doc, input);
    assert_eq!(said(&doc), "Chose nothing.");
    // The system's answer, as a window gives it to the page.
    let files = vec![
        blitz_traits::files::ChosenFile::from_bytes("a.png", vec![1, 2, 3].into(), 0),
        blitz_traits::files::ChosenFile::from_bytes("b.jpg", vec![4].into(), 0),
        blitz_traits::files::ChosenFile::from_bytes("notes.txt", vec![5].into(), 0),
    ];
    doc.handle_ui_event(UiEvent::FilesChosen {
        target: input,
        files: Some(files),
    });
    settle(&mut doc);
    assert_eq!(
        said(&doc),
        "Chose a.png, b.jpg.",
        "what accept does not take is left out"
    );
}

#[test]
fn a_brief_toast_goes_by_itself() {
    let mut doc = page(1200, 800);
    let show = find(&doc, "button", "Brief toast");
    click(&mut doc, show);
    let shown = |doc: &DioxusDocument| {
        doc.inner
            .borrow()
            .query_selector(".unit-toast")
            .unwrap()
            .is_some()
    };
    assert!(shown(&doc));
    std::thread::sleep(std::time::Duration::from_millis(2300));
    settle(&mut doc);
    assert!(!shown(&doc), "gone after its two seconds");
}

#[test]
fn a_sheet_is_a_card_in_the_middle_of_a_wide_window() {
    // A desktop's window, with a pointer or a finger: a card, as a modal is,
    // with the sheet's title bar and no grabber.
    for touch in [false, true] {
        let mut doc = page(1200, 800);
        if touch {
            let t = find(&doc, ".unit-segment", "Touch");
            tap(&mut doc, t);
        }
        let open = find(&doc, "button", "Sheet…");
        click(&mut doc, open);
        let panels = doc
            .inner
            .borrow()
            .query_selector_all(".unit-modal")
            .unwrap();
        let panel = *panels
            .iter()
            .find(|&&p| displayed(&doc, p))
            .expect("the sheet, open");
        assert!(!class_of(&doc, panel).contains("unit-sheet"), "a card");
        assert!(
            doc.inner
                .borrow()
                .query_selector(".unit-sheet-grabber")
                .unwrap()
                .is_none(),
            "nothing to drag it down by"
        );
        let (x, y, w, h) = rect(&doc, panel);
        assert!((x + w / 2.0 - 600.0).abs() < 2.0 && (y + h / 2.0 - 400.0).abs() < 2.0);
        let done = find(&doc, ".unit-done", "Done");
        click(&mut doc, done);
        assert_eq!(said(&doc), "Sheet done.");
    }
}

#[test]
fn a_chip_shows_its_colour_and_count_and_is_read_by_its_label() {
    let mut doc = page(1200, 800);
    let family = find(&doc, ".unit-chip", "Family4");
    let dot = doc
        .inner
        .borrow()
        .query_selector(".unit-chip .unit-chip-dot")
        .unwrap()
        .unwrap();
    let ((cx, cy, _, ch), (dx, dy, dw, dh)) = (rect(&doc, family), rect(&doc, dot));
    assert_eq!((dw, dh), (8.0, 8.0));
    assert!(
        dx > cx && (dy + dh / 2.0 - (cy + ch / 2.0)).abs() < 1.0,
        "a dot before the label, centred"
    );
    assert_eq!(
        attr(&doc, family, "aria-label").as_deref(),
        Some("Family, 4")
    );
    click(&mut doc, family);
    // One of a circle at a time: a radio button, checked.
    assert_eq!(attr(&doc, family, "role").as_deref(), Some("radio"));
    assert_eq!(attr(&doc, family, "aria-checked").as_deref(), Some("true"));
    // The group has the keys: the arrows move the choice.
    key(&mut doc, Key::Named(NamedKey::ArrowRight));
    let friends = find(&doc, ".unit-chip", "Friends12");
    assert_eq!(attr(&doc, friends, "aria-checked").as_deref(), Some("true"));
    assert_eq!(attr(&doc, family, "aria-checked").as_deref(), Some("false"));
}

/// Backspace, as the window sends it: on a Mac, AppKit's `deleteBackward:`.
fn backspace(doc: &mut DioxusDocument) {
    #[cfg(target_os = "macos")]
    {
        doc.handle_ui_event(UiEvent::AppleStandardKeybinding("deleteBackward:".into()));
        settle(doc);
    }
    #[cfg(not(target_os = "macos"))]
    key(doc, Key::Named(NamedKey::Backspace));
}

/// The text the field's cells draw, one cell at a time.
fn code_cells(doc: &DioxusDocument) -> String {
    let inner = doc.inner.borrow();
    inner
        .query_selector_all(".unit-code-cell")
        .unwrap()
        .iter()
        .map(|&id| inner.get_node(id).unwrap().text_content())
        .collect()
}

#[test]
fn a_code_is_typed_or_pasted_whole_into_one_field_and_keeps_only_its_digits() {
    use blitz_traits::events::BlitzImeEvent;
    let mut doc = page(1200, 800);
    let field = labelled(&doc, "input", "Code");
    // The field lies over every cell, so a press on any lands in it.
    let cells = doc
        .inner
        .borrow()
        .query_selector(".unit-code-cells")
        .unwrap()
        .unwrap();
    assert_eq!(rect(&doc, field), rect(&doc, cells));
    assert_eq!(code_cells(&doc), "");
    tap(&mut doc, field);
    type_text(&mut doc, "12a3");
    assert_eq!(code_cells(&doc), "123", "a letter is left out");
    assert_eq!(attr(&doc, field, "value").as_deref(), Some("123"));
    type_text(&mut doc, "999");
    assert_eq!(said(&doc), "123999 is not the code.");
    let code = doc
        .inner
        .borrow()
        .query_selector(".unit-code")
        .unwrap()
        .unwrap();
    assert!(class_of(&doc, code).contains("invalid"));
    // A seventh digit is not kept, in the cells or in the field.
    type_text(&mut doc, "7");
    assert_eq!(code_cells(&doc), "123999");
    assert_eq!(attr(&doc, field, "value").as_deref(), Some("123999"));
    // Emptied, and the whole code put in at once, as a paste or the
    // system's AutoFill does, with what came round it in the message.
    for _ in 0..6 {
        backspace(&mut doc);
    }
    assert_eq!(code_cells(&doc), "");
    assert!(
        !class_of(&doc, code).contains("invalid"),
        "typing again clears it"
    );
    doc.handle_ui_event(UiEvent::Ime(BlitzImeEvent::Commit(
        "Your code: 123 456".into(),
    )));
    settle(&mut doc);
    assert_eq!(code_cells(&doc), "123456");
    assert_eq!(said(&doc), "Signed in.");

    // Assistive tech reads one field, named, and no cells.
    let nodes = tree(&doc);
    let inputs: Vec<_> = with_role(&nodes, Role::TextInput)
        .into_iter()
        .filter(|n| n.label() == Some("Code"))
        .collect();
    // Blitz gives an <input>'s node no value yet, a TextField's neither:
    // the field is found by its name.
    assert_eq!(inputs.len(), 1, "one field, not one for each digit");
    // The cells are hidden, which every adapter leaves out with all that
    // is under them: their digits too.
    let (_, cells) = nodes
        .iter()
        .find(|(id, _)| *id == AxId(cells.as_u64()))
        .expect("the cells' node");
    assert!(cells.is_hidden());
    assert_eq!(cells.children().len(), 6);
}

/// A pressable of the page's own is reached by Tab from the button before
/// it, drawn with the ring, and pressed by Return and by Space; pressed by
/// the mouse, it has no ring.
#[test]
fn tab_reaches_a_pressable_and_return_presses_it() {
    let mut doc = page(1200, 800);
    let bold = find(&doc, "button", "B");
    click(&mut doc, bold);
    key(&mut doc, Key::Named(NamedKey::Tab));
    let tile = find(&doc, "[role=button]", "Tile");
    assert_eq!(
        doc.inner.borrow().get_focussed_node_id(),
        Some(tile),
        "Tab passes Italic, which refuses the keys, to the tile"
    );
    assert!(attr(&doc, tile, "data-unit-focused").is_some(), "the ring");
    key(&mut doc, Key::Named(NamedKey::Enter));
    assert_eq!(said(&doc), "Tile pressed.");
    let other = find(&doc, "button", "Default");
    click(&mut doc, other);
    assert_eq!(said(&doc), "Default pressed.");
    // Primary, Ghost, Delete, Add, Choose Pictures… (its file input), Share,
    // Bold: Disabled and Italic passed by.
    for _ in 0..8 {
        key(&mut doc, Key::Named(NamedKey::Tab));
    }
    assert_eq!(doc.inner.borrow().get_focussed_node_id(), Some(tile));
    key(&mut doc, Key::Character(" ".into()));
    assert_eq!(said(&doc), "Tile pressed.");
    // Pressed by the mouse, it has the keys but no ring.
    click(&mut doc, other);
    click(&mut doc, tile);
    assert_eq!(said(&doc), "Tile pressed.");
    assert!(
        attr(&doc, tile, "data-unit-focused").is_none(),
        "no ring after a press"
    );
}

/// The first element matching `selector`.
fn first(doc: &DioxusDocument, selector: &str) -> NodeId {
    doc.inner
        .borrow()
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector}"))
}

/// A press at (`x`, `y`), a drag with the button held to (`x2`, `y2`), and
/// the release there: the mouse's.
fn drag(doc: &mut DioxusDocument, (x, y): (f64, f64), (x2, y2): (f64, f64)) {
    let id = BlitzPointerId::MOUSE;
    doc.handle_ui_event(UiEvent::PointerMove(pointer(
        id,
        x,
        y,
        MouseEventButtons::None,
    )));
    doc.handle_ui_event(UiEvent::PointerDown(pointer(
        id,
        x,
        y,
        MouseEventButtons::Primary,
    )));
    settle(doc);
    for i in 1..=4 {
        let t = i as f64 / 4.0;
        let at = (x + (x2 - x) * t, y + (y2 - y) * t);
        doc.handle_ui_event(UiEvent::PointerMove(pointer(
            id,
            at.0,
            at.1,
            MouseEventButtons::Primary,
        )));
        settle(doc);
    }
    doc.handle_ui_event(UiEvent::PointerUp(pointer(
        id,
        x2,
        y2,
        MouseEventButtons::None,
    )));
    settle(doc);
}

/// The scroll box's bar, laid out and pressed by Blitz: a drag of its thumb
/// scrolls the lines, and goes on when the pointer leaves the thin bar; a
/// press on the track below the thumb scrolls the box a screen on.
#[test]
fn a_scroll_bars_thumb_drags_and_its_track_pages() {
    let mut doc = page(900, 6000);
    let thumb = first(&doc, ".unit-scrollbar-thumb");
    let bar = first(&doc, ".unit-scrollbar");
    let line = find(&doc, ".gallery-line", "Line 1");
    let (tx, ty, tw, th) = rect(&doc, thumb);
    let (_, y0, _, _) = rect(&doc, line);
    assert!(th > 20.0 && tw > 0.0, "a thumb a hand can take: {th}");

    // Down 40 pixels, wandering off the bar to the left on the way.
    let from = (tx + tw / 2.0, ty + th / 2.0);
    drag(&mut doc, from, (from.0 - 200.0, from.1 + 40.0));
    let (_, ty2, _, _) = rect(&doc, thumb);
    let (_, y1, _, _) = rect(&doc, line);
    assert!(
        (ty2 - ty - 40.0).abs() < 1.0,
        "the thumb followed: {ty} -> {ty2}"
    );
    assert!(y1 < y0 - 40.0, "the lines scrolled up: {y0} -> {y1}");

    // A press on the track, below the thumb: a screen on.
    let (bx, by, bw, bh) = rect(&doc, bar);
    drag(
        &mut doc,
        (bx + bw / 2.0, by + bh - 3.0),
        (bx + bw / 2.0, by + bh - 3.0),
    );
    let (_, ty3, _, _) = rect(&doc, thumb);
    let (_, y2, _, _) = rect(&doc, line);
    assert!(ty3 > ty2, "the thumb moved on: {ty2} -> {ty3}");
    assert!(y2 < y1, "the lines scrolled on: {y1} -> {y2}");
}

/// A page with nothing on it but a text area already holding a note.
#[allow(non_snake_case)]
fn AWrittenNote() -> Element {
    use unit::prelude::*;
    let mut note = use_signal(|| "Bought the bread.\nForgot the milk.".to_string());
    rsx! {
        UnitRoot {
            TextArea { label: "Notes", value: note(), rows: 3, oninput: move |v| note.set(v) }
        }
    }
}

/// A text area shows what it already holds from its first frame, not
/// only once it is tapped: Blitz's editor takes a `<textarea>`'s text from
/// its content, as a browser's does, and not from a `value`.
#[test]
fn a_text_area_shows_what_it_already_holds() {
    let mut doc = DioxusDocument::new(VirtualDom::new(AWrittenNote), in_inter());
    doc.inner
        .borrow_mut()
        .set_viewport(Viewport::new(800, 600, 1.0, ColorScheme::Light));
    doc.initial_build();
    settle(&mut doc);
    let area = first(&doc, "textarea");
    let shown = |doc: &DioxusDocument| {
        doc.inner
            .borrow()
            .get_node(area)
            .and_then(|n| n.element_data())
            .and_then(|e| e.text_input_data())
            .map(|t| t.editor.raw_text().to_string())
            .unwrap_or_default()
    };
    assert_eq!(shown(&doc), "Bought the bread.\nForgot the milk.");

    // Typed in twice, what was typed stays: the page's new value, written
    // back into the area, neither empties it nor types it again.
    use blitz_traits::events::BlitzImeEvent;
    tap(&mut doc, area);
    for typed in ["!", "?"] {
        doc.handle_ui_event(UiEvent::Ime(BlitzImeEvent::Commit(typed.into())));
        settle(&mut doc);
    }
    let after = shown(&doc);
    assert_eq!(after.len(), "Bought the bread.\nForgot the milk.".len() + 2);
    assert_eq!(after.matches('!').count(), 1, "{after:?}");
    assert_eq!(after.matches('?').count(), 1, "{after:?}");
}

/// The option of a grid named `name`, its detail after it or not.
fn option_named(doc: &DioxusDocument, name: &str) -> NodeId {
    let all = doc
        .inner
        .borrow()
        .query_selector_all("[role=option]")
        .unwrap();
    *all.iter()
        .find(|&&id| {
            attr(doc, id, "aria-label")
                .is_some_and(|l| l == name || l.starts_with(&format!("{name}, ")))
        })
        .unwrap_or_else(|| panic!("no option named {name:?}"))
}

/// The row of a table whose first cell is `name`.
fn row_named(doc: &DioxusDocument, name: &str) -> NodeId {
    let inner = doc.inner.borrow();
    let all = inner.query_selector_all(".unit-tr").unwrap();
    *all.iter()
        .find(|&&id| {
            let first = inner.get_node(id).unwrap().children[0];
            inner.get_node(first).unwrap().text_content().trim() == name
        })
        .unwrap_or_else(|| panic!("no row {name:?}"))
}

/// The first cell of each of a table's rows, in order.
fn table_names(doc: &DioxusDocument) -> Vec<String> {
    let inner = doc.inner.borrow();
    inner
        .query_selector_all(".unit-tr")
        .unwrap()
        .iter()
        .map(|&id| {
            let first = inner.get_node(id).unwrap().children[0];
            inner
                .get_node(first)
                .unwrap()
                .text_content()
                .trim()
                .to_string()
        })
        .collect()
}

fn selected(doc: &DioxusDocument, node: NodeId) -> bool {
    attr(doc, node, "aria-selected").as_deref() == Some("true")
}

/// What the file browser says it has chosen.
fn chosen(doc: &DioxusDocument) -> String {
    let inner = doc.inner.borrow();
    let all = inner.query_selector_all(".unit-text").unwrap();
    all.iter()
        .map(|&id| inner.get_node(id).unwrap().text_content())
        .find(|t| t.contains(" chosen."))
        .expect("the file browser's count")
        .trim()
        .to_string()
}

/// A click at (`x`, `y`) with `mods` held: the mouse's.
fn click_at(doc: &mut DioxusDocument, x: f64, y: f64, mods: Modifiers) {
    let id = BlitzPointerId::MOUSE;
    let at = |buttons| {
        let mut p = pointer(id, x, y, buttons);
        p.mods = mods;
        p
    };
    doc.handle_ui_event(UiEvent::PointerMove(at(MouseEventButtons::None)));
    doc.handle_ui_event(UiEvent::PointerDown(at(MouseEventButtons::Primary)));
    settle(doc);
    doc.handle_ui_event(UiEvent::PointerUp(at(MouseEventButtons::None)));
    settle(doc);
}

fn click_with(doc: &mut DioxusDocument, node: NodeId, mods: Modifiers) {
    let (x, y, w, h) = rect(doc, node);
    click_at(doc, x + w / 2.0, y + h / 2.0, mods);
}

fn right_click(doc: &mut DioxusDocument, node: NodeId) {
    let (x, y, w, h) = rect(doc, node);
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    let mut right = pointer(BlitzPointerId::MOUSE, x, y, MouseEventButtons::Secondary);
    right.button = MouseEventButton::Secondary;
    doc.handle_ui_event(UiEvent::PointerDown(right.clone()));
    doc.handle_ui_event(UiEvent::PointerUp(right));
    settle(doc);
}

fn key_with(doc: &mut DioxusDocument, key: Key, modifiers: Modifiers) {
    let event = |state| BlitzKeyEvent {
        key: key.clone(),
        code: Code::Unidentified,
        modifiers,
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state,
        text: None,
    };
    doc.handle_ui_event(UiEvent::KeyDown(event(KeyState::Pressed)));
    doc.handle_ui_event(UiEvent::KeyUp(event(KeyState::Released)));
    settle(doc);
}

/// Where the file browser is: the breadcrumb read as the current page.
fn folder_here(doc: &DioxusDocument) -> String {
    let inner = doc.inner.borrow();
    let here = inner
        .query_selector("[aria-current=page]")
        .unwrap()
        .expect("a current folder");
    inner
        .get_node(here)
        .unwrap()
        .text_content()
        .trim()
        .to_string()
}

#[test]
fn a_tile_grid_chooses_as_a_file_browser_does() {
    let mut doc = page(1200, 800);
    let notes = option_named(&doc, "Notes.md");
    assert!(selected(&doc, notes), "chosen from the start");
    let letters = option_named(&doc, "Letters.md");
    click(&mut doc, letters);
    assert!(
        selected(&doc, letters) && !selected(&doc, notes),
        "a press chooses one alone"
    );
    // ⌘ adds, on any system.
    let harbour = option_named(&doc, "Harbour.md");
    click_with(&mut doc, harbour, Modifiers::META);
    assert!(selected(&doc, letters) && selected(&doc, harbour));
    assert_eq!(chosen(&doc), "2 of 7 chosen.");
    // Shift chooses the range from the last pressed, in the order shown:
    // Harbour, Letters, Low tide, Notes, Plans.
    let plans = option_named(&doc, "Plans.md");
    click_with(&mut doc, plans, Modifiers::SHIFT);
    assert_eq!(chosen(&doc), "5 of 7 chosen.");
    assert!(selected(&doc, option_named(&doc, "Low tide.md")));
    assert!(!selected(&doc, option_named(&doc, "Boats.jpg")));
    // A press on the grid's ground, past its last tile, chooses nothing.
    let grid = labelled(&doc, "[role=listbox]", "Files in Journal");
    let (x, y, w, h) = rect(&doc, grid);
    click_at(&mut doc, x + w - 6.0, y + h - 6.0, Modifiers::empty());
    assert_eq!(chosen(&doc), "0 of 7 chosen.");
}

#[test]
fn the_arrows_move_through_a_grid_by_its_rows_and_return_opens_a_folder() {
    let mut doc = page(1200, 800);
    let boats = option_named(&doc, "Boats.jpg");
    click(&mut doc, boats);
    // As many to a row as the grid's width holds at 96px and 8px apart.
    let grid = labelled(&doc, "[role=listbox]", "Files in Journal");
    let (_, _, w, _) = rect(&doc, grid);
    let columns = ((w - 8.0 + 8.0) / 104.0).floor() as usize;
    assert!(columns > 1, "{w}");
    let (bx, by, _, _) = rect(&doc, boats);
    let below = option_named(&doc, "Plans.md");
    let (_, py, _, _) = rect(&doc, below);
    if columns == 6 {
        assert!(py > by, "Plans.md, the seventh, on the second row");
    }
    // The mouse passes over a tile on the next row, as it does on its way
    // anywhere: Blitz reports no element's size, and the grid learns from
    // that how many tiles a row holds.
    let (px, py, pw, ph) = rect(&doc, below);
    doc.handle_ui_event(UiEvent::PointerMove(pointer(
        BlitzPointerId::MOUSE,
        px + pw / 2.0,
        py + ph / 2.0,
        MouseEventButtons::None,
    )));
    settle(&mut doc);
    key(&mut doc, Key::Named(NamedKey::ArrowDown));
    let order = [
        "Boats.jpg",
        "Drafts",
        "Harbour.md",
        "Letters.md",
        "Low tide.md",
        "Notes.md",
        "Plans.md",
    ];
    let down = order[columns.min(6)];
    assert!(
        selected(&doc, option_named(&doc, down)),
        "a row down: {down}"
    );
    let (dx, _, _, _) = rect(&doc, option_named(&doc, down));
    assert!((dx - bx).abs() < 1.0 || columns >= 7, "straight down");
    key(&mut doc, Key::Named(NamedKey::Home));
    key_with(&mut doc, Key::Named(NamedKey::ArrowRight), Modifiers::SHIFT);
    assert_eq!(chosen(&doc), "2 of 7 chosen.", "Shift extends");
    key(&mut doc, Key::Named(NamedKey::ArrowRight));
    assert!(selected(&doc, option_named(&doc, "Harbour.md")));
    key(&mut doc, Key::Named(NamedKey::ArrowLeft));
    // Return opens the folder the cursor is on.
    key(&mut doc, Key::Named(NamedKey::Enter));
    assert_eq!(folder_here(&doc), "Drafts");
    let empty = first(&doc, ".unit-empty");
    assert!(displayed(&doc, empty), "an empty folder says so");
    let back = find(&doc, "button", "Journal");
    click(&mut doc, back);
    assert_eq!(folder_here(&doc), "Journal");
    // A double click opens a file.
    let letters = option_named(&doc, "Letters.md");
    click(&mut doc, letters);
    click(&mut doc, letters);
    assert_eq!(said(&doc), "Opened Letters.md.");
}

#[test]
fn a_collections_menu_is_about_its_selection() {
    let mut doc = page(1200, 800);
    // A right-click on a tile not chosen chooses it alone first.
    let letters = option_named(&doc, "Letters.md");
    right_click(&mut doc, letters);
    assert!(selected(&doc, letters));
    assert!(!selected(&doc, option_named(&doc, "Notes.md")));
    assert!(menu_open(&doc));
    let trash = find(&doc, ".unit-cell", "Trash");
    click(&mut doc, trash);
    assert_eq!(said(&doc), "Move 1 item to the Trash.");
    // On one of several chosen, it keeps them all.
    let plans = option_named(&doc, "Plans.md");
    click_with(&mut doc, plans, Modifiers::META);
    right_click(&mut doc, plans);
    assert_eq!(chosen(&doc), "2 of 7 chosen.");
    let open = find(&doc, ".unit-cell", "Open");
    click(&mut doc, open);
    assert_eq!(said(&doc), "Open 2 items.");
    // The Menu key opens it too, its first item lit as a key's menu is.
    let letters = option_named(&doc, "Letters.md");
    click(&mut doc, letters);
    key(&mut doc, Key::Named(NamedKey::ContextMenu));
    assert!(menu_open(&doc));
    key(&mut doc, Key::Named(NamedKey::Enter));
    assert_eq!(said(&doc), "Open 1 item.");
}

/// A palette's items stand side by side in one row of the menu, inside
/// it, each an icon over its label, read as a group of menu items; the
/// arrows go along it and Return picks.
#[test]
fn a_palette_lays_its_items_side_by_side_in_the_menu() {
    for finger in [false, true] {
        let mut doc = page(1200, 800);
        if finger {
            let touch = find(&doc, ".unit-segment", "Touch");
            tap(&mut doc, touch);
        }
        let letters = option_named(&doc, "Letters.md");
        right_click(&mut doc, letters);
        assert!(menu_open(&doc));
        let cells: Vec<NodeId> = ["Open", "Rename", "Duplicate", "Trash"]
            .iter()
            .map(|l| find(&doc, ".unit-cell", l))
            .collect();
        let level = doc
            .inner
            .borrow()
            .query_selector(".unit-menu")
            .unwrap()
            .unwrap();
        let (lx, ly, lw, lh) = rect(&doc, level);
        let boxes: Vec<_> = cells.iter().map(|&c| rect(&doc, c)).collect();
        for (i, &(x, y, w, h)) in boxes.iter().enumerate() {
            assert!(w > 0.0 && h > 0.0, "cell {i} is drawn");
            assert!(
                x >= lx && x + w <= lx + lw + 0.5,
                "cell {i} inside the menu"
            );
            assert!(
                y >= ly && y + h <= ly + lh + 0.5,
                "cell {i} inside the menu"
            );
            assert_eq!(y, boxes[0].1, "one row");
            if i > 0 {
                assert!(x >= boxes[i - 1].0 + boxes[i - 1].2, "side by side");
            }
            assert!(
                icon_under(&doc, cells[i]).1.starts_with("unit-svg"),
                "an icon in cell {i}"
            );
        }
        assert!(class_of(&doc, cells[3]).contains("danger"));
        let nodes = tree(&doc);
        assert!(
            with_role(&nodes, Role::MenuItem)
                .iter()
                .any(|n| n.label() == Some("Duplicate")),
            "a cell is read as a menu item"
        );
        // The pointer picks a cell.
        click(&mut doc, cells[2]);
        assert_eq!(said(&doc), "Duplicate 1 item.");
        assert!(!menu_open(&doc));
        // From the keys: the Menu key lights the palette's first cell, and
        // the arrows go along it.
        click(&mut doc, letters);
        key(&mut doc, Key::Named(NamedKey::ContextMenu));
        assert!(menu_open(&doc));
        // A new opening draws its rows anew.
        let cells: Vec<NodeId> = ["Open", "Rename", "Duplicate", "Trash"]
            .iter()
            .map(|l| find(&doc, ".unit-cell", l))
            .collect();
        assert!(
            class_of(&doc, cells[0]).contains("hot"),
            "the first cell lit"
        );
        key(&mut doc, Key::Named(NamedKey::ArrowRight));
        key(&mut doc, Key::Named(NamedKey::ArrowRight));
        key(&mut doc, Key::Named(NamedKey::ArrowRight));
        assert!(
            class_of(&doc, cells[3]).contains("hot"),
            "along the palette"
        );
        key(&mut doc, Key::Named(NamedKey::Enter));
        assert_eq!(said(&doc), "Move 1 item to the Trash.");
    }
}

#[test]
fn a_table_sorts_by_its_columns_and_chooses_its_rows() {
    let mut doc = page(1200, 800);
    let list = find(&doc, ".unit-segment", "List");
    click(&mut doc, list);
    assert_eq!(table_names(&doc)[0], "Boats.jpg", "by name");
    let size = find(&doc, "button", "Size");
    let header = parent_of(&doc, size);
    assert_eq!(attr(&doc, header, "aria-sort").as_deref(), Some("none"));
    click(&mut doc, size);
    let header = parent_of(&doc, find(&doc, "button", "Size"));
    assert_eq!(
        attr(&doc, header, "aria-sort").as_deref(),
        Some("ascending")
    );
    assert_eq!(
        &table_names(&doc)[..2],
        ["Drafts", "Plans.md"],
        "smallest first"
    );
    let size = find(&doc, "button", "Size");
    click(&mut doc, size);
    assert_eq!(table_names(&doc)[0], "Boats.jpg", "largest first");
    // Notes.md is still chosen, wherever the sort put it.
    assert!(selected(&doc, row_named(&doc, "Notes.md")));
    let letters = row_named(&doc, "Letters.md");
    click(&mut doc, letters);
    assert!(selected(&doc, letters) && !selected(&doc, row_named(&doc, "Notes.md")));
    key(&mut doc, Key::Named(NamedKey::ArrowDown));
    let names = table_names(&doc);
    let next = &names[names.iter().position(|n| n == "Letters.md").unwrap() + 1];
    assert!(selected(&doc, row_named(&doc, next)), "the row under it");
    let low = row_named(&doc, "Low tide.md");
    click(&mut doc, low);
    click(&mut doc, low);
    assert_eq!(said(&doc), "Opened Low tide.md.");
    // Every column fits its row, the date included, at a desktop's width.
    let modified = find(&doc, "button", "Modified");
    assert!(displayed(&doc, modified));
}

fn parent_of(doc: &DioxusDocument, node: NodeId) -> NodeId {
    doc.inner.borrow().get_node(node).unwrap().parent.unwrap()
}

#[test]
fn a_phone_opens_what_it_taps_and_leaves_a_tables_secondary_columns_out() {
    let mut doc = page(390, 844);
    let touch = find(&doc, ".unit-segment", "Touch");
    tap(&mut doc, touch);
    let drafts = option_named(&doc, "Drafts");
    let (_, _, w, h) = rect(&doc, drafts);
    assert!(w >= 44.0 && h >= 44.0, "a finger's target: {w}×{h}");
    tap(&mut doc, drafts);
    assert_eq!(folder_here(&doc), "Drafts", "a tap opens");
    let home = find(&doc, "button", "Home");
    tap(&mut doc, home);
    assert_eq!(folder_here(&doc), "Home");
    let list = find(&doc, ".unit-segment", "List");
    tap(&mut doc, list);
    let modified = find(&doc, ".unit-th", "Modified");
    assert!(!displayed(&doc, modified), "no room on a phone");
    let photos = row_named(&doc, "Photos");
    let (_, _, _, rh) = rect(&doc, photos);
    assert_eq!(rh, 44.0, "a finger's row");
    tap(&mut doc, photos);
    assert_eq!(folder_here(&doc), "Photos");
    let table = first(&doc, ".unit-table");
    let (tx, _, tw, _) = rect(&doc, table);
    assert!(tx >= 0.0 && tx + tw <= 390.0, "inside the phone");
}

#[test]
fn a_search_narrows_the_files_and_says_when_nothing_matches() {
    let mut doc = page(1200, 800);
    let field = labelled(&doc, "input", "Search files");
    click(&mut doc, field);
    type_text(&mut doc, "tide");
    option_named(&doc, "Low tide.md");
    assert_eq!(
        chosen(&doc),
        "0 of 1 chosen.",
        "Notes.md, hidden, is let go"
    );
    let clear = labelled(&doc, "button", "Clear Search files");
    click(&mut doc, clear);
    assert_eq!(chosen(&doc), "0 of 7 chosen.");
    let field = labelled(&doc, "input", "Search files");
    click(&mut doc, field);
    type_text(&mut doc, "zzz");
    let empty = first(&doc, ".unit-empty");
    assert!(displayed(&doc, empty));
    assert_eq!(attr(&doc, empty, "role").as_deref(), Some("status"));
    let again = find(&doc, "button", "Clear Search");
    click(&mut doc, again);
    assert_eq!(chosen(&doc), "0 of 7 chosen.");
    // Escape in the field empties it.
    let field = labelled(&doc, "input", "Search files");
    click(&mut doc, field);
    type_text(&mut doc, "plan");
    assert_eq!(chosen(&doc), "0 of 1 chosen.");
    key(&mut doc, Key::Named(NamedKey::Escape));
    assert_eq!(chosen(&doc), "0 of 7 chosen.");
}

fn viewer(doc: &DioxusDocument) -> Option<NodeId> {
    doc.inner.borrow().query_selector(".unit-viewer").unwrap()
}

fn viewer_count(doc: &DioxusDocument) -> String {
    let node = first(doc, ".unit-viewer-count");
    doc.inner
        .borrow()
        .get_node(node)
        .unwrap()
        .text_content()
        .trim()
        .to_string()
}

#[test]
fn the_photo_viewer_goes_from_photo_to_photo_and_gives_the_keys_back() {
    let mut doc = page(1200, 800);
    assert!(viewer(&doc).is_none(), "in the page only while open");
    // The keys are with the photos when it opens.
    let photo = option_named(&doc, "Noon on the hill");
    click(&mut doc, photo);
    let v = viewer(&doc).expect("a click opens the viewer, as a photo library's does");
    assert_eq!(rect(&doc, v), (0.0, 0.0, 1200.0, 800.0), "the whole window");
    assert_eq!(viewer_count(&doc), "2 of 6");
    let image = first(&doc, ".unit-viewer-photo.current .unit-viewer-image");
    assert_eq!(
        attr(&doc, image, "alt").as_deref(),
        Some("Noon on the hill")
    );
    // Its neighbours are beside it, ready to slide in, and read as nothing.
    let pages = doc
        .inner
        .borrow()
        .query_selector_all(".unit-viewer-page")
        .unwrap();
    assert_eq!(pages.len(), 3);
    let lefts: Vec<f64> = pages.iter().map(|&p| rect(&doc, p).0).collect();
    assert_eq!(lefts, [-1220.0, 0.0, 1220.0], "a window and a gap apart");
    key(&mut doc, Key::Named(NamedKey::ArrowRight));
    assert_eq!(viewer_count(&doc), "3 of 6");
    let next = labelled(&doc, "button", "Next photo");
    click(&mut doc, next);
    assert_eq!(viewer_count(&doc), "4 of 6");
    // The arrows still go to it after its button is pressed.
    key(&mut doc, Key::Named(NamedKey::ArrowLeft));
    assert_eq!(viewer_count(&doc), "3 of 6");
    rest(&mut doc);
    // A swipe to the right past halfway goes back, one to the left on; the
    // photos slide on from where the finger left them, and rest.
    drag(&mut doc, (300.0, 400.0), (1000.0, 400.0));
    assert_eq!(viewer_count(&doc), "2 of 6");
    let (x, ..) = photo_frame(&doc);
    assert!(x < 66.67 - 10.0, "still sliding in: {x}");
    rest(&mut doc);
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
    drag(&mut doc, (1000.0, 400.0), (300.0, 400.0));
    assert_eq!(viewer_count(&doc), "3 of 6");
    rest(&mut doc);
    // A short slow one, held still before it lets go, springs back to the
    // photo it began on. (A short fast one is a flick, and goes on.)
    let mouse = |x: f64, buttons| pointer(BlitzPointerId::MOUSE, x, 400.0, buttons);
    doc.handle_ui_event(UiEvent::PointerMove(mouse(600.0, MouseEventButtons::None)));
    doc.handle_ui_event(UiEvent::PointerDown(mouse(
        600.0,
        MouseEventButtons::Primary,
    )));
    settle(&mut doc);
    for x in [580.0, 560.0, 540.0, 520.0, 500.0] {
        std::thread::sleep(std::time::Duration::from_millis(30));
        doc.handle_ui_event(UiEvent::PointerMove(mouse(x, MouseEventButtons::Primary)));
        settle(&mut doc);
    }
    std::thread::sleep(std::time::Duration::from_millis(120));
    doc.handle_ui_event(UiEvent::PointerUp(mouse(500.0, MouseEventButtons::None)));
    settle(&mut doc);
    assert_eq!(viewer_count(&doc), "3 of 6");
    rest(&mut doc);
    assert!(near(photo_frame(&doc), FITS));
    key(&mut doc, Key::Named(NamedKey::Home));
    assert_eq!(
        viewer_count(&doc),
        "1 of 6",
        "Home goes to the first, after a swipe too"
    );
    assert!(
        doc.inner
            .borrow()
            .query_selector("[aria-label='Previous photo']")
            .unwrap()
            .is_none(),
        "nothing before the first"
    );
    key(&mut doc, Key::Named(NamedKey::Escape));
    assert!(viewer(&doc).is_none(), "Escape closes it");
    // The keys are back with the photos: the arrows choose among them.
    key(&mut doc, Key::Named(NamedKey::ArrowRight));
    assert!(selected(&doc, option_named(&doc, "A grey afternoon")));
    // And its button opens it at the first, closed by its own button.
    let view = find(&doc, "button", "View Photos…");
    click(&mut doc, view);
    assert_eq!(viewer_count(&doc), "1 of 6");
    key(&mut doc, Key::Named(NamedKey::ArrowRight));
    assert_eq!(
        viewer_count(&doc),
        "2 of 6",
        "the keys are its, opened by a button too"
    );
    let close = labelled(&doc, ".unit-viewer button", "Close");
    click(&mut doc, close);
    assert!(viewer(&doc).is_none());
}

#[test]
fn assistive_tech_reads_the_collections() {
    let mut doc = page(1200, 800);
    let nodes = tree(&doc);
    let lists: Vec<_> = with_role(&nodes, Role::ListBox)
        .into_iter()
        .filter(|n| n.label() == Some("Files in Journal"))
        .collect();
    assert_eq!(lists.len(), 1, "the grid is a list box");
    let notes = nodes
        .iter()
        .map(|(_, n)| n)
        .find(|n| n.role() == Role::ListBoxOption && n.label() == Some("Notes.md, 13 KB"))
        .expect("a tile, named by its label and its size");
    assert_eq!(notes.is_selected(), Some(true));
    assert!(
        with_role(&nodes, Role::Navigation)
            .iter()
            .any(|n| n.label() == Some("Folders")),
        "the path is navigation"
    );
    let list = find(&doc, ".unit-segment", "List");
    click(&mut doc, list);
    let nodes = tree(&doc);
    assert!(
        with_role(&nodes, Role::Grid)
            .iter()
            .any(|n| n.label() == Some("Files in Journal")),
        "the table is a grid"
    );
    assert_eq!(with_role(&nodes, Role::ColumnHeader).len(), 3);
    let rows = with_role(&nodes, Role::Row);
    assert_eq!(rows.len(), 8, "a header and seven files");
    assert!(rows.iter().any(|r| r.is_selected() == Some(true)));
    let view = find(&doc, "button", "View Photos…");
    click(&mut doc, view);
    let nodes = tree(&doc);
    assert!(
        with_role(&nodes, Role::Image)
            .iter()
            .any(|n| n.label() == Some("Dawn over the harbour")),
        "the photo is read by what is in it"
    );
}

/// A press with the mouse or a finger draws no ring; Tab does, as a
/// browser's `:focus-visible` shows it only after a key.
#[test]
fn a_ring_shows_after_a_key_and_not_after_a_press() {
    let mut doc = page(1200, 800);
    let default = find(&doc, "button", "Default");
    click(&mut doc, default);
    assert!(
        !class_of(&doc, default).contains("unit-focused"),
        "no ring from a click"
    );
    let ghost = find(&doc, "button", "Ghost");
    tap(&mut doc, ghost);
    assert!(
        !class_of(&doc, ghost).contains("unit-focused"),
        "nor from a tap"
    );
    key(&mut doc, Key::Named(NamedKey::Tab));
    let delete = find(&doc, "button", "Delete");
    assert!(
        class_of(&doc, delete).contains("unit-focused"),
        "a ring after Tab"
    );
    // A list pressed has none, until the arrows move it.
    let cherry = find(&doc, "[role=option]", "Cherry");
    click(&mut doc, cherry);
    let list = first(&doc, ".unit-listbox");
    assert!(!class_of(&doc, list).contains("unit-focused"));
    key(&mut doc, Key::Named(NamedKey::ArrowDown));
    assert!(class_of(&doc, list).contains("unit-focused"));
    // A text field shows where typing goes from a press.
    let name = labelled(&doc, "input", "Name");
    click(&mut doc, name);
    assert!(class_of(&doc, name).contains("unit-focused"));
}

/// The wheel over a box that scrolls itself scrolls the box, and not the
/// page round it.
#[test]
fn the_wheel_over_a_scroll_box_scrolls_it_and_not_the_page() {
    use blitz_traits::events::{
        BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource,
    };
    let mut doc = page(1200, 800);
    let line = find(&doc, ".gallery-line", "Line 1");
    let (x, y, w, _) = rect(&doc, line);
    // On screen, with the page scrolled as far as it takes to show it.
    let to = blitz_dom::Point {
        x: 0.0,
        y: (y - 200.0).max(0.0),
    };
    doc.inner.borrow_mut().set_viewport_scroll(to);
    settle(&mut doc);
    let before = doc.inner.borrow().viewport_scroll().y;
    let (_, y, _, _) = rect(&doc, line);
    let (px, py) = (x + w / 2.0, y + 30.0);
    let mut over = pointer(BlitzPointerId::MOUSE, px, py, MouseEventButtons::None);
    over.coords.page_y += before as f32;
    doc.handle_ui_event(UiEvent::PointerMove(over));
    settle(&mut doc);
    let (px, py) = (px as f32, py as f32);
    doc.handle_ui_event(UiEvent::Wheel(BlitzWheelEvent {
        delta: BlitzWheelDelta::Pixels(0.0, -60.0),
        phase: BlitzWheelPhase::Moved,
        source: BlitzWheelSource::Unknown,
        coords: PointerCoords {
            page_x: px,
            page_y: py + before as f32,
            screen_x: px,
            screen_y: py,
            client_x: px,
            client_y: py,
        },
        buttons: MouseEventButtons::None,
        mods: Modifiers::empty(),
        element: Default::default(),
    }));
    settle(&mut doc);
    let (_, moved, _, _) = rect(&doc, line);
    assert_eq!(moved, y - 60.0, "the box's lines went up");
    assert_eq!(
        doc.inner.borrow().viewport_scroll().y,
        before,
        "the page stayed"
    );
}

/// A finger `n` going down, moving or lifting at (`x`, `y`).
fn finger(doc: &mut DioxusDocument, n: u64, what: &str, x: f64, y: f64) {
    let id = BlitzPointerId::finger(n);
    let event = match what {
        "down" => UiEvent::PointerDown(pointer(id, x, y, MouseEventButtons::Primary)),
        "move" => UiEvent::PointerMove(pointer(id, x, y, MouseEventButtons::Primary)),
        _ => UiEvent::PointerUp(pointer(id, x, y, MouseEventButtons::None)),
    };
    doc.handle_ui_event(event);
    settle(doc);
}

/// Where the photo is drawn: its left, top, width and height.
fn photo_frame(doc: &DioxusDocument) -> (f64, f64, f64, f64) {
    rect(doc, first(doc, ".unit-viewer-photo.current"))
}

/// Frames until whatever is moving rests, by the gallery's own timer: the
/// photo where it was for 160ms, longer than a frame, and than the wheel's
/// stillness that ends a trackpad's swipe.
fn rest(doc: &mut DioxusDocument) {
    let mut last = None;
    let mut still = 0;
    for _ in 0..200 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        settle(doc);
        let now = photo_frame(doc);
        still = if last == Some(now) { still + 1 } else { 0 };
        if still == 8 {
            return;
        }
        last = Some(now);
    }
    panic!("still moving");
}

fn near(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    [(a.0, b.0), (a.1, b.1), (a.2, b.2), (a.3, b.3)]
        .iter()
        .all(|(x, y)| (x - y).abs() < 1.5)
}

fn open_photos(doc: &mut DioxusDocument) {
    let view = find(doc, "button", "View Photos…");
    click(doc, view);
}

/// The 4:3 photo fits the 1200 × 800 window: 1066.7 wide, 66.7 in.
const FITS: (f64, f64, f64, f64) = (66.67, 0.0, 1066.67, 800.0);

#[test]
fn a_pinch_zooms_the_photo_about_the_fingers_and_springs_back_from_past_its_most() {
    let mut doc = page(1200, 800);
    open_photos(&mut doc);
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
    // Two fingers 200 apart, either side of (600, 400), drawn 400 apart.
    finger(&mut doc, 1, "down", 500.0, 400.0);
    finger(&mut doc, 2, "down", 700.0, 400.0);
    finger(&mut doc, 1, "move", 400.0, 400.0);
    finger(&mut doc, 2, "move", 800.0, 400.0);
    // Twice the size, the photo's point under the fingers (533.3 in) under
    // them still.
    let zoomed = (600.0 - 533.33 * 2.0, 400.0 - 400.0 * 2.0, 2133.33, 1600.0);
    assert!(near(photo_frame(&doc), zoomed), "{:?}", photo_frame(&doc));
    // Both moved 100 to the right: the photo with them.
    finger(&mut doc, 1, "move", 500.0, 400.0);
    finger(&mut doc, 2, "move", 900.0, 400.0);
    let (x, ..) = photo_frame(&doc);
    assert!((x - (zoomed.0 + 100.0)).abs() < 1.5, "{x}");
    // On to sixteen times: it gives less, and springs back to four.
    finger(&mut doc, 1, "move", 50.0, 400.0);
    finger(&mut doc, 2, "move", 1150.0, 400.0);
    let (_, _, w, _) = photo_frame(&doc);
    assert!(w > 1066.67 * 4.0 && w < 1066.67 * 6.0, "{w}");
    finger(&mut doc, 1, "up", 50.0, 400.0);
    finger(&mut doc, 2, "up", 1150.0, 400.0);
    rest(&mut doc);
    let (_, _, w, h) = photo_frame(&doc);
    assert!(
        (w - 1066.67 * 4.0).abs() < 1.5 && (h - 3200.0).abs() < 1.5,
        "{w}"
    );
    // Zoomed, a swipe moves the photo, and does not go to the next.
    let (x0, ..) = photo_frame(&doc);
    finger(&mut doc, 1, "down", 600.0, 400.0);
    finger(&mut doc, 1, "move", 500.0, 400.0);
    finger(&mut doc, 1, "move", 400.0, 400.0);
    let (x1, ..) = photo_frame(&doc);
    assert!((x1 - (x0 - 200.0)).abs() < 1.5, "{x0} {x1}");
    finger(&mut doc, 1, "up", 400.0, 400.0);
    rest(&mut doc);
    assert_eq!(viewer_count(&doc), "1 of 6");
}

#[test]
fn a_pinch_below_fitting_springs_back_to_fit() {
    let mut doc = page(1200, 800);
    open_photos(&mut doc);
    finger(&mut doc, 1, "down", 300.0, 400.0);
    finger(&mut doc, 2, "down", 900.0, 400.0);
    finger(&mut doc, 1, "move", 550.0, 400.0);
    finger(&mut doc, 2, "move", 650.0, 400.0);
    let (_, _, w, _) = photo_frame(&doc);
    assert!(w < 1066.67 && w > 1066.67 / 3.0, "it gives: {w}");
    finger(&mut doc, 1, "up", 550.0, 400.0);
    finger(&mut doc, 2, "up", 650.0, 400.0);
    rest(&mut doc);
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
}

#[test]
fn a_double_tap_zooms_in_to_the_point_and_out_again() {
    let mut doc = page(1200, 800);
    open_photos(&mut doc);
    let stage = first(&doc, ".unit-viewer-stage");
    let (sx, sy, _, _) = rect(&doc, stage);
    // 633.3 into the photo, right of its middle.
    click_at(&mut doc, sx + 700.0, sy + 400.0, Modifiers::empty());
    click_at(&mut doc, sx + 700.0, sy + 400.0, Modifiers::empty());
    rest(&mut doc);
    let (x, y, w, h) = photo_frame(&doc);
    // Filling the window both ways takes 1200 / 1066.7 of it, under the
    // least a double tap zooms, twice.
    assert!((w - 2133.33).abs() < 1.5 && (h - 1600.0).abs() < 1.5, "{w}");
    // The point tapped is in the middle.
    assert!((x + 633.33 * 2.0 - 600.0).abs() < 1.5, "{x}");
    assert!((y + 400.0 * 2.0 - 400.0).abs() < 1.5, "{y}");
    // The arrows to the next photo are gone while it is zoomed.
    assert!(
        doc.inner
            .borrow()
            .query_selector("[aria-label='Next photo']")
            .unwrap()
            .is_none()
    );
    click_at(&mut doc, sx + 600.0, sy + 400.0, Modifiers::empty());
    click_at(&mut doc, sx + 600.0, sy + 400.0, Modifiers::empty());
    rest(&mut doc);
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
}

#[test]
fn the_wheel_and_the_keys_zoom_and_move_the_photo() {
    use blitz_traits::events::{
        BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource,
    };
    let mut doc = page(1200, 800);
    open_photos(&mut doc);
    let wheel = |doc: &mut DioxusDocument, dy: f64, mods: Modifiers| {
        let (x, y) = (600.0f32, 400.0f32);
        doc.handle_ui_event(UiEvent::PointerMove(pointer(
            BlitzPointerId::MOUSE,
            600.0,
            400.0,
            MouseEventButtons::None,
        )));
        doc.handle_ui_event(UiEvent::Wheel(BlitzWheelEvent {
            delta: BlitzWheelDelta::Pixels(0.0, dy),
            phase: BlitzWheelPhase::Moved,
            source: BlitzWheelSource::Unknown,
            coords: PointerCoords {
                page_x: x,
                page_y: y,
                screen_x: x,
                screen_y: y,
                client_x: x,
                client_y: y,
            },
            buttons: MouseEventButtons::None,
            mods,
            element: Default::default(),
        }));
        settle(doc);
    };
    // Without ⌘ or Ctrl, a photo that fits does not move.
    wheel(&mut doc, 140.0, Modifiers::empty());
    assert!(near(photo_frame(&doc), FITS));
    // With Ctrl (a trackpad's pinch, in a browser) it zooms about the
    // pointer, the middle here.
    wheel(&mut doc, 140.0, Modifiers::CONTROL);
    let (x, y, w, h) = photo_frame(&doc);
    assert!((w - 2133.33).abs() < 1.5, "{w}");
    assert!((x + w / 2.0 - 600.0).abs() < 1.5 && (y + h / 2.0 - 400.0).abs() < 1.5);
    // Zoomed, the wheel moves it, no further than its edge.
    wheel(&mut doc, 100.0, Modifiers::empty());
    let (_, y1, _, _) = photo_frame(&doc);
    assert!((y1 - (y + 100.0)).abs() < 1.5, "{y} {y1}");
    wheel(&mut doc, 5000.0, Modifiers::empty());
    assert_eq!(photo_frame(&doc).1, 0.0, "its top at the window's");
    // `0` fits it again; `+` zooms in about the middle, `-` out.
    key(&mut doc, Key::Character("0".into()));
    rest(&mut doc);
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
    key(&mut doc, Key::Character("+".into()));
    assert!((photo_frame(&doc).2 - 2133.33).abs() < 1.5);
    key(&mut doc, Key::Character("-".into()));
    assert!(near(photo_frame(&doc), FITS));
    // The next photo starts from fitting.
    key(&mut doc, Key::Character("+".into()));
    key(&mut doc, Key::Named(NamedKey::ArrowRight));
    assert_eq!(viewer_count(&doc), "2 of 6");
    let (x, ..) = photo_frame(&doc);
    assert!(x > 66.67 + 100.0, "sliding in from the right: {x}");
    rest(&mut doc);
    assert!(near(photo_frame(&doc), FITS));
}

/// A wheel's turn of (`dx`, `dy`) over the middle of the window, as a
/// trackpad's two fingers send it.
fn wheel_at_middle(doc: &mut DioxusDocument, dx: f64, dy: f64) {
    use blitz_traits::events::{
        BlitzWheelDelta, BlitzWheelEvent, BlitzWheelPhase, BlitzWheelSource,
    };
    let (x, y) = (600.0f32, 400.0f32);
    doc.handle_ui_event(UiEvent::PointerMove(pointer(
        BlitzPointerId::MOUSE,
        600.0,
        400.0,
        MouseEventButtons::None,
    )));
    doc.handle_ui_event(UiEvent::Wheel(BlitzWheelEvent {
        delta: BlitzWheelDelta::Pixels(dx, dy),
        phase: BlitzWheelPhase::Moved,
        source: BlitzWheelSource::Unknown,
        coords: PointerCoords {
            page_x: x,
            page_y: y,
            screen_x: x,
            screen_y: y,
            client_x: x,
            client_y: y,
        },
        buttons: MouseEventButtons::None,
        mods: Modifiers::empty(),
        element: Default::default(),
    }));
    settle(doc);
}

#[test]
fn a_trackpads_swipe_slides_the_photos_and_goes_on_or_springs_back() {
    let mut doc = page(1200, 800);
    open_photos(&mut doc);
    // Up and down over a photo that fits: nothing.
    wheel_at_middle(&mut doc, 0.0, -300.0);
    assert!(near(photo_frame(&doc), FITS));
    // A quick swipe to the left: the photo follows it, the next beside it,
    // and once the wheel is still the next slides in.
    for _ in 0..6 {
        std::thread::sleep(std::time::Duration::from_millis(8));
        wheel_at_middle(&mut doc, -40.0, 2.0);
    }
    let (x, ..) = photo_frame(&doc);
    assert!(
        (x - (66.67 - 240.0)).abs() < 2.0,
        "following the fingers: {x}"
    );
    assert_eq!(viewer_count(&doc), "1 of 6", "not yet: the swipe goes on");
    rest(&mut doc);
    assert_eq!(viewer_count(&doc), "2 of 6");
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
    // A slow short one goes back to where it was.
    for _ in 0..6 {
        std::thread::sleep(std::time::Duration::from_millis(40));
        wheel_at_middle(&mut doc, 5.0, 0.0);
    }
    let (x, ..) = photo_frame(&doc);
    assert!(x > 66.67 + 20.0, "{x}");
    rest(&mut doc);
    assert_eq!(viewer_count(&doc), "2 of 6");
    assert!(near(photo_frame(&doc), FITS));
}

/// The mouse pressed at (`x`, `y`), moved by `dy` in `steps` steps `ms`
/// apart, held still `hold` milliseconds, and let go.
fn drag_down(
    doc: &mut DioxusDocument,
    (x, y): (f64, f64),
    dy: f64,
    steps: u32,
    ms: u64,
    hold: u64,
) {
    let mouse = |y: f64, buttons| pointer(BlitzPointerId::MOUSE, x, y, buttons);
    doc.handle_ui_event(UiEvent::PointerMove(mouse(y, MouseEventButtons::None)));
    doc.handle_ui_event(UiEvent::PointerDown(mouse(y, MouseEventButtons::Primary)));
    settle(doc);
    for i in 1..=steps {
        std::thread::sleep(std::time::Duration::from_millis(ms));
        let at = y + dy * i as f64 / steps as f64;
        doc.handle_ui_event(UiEvent::PointerMove(mouse(at, MouseEventButtons::Primary)));
        settle(doc);
    }
    std::thread::sleep(std::time::Duration::from_millis(hold));
    doc.handle_ui_event(UiEvent::PointerUp(mouse(y + dy, MouseEventButtons::None)));
    settle(doc);
}

#[test]
fn dragging_a_photo_down_closes_the_viewer_and_a_short_drag_puts_it_back() {
    let mut doc = page(1200, 800);
    open_photos(&mut doc);
    // A short slow drag down, held still: the photo goes back, and the
    // viewer stays.
    drag_down(&mut doc, (600.0, 300.0), 60.0, 4, 30, 120);
    assert!(viewer(&doc).is_some(), "still open");
    // Back where it rests: no transform left on it.
    for _ in 0..50 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        settle(&mut doc);
        let current = parent_of(&doc, first(&doc, ".unit-viewer-photo.current"));
        if !attr(&doc, current, "style")
            .unwrap()
            .contains("transform: translate")
        {
            break;
        }
    }
    let current = parent_of(&doc, first(&doc, ".unit-viewer-photo.current"));
    assert!(
        !attr(&doc, current, "style")
            .unwrap()
            .contains("transform: translate")
    );
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
    assert_eq!(viewer_count(&doc), "1 of 6", "and no other photo");
    // Held part way down: smaller, the black fading.
    let mouse = |y: f64, buttons| pointer(BlitzPointerId::MOUSE, 600.0, y, buttons);
    doc.handle_ui_event(UiEvent::PointerMove(mouse(300.0, MouseEventButtons::None)));
    doc.handle_ui_event(UiEvent::PointerDown(mouse(
        300.0,
        MouseEventButtons::Primary,
    )));
    settle(&mut doc);
    for y in [320.0, 360.0, 420.0, 460.0] {
        doc.handle_ui_event(UiEvent::PointerMove(mouse(y, MouseEventButtons::Primary)));
        settle(&mut doc);
    }
    // 160 down the 800 stage: drawn at 94%, where the finger took it.
    // (Blitz measures the box a transform starts from, so it is read from
    // the style.)
    let current = parent_of(&doc, first(&doc, ".unit-viewer-photo.current"));
    let style = attr(&doc, current, "style").unwrap();
    assert!(
        style.contains("transform: translate(0px, 160px) scale(0.94)"),
        "{style}"
    );
    let style = attr(&doc, viewer(&doc).unwrap(), "style").unwrap();
    assert!(!style.contains("rgba(0, 0, 0, 1)"), "fading: {style}");
    // Let go 160 down: it goes on down, and the viewer closes.
    doc.handle_ui_event(UiEvent::PointerUp(mouse(460.0, MouseEventButtons::None)));
    settle(&mut doc);
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        settle(&mut doc);
        if viewer(&doc).is_none() {
            break;
        }
    }
    assert!(viewer(&doc).is_none(), "closed");
    // Opened again, it is whole.
    open_photos(&mut doc);
    assert!(near(photo_frame(&doc), FITS));
    let style = attr(&doc, viewer(&doc).unwrap(), "style").unwrap();
    assert!(style.contains("rgba(0, 0, 0, 1)"), "{style}");
}

/// The tiles of the grid labelled `grid`, each its box.
fn tiles_of(doc: &DioxusDocument, grid: &str) -> Vec<(NodeId, (f64, f64, f64, f64))> {
    let g = labelled(doc, "[role=listbox]", grid);
    let inner = doc.inner.borrow();
    let all = inner.query_selector_all("[role=option]").unwrap();
    drop(inner);
    all.into_iter()
        .filter(|&t| parent_of(doc, t) == g)
        .map(|t| (t, rect(doc, t)))
        .collect()
}

#[test]
fn a_photo_grid_fills_its_rows_with_pictures_alone_under_headings() {
    let doc = page(1200, 800);
    let grid = labelled(&doc, "[role=listbox]", "Photos");
    let (gx, _, gw, _) = rect(&doc, grid);
    let tiles = tiles_of(&doc, "Photos");
    assert_eq!(tiles.len(), 6);
    // As many columns as fit at 88 and 8 apart, stretched to fill the row:
    // CSS's auto-fill, with no width computed by the page.
    let inner = gw - 8.0;
    let cols = ((inner + 8.0) / 96.0).floor();
    let wide = (inner - (cols - 1.0) * 8.0) / cols;
    let (_, (x0, y0, w0, h0)) = tiles[0];
    assert!((w0 - wide).abs() < 1.0, "{w0} for {cols} columns of {wide}");
    assert!(w0 > 88.0);
    assert!(
        (h0 - w0).abs() < 1.0,
        "square, with no text under it: {w0}×{h0}"
    );
    assert!((x0 - (gx + 4.0)).abs() < 1.5);
    let (_, (x3, y3, _, _)) = tiles[3];
    assert_eq!(y3, y0, "Daytime's four in one row");
    assert!((x3 - (x0 + 3.0 * (wide + 8.0))).abs() < 1.5, "{x3}");
    // Its sections' headings, the second over the evening's two.
    let headings: Vec<String> = {
        let inner = doc.inner.borrow();
        inner
            .query_selector_all(".unit-tilegrid-heading")
            .unwrap()
            .iter()
            .filter(|&&h| parent_of(&doc, h) == grid)
            .map(|&h| inner.get_node(h).unwrap().text_content())
            .collect()
    };
    assert_eq!(headings, ["Daytime", "Evening"]);
    let (_, (_, y4, _, _)) = tiles[4];
    assert!(y4 > y0 + h0 + 10.0, "under its heading");
    assert!(
        doc.inner
            .borrow()
            .query_selector("[aria-label=Photos] .unit-tile-label")
            .unwrap()
            .is_none(),
        "no labels drawn"
    );
}

#[test]
fn the_arrows_cross_a_photo_grids_sections_in_their_column() {
    let mut doc = page(390, 844);
    let tiles = tiles_of(&doc, "Photos");
    // Three to a row on a phone: Daytime's four take two rows.
    let (_, (_, y0, _, _)) = tiles[0];
    let (_, (_, y3, _, _)) = tiles[3];
    assert!(y3 > y0, "the fourth on the second row");
    // The pointer passes over tiles, as it does on its way: on one row,
    // and on the next, so the grid learns how wide and how many.
    for i in [0, 1, 3] {
        let (_, (x, y, w, h)) = tiles[i];
        doc.handle_ui_event(UiEvent::PointerMove(pointer(
            BlitzPointerId::MOUSE,
            x + w / 2.0,
            y + h / 2.0,
            MouseEventButtons::None,
        )));
        settle(&mut doc);
    }
    // ⌘ chooses without opening.
    let (second, _) = tiles[1];
    click_with(&mut doc, second, Modifiers::META);
    key(&mut doc, Key::Named(NamedKey::ArrowDown));
    assert!(
        selected(&doc, tiles[3].0),
        "down, to the last of the short row"
    );
    key(&mut doc, Key::Named(NamedKey::ArrowDown));
    assert!(
        selected(&doc, tiles[4].0),
        "down into Evening, in the first column"
    );
    key(&mut doc, Key::Named(NamedKey::ArrowUp));
    assert!(selected(&doc, tiles[3].0), "and back up");
    // ⌘A runs across both sections.
    key_with(&mut doc, Key::Character("a".into()), Modifiers::META);
    assert!(tiles.iter().all(|(t, _)| selected(&doc, *t)));
}

#[test]
fn a_tile_not_to_be_chosen_is_left_out_and_a_tiles_own_button_is_its_own() {
    let mut doc = page(1200, 800);
    let tiles = tiles_of(&doc, "Tray");
    let tray_count = |doc: &DioxusDocument| {
        let inner = doc.inner.borrow();
        let all = inner.query_selector_all(".unit-text").unwrap();
        all.iter()
            .map(|&id| inner.get_node(id).unwrap().text_content())
            .find(|t| t.ends_with(" chosen.") && !t.contains(" of "))
            .unwrap()
            .trim()
            .to_string()
    };
    let (uploading, _) = tiles[2];
    click(&mut doc, uploading);
    assert_eq!(
        tray_count(&doc),
        "0 chosen.",
        "the one uploading is not chosen"
    );
    let (first_tile, _) = tiles[0];
    click(&mut doc, first_tile);
    click_with(&mut doc, uploading, Modifiers::SHIFT);
    assert_eq!(tray_count(&doc), "2 chosen.", "a range passes it by");
    // Its corner button does what it says, to that tile alone.
    let place = {
        let inner = doc.inner.borrow();
        let all = inner.query_selector_all(".unit-tile-action").unwrap();
        drop(inner);
        *all.iter()
            .find(|&&b| parent_of(&doc, parent_of(&doc, b)) == tiles[1].0)
            .expect("the second tile's button")
    };
    assert_eq!(attr(&doc, place, "aria-label").as_deref(), Some("Place"));
    click(&mut doc, place);
    assert_eq!(said(&doc), "Placed tray-1.");
    assert_eq!(tray_count(&doc), "2 chosen.", "and chose nothing");
    assert!(
        doc.inner
            .borrow()
            .query_selector_all(".unit-tile-action")
            .unwrap()
            .len()
            == 2,
        "none on the one uploading"
    );
}

#[test]
fn the_viewers_bar_holds_the_pages_own_buttons_for_the_photo_shown() {
    let mut doc = page(1200, 800);
    open_photos(&mut doc);
    key(&mut doc, Key::Named(NamedKey::ArrowRight));
    let share = labelled(&doc, ".unit-viewer-bar button", "Share");
    click(&mut doc, share);
    assert_eq!(said(&doc), "Shared photo 2.");
    assert!(viewer(&doc).is_some(), "and the viewer stays");
    // Before Close, in the bar's corner.
    let close = labelled(&doc, ".unit-viewer-bar button", "Close");
    assert!(rect(&doc, share).0 < rect(&doc, close).0);
    // Tab reaches it, as it does any button: it is not passed by.
    assert_ne!(attr(&doc, share, "tabindex").as_deref(), Some("-1"));
}

#[test]
fn a_nav_bar_goes_forward_and_a_tab_bar_holds_a_button_apart_from_its_places() {
    let mut doc = page(390, 844);
    let forward = labelled(&doc, "button", "Forward to Harbour");
    tap(&mut doc, forward);
    assert_eq!(said(&doc), "Forward pressed.");
    let back = labelled(&doc, "button", "Back to Library");
    assert!(rect(&doc, back).0 < rect(&doc, forward).0, "beside Back");
    // Clear of the title, on a phone too.
    let title = {
        let inner = doc.inner.borrow();
        inner.query_selector(".unit-navbar-title").unwrap().unwrap()
    };
    let (fx, _, fw, _) = rect(&doc, forward);
    let (tx, _, _, _) = rect(&doc, title);
    assert!(
        fx + fw <= tx + 1.0,
        "forward {} past the title's {tx}",
        fx + fw
    );
    let new = labelled(&doc, ".unit-tabbar button", "New entry");
    tap(&mut doc, new);
    assert_eq!(said(&doc), "New entry pressed.");
    // At the bar's end, and not one of its places.
    let share = labelled(&doc, ".unit-tabbar-item", "Share");
    assert!(rect(&doc, new).0 > rect(&doc, share).0);
    let nodes = tree(&doc);
    let tabs: Vec<_> = with_role(&nodes, Role::Tab)
        .into_iter()
        .filter(|n| ["Shelf", "Search", "Share", "New entry"].contains(&n.label().unwrap_or("")))
        .collect();
    assert_eq!(tabs.len(), 3, "three places, the button not a tab");
}

/// One computed property of `node`.
fn css(doc: &DioxusDocument, node: NodeId, property: &str) -> String {
    doc.inner.borrow().resolved_style_value(node, property)
}

/// The mouse moved over the middle of `node`, pressing nothing.
fn hover(doc: &mut DioxusDocument, node: NodeId) {
    let (x, y, w, h) = rect(doc, node);
    doc.handle_ui_event(UiEvent::PointerMove(pointer(
        BlitzPointerId::MOUSE,
        x + w / 2.0,
        y + h / 2.0,
        MouseEventButtons::None,
    )));
    settle(doc);
}

#[test]
fn a_button_or_a_chip_answers_the_pointer_in_its_own_colours() {
    let mut doc = page(1200, 2400);
    let primary = find(&doc, "button", "Primary");
    let face = css(&doc, primary, "background-color");
    assert_eq!(css(&doc, primary, "opacity"), "1");
    hover(&mut doc, primary);
    assert_eq!(
        css(&doc, primary, "background-color"),
        face,
        "still the accent"
    );
    assert_ne!(
        css(&doc, primary, "opacity"),
        "1",
        "and lets the ground through"
    );
    let delete = find(&doc, "button", "Delete");
    hover(&mut doc, delete);
    assert_ne!(css(&doc, delete, "opacity"), "1");

    let default = find(&doc, "button", "Default");
    let rest = css(&doc, default, "background-color");
    hover(&mut doc, default);
    assert_ne!(css(&doc, default, "background-color"), rest);
    // A disabled button keeps its face under the pointer.
    let disabled = find(&doc, "button", "Disabled");
    let rest = css(&doc, disabled, "background-color");
    hover(&mut doc, disabled);
    assert_eq!(css(&doc, disabled, "background-color"), rest);

    let unlit = find(&doc, ".unit-chip", "Serif");
    let rest = css(&doc, unlit, "background-color");
    hover(&mut doc, unlit);
    assert_ne!(css(&doc, unlit, "background-color"), rest);
    let lit = doc
        .inner
        .borrow()
        .query_selector(".unit-chip.on")
        .unwrap()
        .unwrap();
    let face = css(&doc, lit, "background-color");
    hover(&mut doc, lit);
    assert_eq!(css(&doc, lit, "background-color"), face, "still lit");
    assert_ne!(css(&doc, lit, "opacity"), "1");

    let swatch = labelled(&doc, ".unit-swatch", "Rose");
    assert_eq!(css(&doc, swatch, "outline-style"), "none");
    hover(&mut doc, swatch);
    assert_eq!(css(&doc, swatch, "outline-style"), "solid", "ringed");
}

#[test]
fn a_link_ghost_toggle_and_menu_button_take_a_variant_and_a_tooltip() {
    let mut doc = page(1200, 2400);
    let link = find(&doc, "button", "Versions…");
    assert!(class_of(&doc, link).contains("unit-link"));
    assert_eq!(
        attr(&doc, link, "title").as_deref(),
        Some("Every version kept of this entry")
    );
    assert_eq!(
        css(&doc, link, "background-color"),
        "rgba(0, 0, 0, 0)",
        "no face"
    );
    click(&mut doc, link);
    assert_eq!(said(&doc), "Versions pressed.");
    right_click(&mut doc, link);
    assert_eq!(said(&doc), "Versions' menu.");

    let pin = labelled(&doc, "button", "Pin");
    assert!(class_of(&doc, pin).contains("unit-ghost"));
    let more = labelled(&doc, "button", "More");
    assert!(class_of(&doc, more).contains("unit-ghost"));
    assert_eq!(css(&doc, more, "background-color"), "rgba(0, 0, 0, 0)");
}

#[test]
fn a_segmented_control_in_a_section_keeps_its_height_and_spans_it() {
    let doc = page(390, 1600);
    let control = doc
        .inner
        .borrow()
        .query_selector(".unit-section-body > .unit-segmented")
        .unwrap()
        .unwrap();
    let (x, _, w, h) = rect(&doc, control);
    let body = parent_of(&doc, control);
    let (bx, _, bw, _) = rect(&doc, body);
    let face = find(&doc, ".unit-segment-face", "Hourly");
    let (_, _, _, fh) = rect(&doc, face);
    let line = px(&css(&doc, face, "line-height"));
    assert_eq!(h, px(&css(&doc, control, "height")), "a control's height");
    assert!(fh >= line, "a face {fh} high clips its {line} line");
    assert!(
        (x - bx - 14.0).abs() < 1.5 && (bx + bw - x - w - 14.0).abs() < 1.5,
        "set in as a row's content is: {x}..{} in {bx}..{}",
        x + w,
        bx + bw
    );
}

fn px(value: &str) -> f64 {
    value.trim_end_matches("px").parse().unwrap_or(0.0)
}

#[test]
fn a_row_reads_as_a_checkbox_a_disclosure_and_with_its_own_attributes() {
    let mut doc = page(390, 1600);
    let pictures = labelled(&doc, ".unit-row", "Pictures");
    assert_eq!(attr(&doc, pictures, "role").as_deref(), Some("checkbox"));
    assert_eq!(
        attr(&doc, pictures, "aria-checked").as_deref(),
        Some("false")
    );
    tap(&mut doc, pictures);
    let pictures = labelled(&doc, ".unit-row", "Pictures");
    assert_eq!(
        attr(&doc, pictures, "aria-checked").as_deref(),
        Some("true")
    );
    let entries = labelled(&doc, ".unit-row", "Journals");
    assert_eq!(
        attr(&doc, entries, "aria-checked").as_deref(),
        Some("true"),
        "on its own"
    );
    let nodes = tree(&doc);
    assert!(
        with_role(&nodes, Role::CheckBox)
            .iter()
            .any(|n| n.label() == Some("Pictures") && n.toggled() == Some(Toggled::True))
    );

    let advanced = labelled(&doc, ".unit-row", "Advanced");
    assert_eq!(
        attr(&doc, advanced, "aria-expanded").as_deref(),
        Some("false")
    );
    tap(&mut doc, advanced);
    let advanced = labelled(&doc, ".unit-row", "Advanced");
    assert_eq!(
        attr(&doc, advanced, "aria-expanded").as_deref(),
        Some("true")
    );
    labelled(&doc, ".unit-row", "Server, sync.example.com");

    let last = labelled(&doc, ".unit-row", "Last synced");
    assert_eq!(
        attr(&doc, last, "title").as_deref(),
        Some("Sync again to send them"),
        "a tooltip, apart from the row's words"
    );
    let subtitle = find(
        &doc,
        ".unit-row-subtitle",
        "Three days ago: some changes are only here",
    );
    assert!(class_of(&doc, subtitle).contains("unit-warning"));
    right_click(&mut doc, last);
    assert_eq!(said(&doc), "Last synced's menu.");
}

#[test]
fn a_nav_bar_centres_its_title_and_gives_way_to_its_buttons() {
    for width in [320, 390, 1200] {
        let doc = page(width, 1600);
        let bars = doc
            .inner
            .borrow()
            .query_selector_all(".unit-navbar-row")
            .unwrap();
        let sides = |row: NodeId| {
            let inner = doc.inner.borrow();
            let kids = inner.get_node(row).unwrap().children.to_vec();
            drop(inner);
            let kids: Vec<_> = kids
                .into_iter()
                .filter(|&k| doc.inner.borrow().get_node(k).unwrap().is_element())
                .collect();
            (kids[0], kids[1], kids[2])
        };
        for &row in &bars {
            let (lead, title, end) = sides(row);
            let (rx, _, rw, _) = rect(&doc, row);
            let (lx, _, lw, _) = rect(&doc, lead);
            let (tx, _, tw, _) = rect(&doc, title);
            let (ex, _, ew, _) = rect(&doc, end);
            assert!(
                lx + lw <= tx + 0.5 && tx + tw <= ex + 0.5,
                "{width}: overlapping"
            );
            assert!(
                ex + ew <= rx + rw + 0.5,
                "{width}: the end spills out of the bar"
            );
            // Every button at the end is whole.
            let inner = doc.inner.borrow();
            let buttons = inner.get_node(end).unwrap().children.to_vec();
            drop(inner);
            for b in buttons {
                if doc.inner.borrow().get_node(b).unwrap().is_element() {
                    let (_, _, bw, _) = rect(&doc, b);
                    assert!(bw >= 24.0, "{width}: a button squeezed to {bw}");
                }
            }
        }
        // With room, the sides are as wide as each other whatever they
        // hold, and the short title is in the middle.
        if width >= 390 {
            let (lead, title, end) = sides(bars[0]);
            let (rx, _, rw, _) = rect(&doc, bars[0]);
            let (_, _, lw, _) = rect(&doc, lead);
            let (_, _, ew, _) = rect(&doc, end);
            let (tx, _, tw, _) = rect(&doc, title);
            assert!((lw - ew).abs() < 0.5, "{width}: sides {lw} and {ew}");
            assert!(
                ((tx + tw / 2.0) - (rx + rw / 2.0)).abs() < 1.0,
                "{width}: the title off the middle"
            );
        }
        // The long title shortens, and Back is its word whole or its
        // chevron alone.
        let (_, title, _) = sides(bars[1]);
        let text = doc.inner.borrow().get_node(title).unwrap().text_content();
        assert_eq!(css(&doc, title, "text-overflow"), "ellipsis", "{text}");
        let words = doc
            .inner
            .borrow()
            .query_selector_all(".unit-back-label")
            .unwrap();
        let shown: Vec<bool> = words
            .into_iter()
            .map(|w| {
                let (_, _, lw, _) = rect(&doc, w);
                let inner = doc.inner.borrow();
                let node = inner.get_node(w).unwrap();
                let word = *node.children.last().unwrap();
                // One line, the word on it; or a second, under the box,
                // the word gone onto it and cut off.
                let lines = node
                    .element_data()
                    .and_then(|e| e.inline_layout_data.as_ref())
                    .map_or(0, |l| l.layout.len());
                drop(inner);
                let (_, _, ww, _) = rect(&doc, word);
                assert!(
                    lines == 2 || ww <= lw + 0.5,
                    "{width}: Back's word cut short, {ww} in {lw}"
                );
                lines == 1
            })
            .collect();
        // The crowded bar's title has what room there is, and its Back is
        // the chevron; the short title leaves Back its word.
        assert!(!shown[1], "{width}: the crowded bar's Back is its chevron");
        if width >= 390 {
            assert!(shown[0], "{width}: room for Back's word");
        }
    }
}

/// The gallery with motion on, as [`page`] is without it.
#[allow(non_snake_case)]
fn Moving(window: Window) -> Element {
    rsx! {
        unit_gallery::GallerySized { width: window.width, height: window.height, moving: true }
    }
}

fn page_moving(width: u32, height: u32) -> DioxusDocument {
    let vdom = VirtualDom::new_with_props(
        Moving,
        Window {
            width: width as f64,
            height: height as f64,
        },
    );
    let mut doc = DioxusDocument::new(vdom, in_inter());
    doc.inner
        .borrow_mut()
        .set_viewport(Viewport::new(width, height, 1.0, ColorScheme::Light));
    doc.initial_build();
    settle(&mut doc);
    doc
}

/// Poll the page and lay it out with the clock at `seconds`.
fn at_time(doc: &mut DioxusDocument, seconds: f64) {
    for _ in 0..3 {
        Document::poll(doc, Some(Context::from_waker(Waker::noop())));
        doc.inner.borrow_mut().resolve(seconds);
    }
}

fn opacity(doc: &DioxusDocument, node: NodeId) -> f64 {
    doc.inner
        .borrow()
        .resolved_style_value(node, "opacity")
        .parse()
        .unwrap_or(f64::NAN)
}

/// With motion on, a menu grows into place as Blitz's clock runs, and
/// once closed is drawn going, then taken away when its motion is over.
#[test]
fn a_menu_comes_and_goes_in_the_themes_motion() {
    let mut doc = page_moving(1200, 800);
    let edit = find(&doc, "button", "Edit");
    click(&mut doc, edit);
    let menu = doc
        .inner
        .borrow()
        .query_selector(".unit-menu")
        .unwrap()
        .unwrap();
    at_time(&mut doc, 0.0);
    let start = opacity(&doc, menu);
    at_time(&mut doc, 0.06);
    let during = opacity(&doc, menu);
    at_time(&mut doc, 1.0);
    let end = opacity(&doc, menu);
    assert!(
        start < during && during < end && end == 1.0,
        "{start} → {during} → {end}"
    );

    // Closed, the menu is gone at once to whatever reads it, and a drawing
    // of it goes.
    let primary = find(&doc, "button", "Primary");
    click(&mut doc, primary);
    at_time(&mut doc, 1.0);
    assert!(!displayed(&doc, menu), "the menu itself is closed");
    let going = doc
        .inner
        .borrow()
        .query_selector(".unit-menu.unit-leaving")
        .unwrap()
        .unwrap();
    assert!(displayed(&doc, going), "drawn going");
    at_time(&mut doc, 1.06);
    let fading = opacity(&doc, going);
    at_time(&mut doc, 2.0);
    let gone = opacity(&doc, going);
    assert!(fading < 1.0 && gone == 0.0, "{fading} → {gone}");
    // The host's sleep ends its time, and the drawing is taken away.
    std::thread::sleep(std::time::Duration::from_millis(300));
    at_time(&mut doc, 2.0);
    assert!(!displayed(&doc, going), "taken away");
}

/// With motion on, a dismissed toast sinks away and is then taken out; the
/// toasts that read it are told at once that it is gone.
#[test]
fn a_dismissed_toast_sinks_away_then_goes() {
    let mut doc = page_moving(1200, 800);
    let toast = find(&doc, "button", "Toast");
    click(&mut doc, toast);
    at_time(&mut doc, 1.0);
    let dismiss = {
        let inner = doc.inner.borrow();
        let all = inner
            .query_selector_all(".unit-toast [aria-label=\"Dismiss\"]")
            .unwrap();
        *all.first().expect("a toast to dismiss")
    };
    click(&mut doc, dismiss);
    at_time(&mut doc, 1.0);
    let going = doc
        .inner
        .borrow()
        .query_selector(".unit-toast.unit-leaving")
        .unwrap()
        .expect("drawn going");
    assert_eq!(
        doc.inner
            .borrow()
            .resolved_style_value(going, "pointer-events"),
        "none"
    );
    at_time(&mut doc, 2.0);
    assert_eq!(opacity(&doc, going), 0.0, "sunk away");
    std::thread::sleep(std::time::Duration::from_millis(300));
    at_time(&mut doc, 2.0);
    assert!(
        doc.inner
            .borrow()
            .query_selector(".unit-toast")
            .unwrap()
            .is_none(),
        "taken out"
    );
}

/// Frames by the gallery's own timer until the viewer has closed: the last
/// place its photo was drawn, if it was drawn going.
fn until_closed(doc: &mut DioxusDocument) -> Option<(f64, f64, f64, f64)> {
    let mut last = None;
    for _ in 0..100 {
        if viewer(doc).is_none() {
            return last;
        }
        last = Some(photo_frame(doc));
        std::thread::sleep(std::time::Duration::from_millis(20));
        settle(doc);
    }
    panic!("the viewer never closed")
}

/// The picture of the photo tile named `name`: its box in the window.
fn tile_face(doc: &DioxusDocument, name: &str) -> (f64, f64, f64, f64) {
    let tile = option_named(doc, name);
    let inner = doc.inner.borrow();
    let faces = inner.query_selector_all(".unit-tile-face").unwrap();
    let face = faces
        .into_iter()
        .find(|&f| inner.get_node(f).unwrap().parent == Some(tile))
        .expect("a tile's picture");
    drop(inner);
    rect(doc, face)
}

/// With motion on, a photo opened from its tile, by a tap or a key, flies
/// out of the tile's picture to fill the window, and closed, by its button
/// or a drag down, flies back into it before the viewer is gone. Opened by
/// a button, with no spot, it grows a little where it rests as it fades in.
#[test]
fn a_photo_flies_out_of_its_tile_and_back_into_it() {
    let mut doc = page_moving(1200, 800);
    let face = tile_face(&doc, "Noon on the hill");
    let middle = |(x, y, w, h): (f64, f64, f64, f64)| (x + w / 2.0, y + h / 2.0);
    let close_to = |a: (f64, f64), b: (f64, f64), by: f64| (a.0 - b.0).hypot(a.1 - b.1) < by;
    let like_face = |f: (f64, f64, f64, f64)| {
        close_to(middle(f), middle(face), 12.0) && f.2 < face.2 * 1.5 && f.3 < face.3 * 1.5
    };
    let photo = option_named(&doc, "Noon on the hill");
    click(&mut doc, photo);
    settle(&mut doc);
    assert!(viewer(&doc).is_some(), "open");
    let first = photo_frame(&doc);
    assert!(
        like_face(first),
        "the tile's picture, as it begins: {first:?}, {face:?}"
    );
    rest(&mut doc);
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
    let style = attr(&doc, viewer(&doc).unwrap(), "style").unwrap();
    assert!(style.contains("rgba(0, 0, 0, 1)"), "{style}");

    // Closed by its button, it goes back into the tile, then is gone.
    let close = labelled(&doc, ".unit-viewer button", "Close");
    click(&mut doc, close);
    assert!(viewer(&doc).is_some(), "drawn going first");
    let last = until_closed(&mut doc).expect("drawn going");
    assert!(like_face(last), "{last:?}, {face:?}");

    // Opened by Return, on the tile the keys are on, it flies out of that
    // tile as well; dragged down far and let go, it flies back into it
    // rather than on down.
    key(&mut doc, Key::Named(NamedKey::Enter));
    settle(&mut doc);
    assert!(viewer(&doc).is_some(), "Return opens it");
    let first = photo_frame(&doc);
    assert!(like_face(first), "{first:?}, {face:?}");
    rest(&mut doc);
    drag_down(&mut doc, (600.0, 300.0), 200.0, 4, 16, 0);
    let last = until_closed(&mut doc).expect("drawn going");
    assert!(like_face(last), "{last:?}, {face:?}");

    // Opened by a button, it has no spot: it grows where it rests.
    open_photos(&mut doc);
    let first = photo_frame(&doc);
    assert!(
        close_to(middle(first), middle(FITS), 2.0) && first.2 > FITS.2 * 0.9,
        "{first:?}"
    );
    rest(&mut doc);
    assert!(near(photo_frame(&doc), FITS), "{:?}", photo_frame(&doc));
    key(&mut doc, Key::Named(NamedKey::Escape));
    assert!(until_closed(&mut doc).is_some(), "fading where it is");
}

/// A finger down at the first of `path`, moved through the rest, and let go.
fn finger_path(doc: &mut DioxusDocument, path: &[(f64, f64)]) {
    let id = BlitzPointerId::finger(1);
    let at = |(x, y): (f64, f64), buttons| pointer(id, x, y, buttons);
    doc.handle_ui_event(UiEvent::PointerDown(at(
        path[0],
        MouseEventButtons::Primary,
    )));
    settle(doc);
    for point in &path[1..] {
        doc.handle_ui_event(UiEvent::PointerMove(at(*point, MouseEventButtons::Primary)));
        settle(doc);
    }
    doc.handle_ui_event(UiEvent::PointerUp(at(
        *path.last().unwrap(),
        MouseEventButtons::None,
    )));
    settle(doc);
}

/// A finger on a slider. Across it, it drags the thumb, wherever it wanders
/// on the way, over the next slider down and beyond: neither that slider nor
/// the page moves. Down it, it scrolls the page, and the thumb stays.
#[test]
fn a_finger_drags_a_slider_across_and_scrolls_the_page_down_it() {
    let mut doc = page(390, 2000);
    let sliders: Vec<NodeId> = doc
        .inner
        .borrow()
        .query_selector_all(".unit-slider")
        .unwrap()
        .into_iter()
        .collect();
    let (volume, steps) = (sliders[0], sliders[1]);
    let value = |doc: &DioxusDocument, slider| attr(doc, slider, "aria-valuenow").unwrap();
    let scrolled = |doc: &DioxusDocument| doc.inner.borrow().viewport_scroll().y;
    let (x, y, w, h) = rect(&doc, volume);
    let (_, below, _, _) = rect(&doc, steps);
    let thumb = (x + w * 0.4, y + h / 2.0);
    let (was, others) = (value(&doc, volume), value(&doc, steps));

    // Across, drifting down through the slider below.
    let across: Vec<(f64, f64)> = (0..=20)
        .map(|i| {
            let t = f64::from(i) / 20.0;
            (
                thumb.0 + (w * 0.5) * t,
                thumb.1 + (below - y + 40.0) * t * t,
            )
        })
        .collect();
    finger_path(&mut doc, &across);
    assert_ne!(value(&doc, volume), was, "the thumb followed the finger");
    assert_eq!(value(&doc, steps), others, "the slider below stayed");
    assert_eq!(scrolled(&doc), 0.0, "the page stayed");

    // Down: the page scrolls, and the thumb stays where the drag left it.
    let now = value(&doc, volume);
    let at = rect(&doc, volume);
    let start = (at.0 + at.2 * 0.9, at.1 + at.3 / 2.0);
    let down: Vec<(f64, f64)> = (0..=20)
        .map(|i| (start.0 + f64::from(i) * 0.2, start.1 - f64::from(i) * 8.0))
        .collect();
    finger_path(&mut doc, &down);
    assert!(scrolled(&doc) > 0.0, "the page scrolled");
    assert_eq!(value(&doc, volume), now, "the thumb stayed");
}

/// The scrolling box's lines, thrown: a finger that drags them and lets go
/// while moving leaves them going on, further than it dragged them; one that
/// comes to rest first leaves them where they are.
#[test]
fn lines_thrown_go_on_and_lines_set_down_stay() {
    let top = |doc: &DioxusDocument| -> f64 {
        let lines = first(doc, ".gallery-scrolled > div");
        let style = attr(doc, lines, "style").unwrap();
        let at = style.split("top:").nth(1).unwrap();
        at.trim()
            .trim_end_matches(';')
            .trim_end_matches("px")
            .parse()
            .unwrap()
    };
    let flick = |doc: &mut DioxusDocument, rest: u64| {
        let (x, y, w, h) = rect(doc, first(doc, ".gallery-scrolled"));
        let (x, y) = (x + w / 2.0, y + h - 20.0);
        let id = BlitzPointerId::finger(1);
        doc.handle_ui_event(UiEvent::PointerDown(pointer(
            id,
            x,
            y,
            MouseEventButtons::Primary,
        )));
        settle(doc);
        for i in 1..=5 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            let at = y - 12.0 * f64::from(i);
            doc.handle_ui_event(UiEvent::PointerMove(pointer(
                id,
                x,
                at,
                MouseEventButtons::Primary,
            )));
            // Thrown, the moves and the letting go are heard as they come:
            // laying the page out between them takes longer than the
            // stretch a finger's speed is read over.
            if rest > 0 {
                settle(doc);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(rest));
        doc.handle_ui_event(UiEvent::PointerUp(pointer(
            id,
            x,
            y - 60.0,
            MouseEventButtons::None,
        )));
        settle(doc);
    };

    // Set down: sixty pixels dragged, sixty moved.
    let mut doc = page(1200, 3000);
    flick(&mut doc, 120);
    assert_eq!(top(&doc), -60.0);

    // Thrown: further.
    let mut doc = page(1200, 3000);
    flick(&mut doc, 0);
    // They go on a frame at a time, on the page's timer.
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(16));
        settle(&mut doc);
    }
    assert!(top(&doc) < -100.0, "{}", top(&doc));
}

/// Where a menu is drawn by its `transform`: its own box, scaled and moved
/// from its top left corner, as left, top, width and height.
fn drawn(doc: &DioxusDocument, node: NodeId) -> (f64, f64, f64, f64) {
    let (x, y, w, h) = rect(doc, node);
    let transform = doc.inner.borrow().resolved_style_value(node, "transform");
    if transform == "none" {
        return (x, y, w, h);
    }
    let m: Vec<f64> = transform
        .trim_start_matches("matrix(")
        .trim_end_matches(')')
        .split(',')
        .map(|v| v.trim().parse().unwrap_or(f64::NAN))
        .collect();
    assert_eq!(m.len(), 6, "{transform}");
    (x + m[4], y + m[5], w * m[0], h * m[3])
}

/// Where the theme's floats are glass, a menu pours: it starts as the button
/// that opened it, the button's own box and round, grows from there into its
/// place, and shut goes back into the button; the menu's own box, which is
/// what is read and pressed, is its resting one throughout. Any other theme's
/// menu grows from its corner, as it did.
#[test]
fn a_glass_menu_pours_out_of_its_button_and_back_into_it() {
    let mut doc = page_moving(1200, 800);
    let edit = find(&doc, "button", "Edit");
    // The pointer comes to the button before it presses it.
    let hover = |doc: &mut DioxusDocument| {
        let (x, y, w, h) = rect(doc, edit);
        doc.handle_ui_event(UiEvent::PointerMove(pointer(
            BlitzPointerId::MOUSE,
            x + w / 2.0,
            y + h / 2.0,
            MouseEventButtons::None,
        )));
        at_time(doc, 0.0);
    };
    // Unit's own theme: no pour.
    hover(&mut doc);
    click(&mut doc, edit);
    let menu = first(&doc, ".unit-menu");
    let class = |doc: &DioxusDocument, node: NodeId| {
        let inner = doc.inner.borrow();
        inner
            .get_node(node)
            .unwrap()
            .attr(blitz_dom::local_name!("class"))
            .unwrap_or("")
            .to_string()
    };
    assert_eq!(class(&doc, menu), "unit-menu");
    let primary = find(&doc, "button", "Primary");
    click(&mut doc, primary);
    std::thread::sleep(std::time::Duration::from_millis(300));
    at_time(&mut doc, 0.0);

    let glass = find(&doc, ".unit-segment", "Glass");
    click(&mut doc, glass);
    at_time(&mut doc, 0.0);
    hover(&mut doc);
    let button = rect(&doc, edit);
    click(&mut doc, edit);
    assert_eq!(class(&doc, menu), "unit-menu unit-pours");
    at_time(&mut doc, 0.0);
    let rest = rect(&doc, menu);
    assert_eq!(rest.0, button.0, "under the button's left edge");
    assert!(
        (rest.1 - (button.1 + button.3 + unit::MENU_GAP)).abs() < 1.0,
        "a gap under its bottom: two panes of glass do not touch"
    );
    // It starts as the button: its box, to a pixel, and as round as a drop.
    let start = drawn(&doc, menu);
    for (a, b) in [
        (start.0, button.0),
        (start.1, button.1),
        (start.2, button.2),
        (start.3, button.3),
    ] {
        assert!(
            (a - b).abs() < 1.0,
            "{start:?} is not the button, {button:?}"
        );
    }
    let radius = |doc: &DioxusDocument| {
        let value = doc
            .inner
            .borrow()
            .resolved_style_value(menu, "border-top-left-radius");
        let mut parts = value
            .split(' ')
            .map(|v| v.trim_end_matches("px").parse::<f64>().unwrap());
        let x = parts.next().unwrap();
        (x, parts.next().unwrap_or(x))
    };
    let (rx, ry) = radius(&doc);
    let scale = (start.2 / rest.2, start.3 / rest.3);
    // Its corners are a button's, as the body of glass it is part of
    // draws them: the smaller of each corner's two, scaled as its area is.
    let corner = rx.min(ry) * (scale.0 * scale.1).sqrt();
    assert!(
        corner > 5.0 && corner <= 8.5,
        "a button's corners: {corner}"
    );
    // The button's own shape is drawn in glass where the button is, with
    // nothing in it, one body with the menu: a group of glass holds both.
    let control = first(&doc, ".unit-menu-control");
    let group = first(&doc, ".unit-menu-body");
    assert_eq!(class(&doc, group), "unit-menu-body unit-pours");
    let css = |doc: &DioxusDocument, node: NodeId, property: &str| {
        doc.inner.borrow().resolved_style_value(node, property)
    };
    assert_eq!(rect(&doc, control), button);
    assert_eq!(css(&doc, control, "visibility"), "visible");
    assert_eq!(css(&doc, control, "border-top-left-radius"), "8px");
    assert_eq!(css(&doc, control, "background-color"), "rgba(0, 0, 0, 0)");
    assert_eq!(opacity(&doc, menu), 1.0, "glass does not fade");
    let rows = first(&doc, ".unit-menu-rows");
    assert_eq!(opacity(&doc, rows), 0.0, "its rows are not yet seen");
    // Part-way it is between the two, and never anywhere but its place to
    // what reads it.
    at_time(&mut doc, 0.08);
    let during = drawn(&doc, menu);
    assert!(
        during.2 > start.2 && during.2 < rest.2 && during.3 > start.3 && during.3 < rest.3,
        "{start:?} → {during:?} → {rest:?}"
    );
    assert!(
        during.1 > start.1 && during.1 < rest.1,
        "it falls from the button"
    );
    assert_eq!(rect(&doc, menu), rest);
    // And it ends in its place, with the menu's own corners, its rows clear.
    at_time(&mut doc, 2.0);
    assert_eq!(drawn(&doc, menu), rest);
    let corner = radius(&doc);
    assert_eq!(corner.0, corner.1);
    assert!(corner.0 < rx, "{corner:?}");
    assert_eq!(opacity(&doc, rows), 1.0);
    assert_eq!(
        css(&doc, control, "visibility"),
        "hidden",
        "the menu at rest stands alone"
    );

    // Shut, a drawing of it goes back into the button, and is gone. (The
    // press is made at the clock's own time: its motion starts from then.)
    let (x, y, w, h) = rect(&doc, primary);
    for buttons in [MouseEventButtons::Primary, MouseEventButtons::None] {
        let at = pointer(BlitzPointerId::MOUSE, x + w / 2.0, y + h / 2.0, buttons);
        doc.handle_ui_event(if buttons == MouseEventButtons::None {
            UiEvent::PointerUp(at)
        } else {
            UiEvent::PointerDown(at)
        });
        at_time(&mut doc, 2.0);
    }
    assert!(!displayed(&doc, menu), "the menu itself is closed");
    let going = first(&doc, ".unit-menu.unit-leaving");
    assert_eq!(class(&doc, going), "unit-menu unit-pours unit-leaving");
    assert!(displayed(&doc, going), "drawn going");
    at_time(&mut doc, 2.09);
    let back = drawn(&doc, going);
    assert!(
        back.2 < rest.2 && back.3 < rest.3 && back.1 < rest.1,
        "{back:?}"
    );
    let visibility =
        |doc: &DioxusDocument| doc.inner.borrow().resolved_style_value(going, "visibility");
    assert_eq!(visibility(&doc), "visible");
    // The button's shape is back, for it to return to.
    let control = first(&doc, ".unit-leaving > .unit-menu-control");
    at_time(&mut doc, 2.17);
    assert_eq!(css(&doc, control, "visibility"), "visible");
    assert_eq!(rect(&doc, control), button);
    at_time(&mut doc, 3.0);
    assert_eq!(visibility(&doc), "hidden", "gone when its motion ends");
    std::thread::sleep(std::time::Duration::from_millis(300));
    at_time(&mut doc, 3.0);
    assert!(!displayed(&doc, going), "taken away");
}

/// Where floats are glass, a menu opened by a button that sits in a pane of
/// glass stands a gap under the pane, not the button, and pours out of the
/// pane, which is the button's face; in any other theme it opens under the
/// button's own bottom edge, as it did.
#[test]
fn a_glass_menu_stands_clear_of_the_pane_its_button_sits_in() {
    // A window tall enough to hold the gallery's glass, well down the page.
    let mut doc = page_moving(1200, 3600);
    let more = first(&doc, "[aria-label=\"More, on glass\"]");
    let pane = first(&doc, ".gallery-glass-corner > .unit-glass");
    let open = |doc: &mut DioxusDocument| {
        let (x, y, w, h) = rect(doc, more);
        doc.handle_ui_event(UiEvent::PointerMove(pointer(
            BlitzPointerId::MOUSE,
            x + w / 2.0,
            y + h / 2.0,
            MouseEventButtons::None,
        )));
        at_time(doc, 0.0);
        click(doc, more);
        at_time(doc, 0.0);
    };
    let menu = first(&doc, ".unit-menu");
    open(&mut doc);
    let (button, glass) = (rect(&doc, more), rect(&doc, pane));
    assert!(
        glass.3 > button.3 && glass.1 < button.1,
        "the pane is larger than its button"
    );
    assert_eq!(rect(&doc, menu).1, button.1 + button.3, "unit's own theme");
    let primary = find(&doc, "button", "Primary");
    click(&mut doc, primary);
    std::thread::sleep(std::time::Duration::from_millis(300));
    at_time(&mut doc, 0.0);

    let theme = find(&doc, ".unit-segment", "Glass");
    click(&mut doc, theme);
    at_time(&mut doc, 0.0);
    open(&mut doc);
    let (button, glass) = (rect(&doc, more), rect(&doc, pane));
    let rest = rect(&doc, menu);
    assert_eq!(
        rest.1,
        glass.1 + glass.3 + unit::MENU_GAP,
        "{rest:?} under {glass:?}"
    );
    assert!(rest.1 > button.1 + button.3 + unit::MENU_GAP);
    // It pours out of the pane, a pill, whose shape is drawn with it.
    let control = first(&doc, ".unit-menu-control");
    assert_eq!(rect(&doc, control), glass);
    let radius = doc
        .inner
        .borrow()
        .resolved_style_value(control, "border-top-left-radius");
    assert_eq!(radius, format!("{}px", glass.3 / 2.0));
    let start = drawn(&doc, menu);
    assert!(
        start.0 >= glass.0 && start.1 >= glass.1 && start.0 + start.2 <= glass.0 + glass.2 + 0.5,
        "{start:?} starts inside the pane, {glass:?}"
    );
}

/// A menu item's dot of colour is drawn where an icon would be, a small
/// circle of that colour, in a row and in a palette's cell; assistive tech
/// reads the item's name and nothing of the dot.
#[test]
fn a_menu_item_wears_a_dot_of_colour() {
    let mut doc = page(1200, 800);
    let more = first(&doc, "[aria-label=\"More, on glass\"]");
    click(&mut doc, more);
    let shown = find(&doc, ".unit-item", "Show to");
    click(&mut doc, shown);
    let css =
        |node: NodeId, property: &str| doc.inner.borrow().resolved_style_value(node, property);
    let attr = |node: NodeId, name: &str| {
        let inner = doc.inner.borrow();
        let node = inner.get_node(node).unwrap();
        node.attrs()
            .and_then(|attrs| attrs.iter().find(|a| &*a.name.local == name))
            .map(|a| a.value.to_string())
    };
    let child = |parent: NodeId, selector: &str| {
        let inner = doc.inner.borrow();
        let all = inner.query_selector_all(selector).unwrap();
        *all.iter()
            .find(|&&id| {
                let mut at = inner.get_node(id).unwrap().parent;
                while let Some(up) = at {
                    if up == parent {
                        return true;
                    }
                    at = inner.get_node(up).unwrap().parent;
                }
                false
            })
            .unwrap_or_else(|| panic!("no {selector} in it"))
    };
    let family = find(&doc, ".unit-item", "Family");
    let mark = child(family, ".unit-item-dot");
    let dot = child(mark, "span");
    assert_eq!(attr(mark, "aria-hidden").as_deref(), Some("true"));
    assert_eq!(attr(family, "aria-label").as_deref(), Some("Family"));
    assert_eq!(attr(family, "role").as_deref(), Some("menuitemcheckbox"));
    let (dx, dy, dw, dh) = rect(&doc, dot);
    assert_eq!((dw, dh), (10.0, 10.0));
    assert_eq!(css(dot, "background-color"), "rgb(210, 105, 30)");
    assert_eq!(css(dot, "border-top-left-radius"), "5px");
    // Where an icon is in the rows about it: the same column, before the label.
    let everyone = find(&doc, ".unit-item", "Everyone");
    let icon = rect(&doc, child(everyone, ".unit-svg"));
    let (fx, fy, _, fh) = rect(&doc, family);
    let (bx, ..) = rect(&doc, everyone);
    assert_eq!((dx + dw / 2.0) - fx, (icon.0 + icon.2 / 2.0) - bx);
    assert_eq!(dy + dh / 2.0, fy + fh / 2.0, "in the middle of its row");
    // In a palette's cell, over its label.
    let red = find(&doc, ".unit-cell", "Red");
    let cell_dot = child(child(red, ".unit-item-dot"), "span");
    let label = child(red, ".unit-cell-label");
    assert_eq!(css(cell_dot, "background-color"), "rgb(194, 48, 28)");
    assert!(rect(&doc, cell_dot).1 + 10.0 <= rect(&doc, label).1);
    assert_eq!(attr(red, "aria-label").as_deref(), Some("Red"));
}

/// A phone's page at a finger's sizes, in a window tall enough to hold all
/// of the gallery: what is well down the page is in view, and a menu opens
/// from it as it would near the top of a phone.
fn phone(width: u32) -> DioxusDocument {
    let mut doc = page(width, 16000);
    let touch = find(&doc, ".unit-segment", "Touch");
    tap(&mut doc, touch);
    doc
}

/// Every label shown in an open menu, as (what it reads, the room it has,
/// the width its words are).
fn labels(doc: &DioxusDocument) -> Vec<(String, f64, f64)> {
    let inner = doc.inner.borrow();
    let all = inner.query_selector_all(".unit-label > span").unwrap();
    all.iter()
        .filter_map(|&words| {
            let label = inner.get_node(words)?.parent?;
            let room = inner.get_client_bounding_rect(label)?.width;
            let drawn = inner.get_client_bounding_rect(words)?.width;
            let text = inner.get_node(words)?.text_content();
            (room > 0.0 && drawn > 0.0).then_some((text, room, drawn))
        })
        .collect()
}

/// Under a finger a menu is as wide as its longest row: every label in it is
/// whole, with an icon before it, a tick's column, and a submenu's arrow
/// after it, and the menu is no wider than that takes by much.
#[test]
fn a_fingers_menu_holds_its_longest_label_whole() {
    // Wide enough that a submenu stands beside its parent, at its own width.
    let mut doc = phone(1200);
    let more = first(&doc, "[aria-label=\"More, on glass\"]");
    tap(&mut doc, more);
    let page = find(&doc, ".unit-item", "Page");
    tap(&mut doc, page);
    let seen = labels(&doc);
    for wanted in ["Page or Album Here…", "New Library…", "Provenance"] {
        if wanted == "Provenance" {
            continue;
        }
        assert!(
            seen.iter().any(|(text, ..)| text == wanted),
            "{wanted} is shown"
        );
    }
    for (text, room, drawn) in &seen {
        assert!(drawn <= &(room + 0.5), "{text}: {drawn} in {room}");
    }
    // The submenu is its longest label's width, and not the widest a menu is.
    let menus = doc.inner.borrow().query_selector_all(".unit-menu").unwrap();
    let sub = rect(&doc, menus[1]);
    let (_, room, drawn) = seen
        .iter()
        .find(|(text, ..)| text == "Page or Album Here…")
        .unwrap();
    assert!(
        room - drawn < 40.0,
        "{drawn} in {room}: a few points to spare"
    );
    assert!(sub.2 < 320.0, "{sub:?}");
}

/// A palette's cells are each wide enough for the longest of their labels,
/// which a compact menu grows for; where a phone is too narrow for that the
/// labels are cut short in their own cells, and no two touch.
#[test]
fn a_palettes_labels_are_whole_or_cut_short_apart() {
    for width in [402, 320] {
        let mut doc = phone(width);
        let more = first(&doc, "[aria-label=\"More, on glass\"]");
        tap(&mut doc, more);
        let menu = rect(&doc, first(&doc, ".unit-menu"));
        assert!(
            menu.0 >= 8.0 && menu.0 + menu.2 <= f64::from(width) - 8.0,
            "{width}: {menu:?} inside the page's margins"
        );
        let cells: Vec<NodeId> = {
            let inner = doc.inner.borrow();
            inner
                .query_selector_all(".unit-palette:not(.plain) .unit-cell")
                .unwrap()
                .into_iter()
                .take(4)
                .collect()
        };
        let label_of = |cell: NodeId| {
            let inner = doc.inner.borrow();
            let all = inner.query_selector_all(".unit-cell-label").unwrap();
            *all.iter()
                .find(|&&l| inner.get_node(l).unwrap().parent == Some(cell))
                .unwrap()
        };
        let boxes: Vec<_> = cells
            .iter()
            .map(|&c| (rect(&doc, c), rect(&doc, label_of(c))))
            .collect();
        assert_eq!(boxes.len(), 4);
        for (cell, label) in &boxes {
            assert!(
                label.0 >= cell.0 && label.0 + label.2 <= cell.0 + cell.2 + 0.5,
                "{width}: a label in its own cell: {label:?} in {cell:?}"
            );
        }
        // A label's words are 6 in from its box, so two boxes side by side
        // leave their words 12 apart and more.
        for pair in boxes.windows(2) {
            assert!(
                pair[0].1.0 + pair[0].1.2 <= pair[1].1.0 + 0.5,
                "{width}: {pair:?}"
            );
        }
        let padding = doc
            .inner
            .borrow()
            .resolved_style_value(label_of(cells[1]), "padding-left");
        assert_eq!(padding, "6px");
        if width == 402 {
            // "Bookmarked" is whole: its box is narrower than its cell.
            let (cell, label) = boxes[1];
            assert!(label.2 < cell.2, "{label:?} in {cell:?}");
            assert!(menu.2 > unit::menu::Sizes::TOUCH.max_width, "{menu:?}");
        }
    }
}

/// On a phone a submenu stands over its parent: it covers the row that
/// opened it and begins with that row's label, which goes back; the parent
/// under it is dimmed and shows no lit row; and a press on what shows of the
/// parent goes back too, choosing nothing.
#[test]
fn a_submenu_over_its_parent_begins_with_the_way_back() {
    let mut doc = phone(402);
    let more = first(&doc, "[aria-label=\"More, on glass\"]");
    tap(&mut doc, more);
    let before = said(&doc);
    let menus = doc.inner.borrow().query_selector_all(".unit-menu").unwrap();
    let (parent, sub) = (menus[0], menus[1]);
    let class = |doc: &DioxusDocument, node: NodeId| {
        let inner = doc.inner.borrow();
        inner
            .get_node(node)
            .unwrap()
            .attr(blitz_dom::local_name!("class"))
            .unwrap_or("")
            .to_string()
    };
    let attr = |doc: &DioxusDocument, node: NodeId, name: &str| {
        let inner = doc.inner.borrow();
        let node = inner.get_node(node).unwrap();
        node.attrs()
            .and_then(|attrs| attrs.iter().find(|a| &*a.name.local == name))
            .map(|a| a.value.to_string())
    };
    let within = |doc: &DioxusDocument, menu: NodeId, selector: &str| -> Vec<NodeId> {
        let inner = doc.inner.borrow();
        let all = inner.query_selector_all(selector).unwrap();
        all.into_iter()
            .filter(|&id| {
                let mut at = inner.get_node(id).unwrap().parent;
                while let Some(up) = at {
                    if up == menu {
                        return true;
                    }
                    at = inner.get_node(up).unwrap().parent;
                }
                false
            })
            .collect()
    };
    let moves = find(&doc, ".unit-item", "Move");
    let row = rect(&doc, moves);
    tap(&mut doc, moves);
    assert!(displayed(&doc, sub), "the submenu is open");
    assert_eq!(
        said(&doc),
        before,
        "and the tap that opened it chose nothing from it"
    );
    let (p, s) = (rect(&doc, parent), rect(&doc, sub));
    assert_eq!((s.0, s.2), (p.0, p.2), "as wide as its parent, over it");
    // Its first row is the way back, on the row that opened it.
    let back = within(&doc, sub, ".unit-menu-back");
    assert_eq!(back.len(), 1);
    let back = back[0];
    assert_eq!(rect(&doc, back), row);
    let text = doc.inner.borrow().get_node(back).unwrap().text_content();
    assert_eq!(text.trim(), "Move");
    assert_eq!(
        attr(&doc, back, "aria-label").as_deref(),
        Some("Back from Move")
    );
    assert_eq!(attr(&doc, back, "role").as_deref(), Some("menuitem"));
    let first_item = find(&doc, ".unit-item", "Move to…");
    assert_eq!(
        rect(&doc, first_item).1,
        row.1 + row.3,
        "its entries under it"
    );
    // The parent is dimmed, and shows no lit row.
    assert!(
        class(&doc, parent).contains("unit-under"),
        "{}",
        class(&doc, parent)
    );
    assert!(within(&doc, parent, ".unit-item.hot").is_empty());
    let rows = within(&doc, parent, ".unit-menu-rows")[0];
    assert_eq!(opacity(&doc, rows), 0.55);
    // The way back, tapped: the parent alone, as it was.
    tap(&mut doc, back);
    assert!(!displayed(&doc, sub), "back to the parent");
    assert!(displayed(&doc, parent));
    assert!(!class(&doc, parent).contains("unit-under"));
    assert_eq!(opacity(&doc, rows), 1.0);
    assert_eq!(said(&doc), before);
    // Open again, a press on what shows of the parent goes back, and
    // chooses nothing of it.
    let moves = find(&doc, ".unit-item", "Move");
    tap(&mut doc, moves);
    assert!(displayed(&doc, sub));
    let reflow = find(&doc, ".unit-cell", "Reflow");
    tap(&mut doc, reflow);
    assert!(!displayed(&doc, sub) && displayed(&doc, parent));
    assert_eq!(said(&doc), before, "nothing chosen");
    // (Left and Escape go back as well: the menu's own tests.)
}

/// What a host would show the system's menus with, here a list of what it
/// was asked for; `shows` is whether it can.
struct Asked {
    menus: std::cell::RefCell<Vec<unit::SystemMenu>>,
    shows: bool,
}

impl unit::Presenter for Asked {
    fn menu(&self, menu: &unit::SystemMenu) -> bool {
        self.menus.borrow_mut().push(menu.clone());
        self.shows
    }
}

/// Two context menus on a page that asks for the system's, the second of
/// which asks for unit's, and what the last one chose.
#[derive(Props, Clone)]
struct Presented {
    asked: std::rc::Rc<Asked>,
}

impl PartialEq for Presented {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.asked, &other.asked)
    }
}

#[allow(non_snake_case)]
fn PresentedPage(p: Presented) -> Element {
    use unit::prelude::*;
    #[component]
    fn Menus(asked: Presented) -> Element {
        let unit = use_unit();
        use_hook(|| {
            unit.set_viewport(600.0, 400.0);
            unit.set_presenter(Some(asked.asked.clone()));
        });
        let mut said = use_signal(|| "Nothing yet.".to_string());
        let entries: Vec<Entry> = vec![Item::new(1, "Copy").into(), Item::new(2, "Paste").into()];
        rsx! {
            ContextMenu { entries: entries.clone(), onpick: move |i| said.set(format!("Chose {i}.")),
                div { class: "asks", style: "height: 40px", "The system's" }
            }
            ContextMenu { entries, presents: Presents::Unit, onpick: move |i| said.set(format!("Chose {i}.")),
                div { class: "keeps", style: "height: 40px", "Unit's" }
            }
            div { class: "gallery-said", "{said}" }
        }
    }
    rsx! {
        UnitRoot { presents: Presents::System, appearance: Appearance::Dark, motion: MotionSetting::Reduced,
            Menus { asked: p }
        }
    }
}

fn presented(shows: bool) -> (DioxusDocument, std::rc::Rc<Asked>) {
    let asked = std::rc::Rc::new(Asked {
        menus: Default::default(),
        shows,
    });
    let props = Presented {
        asked: asked.clone(),
    };
    let vdom = VirtualDom::new_with_props(PresentedPage, props);
    let mut doc = DioxusDocument::new(vdom, in_inter());
    doc.inner
        .borrow_mut()
        .set_viewport(Viewport::new(600, 400, 1.0, ColorScheme::Light));
    doc.initial_build();
    settle(&mut doc);
    (doc, asked)
}

/// A page that asks for the system's menus gets the host's: told what the
/// menu holds, where and in which appearance, unit drawing none, and the
/// choice reaching the page from outside its runtime.
#[test]
fn the_systems_menu_is_shown_where_the_page_asks_and_its_choice_comes_back() {
    let (mut doc, asked) = presented(true);
    let area = find(&doc, ".asks", "The system's");
    let (x, y, w, h) = rect(&doc, area);
    right_click(&mut doc, area);
    assert!(!menu_open(&doc), "unit drew a menu under the system's");
    let menu = asked.menus.borrow_mut().pop().expect("no menu asked for");
    assert!(asked.menus.borrow().is_empty(), "asked for twice");
    assert_eq!(menu.entries.len(), 2);
    assert_eq!(menu.appearance, unit::Appearance::Dark);
    assert_eq!(menu.at, (x + w / 2.0, y + h / 2.0));
    std::thread::spawn(move || menu.reply.choose(2))
        .join()
        .unwrap();
    settle(&mut doc);
    assert_eq!(said(&doc), "Chose 2.");

    // Dismissed: let go, and nothing is chosen.
    right_click(&mut doc, area);
    drop(asked.menus.borrow_mut().pop());
    settle(&mut doc);
    assert_eq!(said(&doc), "Chose 2.");
}

/// unit draws the menu where the host cannot show it, and where the menu
/// itself says unit does.
#[test]
fn unit_draws_a_menu_the_system_does_not() {
    let (mut doc, asked) = presented(false);
    let area = find(&doc, ".asks", "The system's");
    right_click(&mut doc, area);
    assert_eq!(asked.menus.borrow().len(), 1);
    assert!(menu_open(&doc), "no menu at all");

    let (mut doc, asked) = presented(true);
    let area = find(&doc, ".keeps", "Unit's");
    right_click(&mut doc, area);
    assert!(asked.menus.borrow().is_empty(), "the system was asked");
    assert!(menu_open(&doc));
}

/// Real time going by, for what unit moves itself: a lens goes by the
/// system's clock and not the page's.
fn wait(doc: &mut DioxusDocument, seconds: f64) {
    let from = std::time::Instant::now();
    while from.elapsed().as_secs_f64() < seconds {
        std::thread::sleep(std::time::Duration::from_millis(8));
        settle(doc);
    }
}

/// What waits for the next frame of a window that draws none until told to.
#[derive(Clone, Default)]
struct Frames(Rc<RefCell<Vec<FrameWait>>>);

/// Whether the frame has begun, and what to wake when it does.
type FrameWait = Rc<RefCell<(bool, Option<Waker>)>>;

impl Frames {
    fn next(&self) -> Pin<Box<dyn Future<Output = bool>>> {
        let wait = FrameWait::default();
        self.0.borrow_mut().push(wait.clone());
        Box::pin(std::future::poll_fn(move |cx| {
            let mut wait = wait.borrow_mut();
            wait.1 = Some(cx.waker().clone());
            if wait.0 {
                Poll::Ready(true)
            } else {
                Poll::Pending
            }
        }))
    }

    fn draw(&self, doc: &mut DioxusDocument) {
        for wait in self.0.take() {
            let waker = {
                let mut wait = wait.borrow_mut();
                wait.0 = true;
                wait.1.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        }
        settle(doc);
    }
}

/// Something of the page's own that moves three steps, on frames the host
/// gives: where `Frames` is `None`, on a host that has none to give.
#[allow(non_snake_case)]
fn Stepping() -> Element {
    rsx! {
        unit::UnitRoot { Steps {} }
    }
}

#[allow(non_snake_case)]
fn Steps() -> Element {
    let unit = unit::use_unit();
    let running = use_signal(|| false);
    let steps = use_signal(|| 0);
    use_hook(move || {
        let frames = consume_context::<Option<Frames>>();
        unit.set_frames(move || match &frames {
            Some(frames) => frames.next(),
            None => Box::pin(async { false }),
        });
        unit::scroll::frames(unit, running, move |_| {
            let mut steps = steps;
            steps += 1;
            *steps.peek() < 3
        });
    });
    rsx! { div { id: "steps", aria_label: "{steps}" } }
}

/// What unit moves itself steps once in each of the host's frames, and asks
/// for no more once it is still. A host that has none to give, and no sleep
/// either, has it where it rests at once.
#[test]
fn motion_steps_with_the_hosts_frames() {
    let page = |frames: Option<Frames>| {
        let vdom = VirtualDom::new(Stepping).with_root_context(frames);
        let mut doc = DioxusDocument::new(vdom, in_inter());
        doc.initial_build();
        settle(&mut doc);
        doc
    };
    let steps = |doc: &DioxusDocument| attr(doc, first(doc, "#steps"), "aria-label").unwrap();

    let frames = Frames::default();
    let mut doc = page(Some(frames.clone()));
    assert_eq!(steps(&doc), "0");
    for step in ["1", "2", "3"] {
        frames.draw(&mut doc);
        assert_eq!(steps(&doc), step);
    }
    assert!(frames.0.borrow().is_empty());

    assert_eq!(steps(&page(None)), "3");
}

/// The page in the Glass theme, moving: where controls have a lens.
fn page_of_glass(width: u32, height: u32) -> DioxusDocument {
    let mut doc = page_moving(width, height);
    let glass = find(&doc, ".unit-segment", "Glass");
    click(&mut doc, glass);
    wait(&mut doc, 0.3);
    doc
}

/// A pointer event of `id` at a point of the window.
fn press_at(doc: &mut DioxusDocument, id: BlitzPointerId, x: f64, y: f64) {
    let event = |buttons| pointer(id, x, y, buttons);
    doc.handle_ui_event(UiEvent::PointerMove(event(MouseEventButtons::None)));
    doc.handle_ui_event(UiEvent::PointerDown(event(MouseEventButtons::Primary)));
    settle(doc);
}

fn drag_to(doc: &mut DioxusDocument, id: BlitzPointerId, from: (f64, f64), to: (f64, f64)) {
    for i in 1..=6 {
        let part = f64::from(i) / 6.0;
        let (x, y) = (
            from.0 + (to.0 - from.0) * part,
            from.1 + (to.1 - from.1) * part,
        );
        let event = pointer(id, x, y, MouseEventButtons::Primary);
        doc.handle_ui_event(UiEvent::PointerMove(event));
        settle(doc);
    }
}

fn let_go(doc: &mut DioxusDocument, id: BlitzPointerId, x: f64, y: f64) {
    let event = pointer(id, x, y, MouseEventButtons::None);
    doc.handle_ui_event(UiEvent::PointerUp(event));
    settle(doc);
}

fn middle(doc: &DioxusDocument, node: NodeId) -> (f64, f64) {
    let (x, y, w, h) = rect(doc, node);
    (x + w / 2.0, y + h / 2.0)
}

fn lenses(doc: &DioxusDocument) -> Vec<NodeId> {
    let inner = doc.inner.borrow();
    let lit = inner.query_selector_all(".unit-lens.lit").unwrap();
    lit.into_iter().collect()
}

/// The middle of a lens as it is drawn: a transform moves it from where it is
/// laid out, which a node's own box says nothing of.
fn lens_at(doc: &DioxusDocument, lens: NodeId) -> f64 {
    let style = attr(doc, lens, "style").unwrap();
    let moved = style.split("translateX(").nth(1).unwrap();
    let moved: f64 = moved.split("px").next().unwrap().parse().unwrap();
    middle(doc, lens).0 + moved
}

fn has_class(doc: &DioxusDocument, node: NodeId, class: &str) -> bool {
    let inner = doc.inner.borrow();
    let node = inner.get_node(node).unwrap();
    node.attr(blitz_dom::local_name!("class"))
        .is_some_and(|c| c.split_whitespace().any(|c| c == class))
}

/// Pressed, a switch's knob is a lens larger than it; dragged across, the
/// switch turns once, as it is let go; and the lens settles and is gone.
#[test]
fn a_glass_switch_is_dragged_across_under_a_lens() {
    for id in [BlitzPointerId::MOUSE, BlitzPointerId::finger(1)] {
        let mut doc = page_of_glass(1200, 800);
        let switch = first(&doc, ".unit-switch");
        let knob = first(&doc, ".unit-switch-knob");
        let (_, _, kw, _) = rect(&doc, knob);
        let track = first(&doc, ".unit-switch-track");
        let at = middle(&doc, track);
        assert!(!has_class(&doc, switch, "on"));
        assert!(lenses(&doc).is_empty(), "none at rest");

        press_at(&mut doc, id, at.0, at.1);
        drag_to(&mut doc, id, at, (at.0 + 30.0, at.1));
        wait(&mut doc, 0.35);
        let lit = lenses(&doc);
        assert_eq!(lit.len(), 1);
        assert!(rect(&doc, lit[0]).2 > kw * 1.3, "lifted, it is larger");
        assert!(has_class(&doc, switch, "on"), "drawn as it will be");
        let checked = |doc: &DioxusDocument| {
            let inner = doc.inner.borrow();
            let node = inner.get_node(switch).unwrap();
            node.attrs()
                .unwrap()
                .iter()
                .any(|a| &*a.name.local == "aria-checked" && &*a.value == "true")
        };
        assert!(!checked(&doc), "and not yet turned");

        // Let go well off the switch: the drag is still its own.
        let_go(&mut doc, id, at.0 + 30.0, at.1 + 200.0);
        assert!(checked(&doc), "turned as it is let go");
        wait(&mut doc, 1.6);
        assert!(lenses(&doc).is_empty(), "and the lens has gone");
        assert!(checked(&doc), "turned once, and not back by a click");

        // Dragged there and back, it is as it was.
        press_at(&mut doc, id, at.0, at.1);
        drag_to(&mut doc, id, at, (at.0 - 30.0, at.1));
        drag_to(&mut doc, id, (at.0 - 30.0, at.1), at);
        let_go(&mut doc, id, at.0, at.1);
        assert!(checked(&doc));

        // And a plain press still turns it.
        tap_by(&mut doc, switch, id);
        assert!(!checked(&doc));
        assert_eq!(lenses(&doc).len(), 1, "under a lens too");
    }
}

/// The chosen segment is picked up and carried along; another is only
/// pressed.
#[test]
fn a_glass_segment_is_carried_to_another() {
    let mut doc = page_of_glass(1200, 800);
    let mouse = BlitzPointerId::MOUSE;
    let (day, week, month) = (
        find(&doc, ".unit-segment", "Day"),
        find(&doc, ".unit-segment", "Week"),
        find(&doc, ".unit-segment", "Month"),
    );
    click(&mut doc, day);
    wait(&mut doc, 1.5);
    assert!(has_class(&doc, day, "on"));
    let (from, to) = (middle(&doc, day), middle(&doc, month));
    press_at(&mut doc, mouse, from.0, from.1);
    drag_to(&mut doc, mouse, from, to);
    wait(&mut doc, 0.5);
    let lens = lenses(&doc);
    assert_eq!(lens.len(), 1);
    assert!((lens_at(&doc, lens[0]) - to.0).abs() < 1.0, "over Month");
    let_go(&mut doc, mouse, to.0, to.1);
    assert!(has_class(&doc, month, "on") && !has_class(&doc, day, "on"));
    wait(&mut doc, 1.5);
    assert!(lenses(&doc).is_empty());

    // Not the chosen one: it is not picked up, and nothing is chosen by
    // carrying it.
    let from = middle(&doc, week);
    press_at(&mut doc, mouse, from.0, from.1);
    assert!(lenses(&doc).is_empty());
    let_go(&mut doc, mouse, from.0, from.1);
    assert!(has_class(&doc, week, "on"), "but it is pressed");
}

/// A finger that sets off down the page from a control is scrolling: it
/// lifts no lens, and turns nothing.
#[test]
fn a_finger_scrolling_off_a_glass_switch_leaves_it_alone() {
    let mut doc = page_of_glass(1200, 400);
    let finger = BlitzPointerId::finger(1);
    let switch = first(&doc, ".unit-switch");
    let at = middle(&doc, switch);
    press_at(&mut doc, finger, at.0, at.1);
    drag_to(&mut doc, finger, at, (at.0 + 2.0, at.1 - 80.0));
    wait(&mut doc, 0.3);
    assert!(lenses(&doc).is_empty());
    let_go(&mut doc, finger, at.0 + 2.0, at.1 - 80.0);
    assert!(!has_class(&doc, switch, "on"));
}

/// A slider's lens is where its value is, and a tab bar's goes with the
/// finger to the place it is let go over.
#[test]
fn a_sliders_and_a_tab_bars_lens_follow_the_finger() {
    let mut doc = page_of_glass(1200, 4000);
    let finger = BlitzPointerId::finger(1);
    let thumb = first(&doc, ".unit-slider-thumb");
    let from = middle(&doc, thumb);
    press_at(&mut doc, finger, from.0, from.1);
    drag_to(&mut doc, finger, from, (from.0 + 40.0, from.1));
    wait(&mut doc, 0.6);
    let lens = lenses(&doc);
    assert_eq!(lens.len(), 1);
    assert!((lens_at(&doc, lens[0]) - from.0 - 40.0).abs() < 3.0);
    let_go(&mut doc, finger, from.0 + 40.0, from.1);
    wait(&mut doc, 1.5);
    assert!(lenses(&doc).is_empty());
    assert!((middle(&doc, thumb).0 - from.0 - 40.0).abs() < 3.0);

    let (shelf, share) = (
        labelled(&doc, ".unit-tabbar-item", "Shelf"),
        labelled(&doc, ".unit-tabbar-item", "Share"),
    );
    let (from, to) = (middle(&doc, shelf), middle(&doc, share));
    press_at(&mut doc, finger, from.0, from.1);
    drag_to(&mut doc, finger, from, to);
    for _ in 0..200 {
        let lens = lenses(&doc);
        if lens.len() == 1 && (lens_at(&doc, lens[0]) - to.0).abs() < 1.0 {
            break;
        }
        wait(&mut doc, 0.02);
    }
    assert_eq!(lenses(&doc).len(), 1);
    // Under it is the place's own label again, in the accent, and the label
    // that was there cut away; the places it is clear of are left alone.
    let labels = |doc: &DioxusDocument, item| {
        let styles = ["unit-tabbar-face", "unit-lens-copy"].map(|class| {
            let inner = doc.inner.borrow();
            let child = inner.get_node(item).unwrap().children.iter().copied();
            let found = child
                .filter_map(|id| inner.get_node(id)?.element_data())
                .find(|e| e.attr(blitz_dom::local_name!("class")) == Some(class));
            let style = found.unwrap().attr(blitz_dom::local_name!("style"));
            let style = style.expect("a label says how it is cut");
            // Whole, it says so: dioxus-web keeps what a new style leaves
            // out, and a hole left in the label is a word gone.
            assert!(style.contains("clip-path: path") || style.contains("clip-path: none"));
            style.contains("clip-path: path")
        });
        let text = doc.inner.borrow().get_node(item).unwrap().text_content();
        (styles, text)
    };
    assert_eq!(labels(&doc, share), ([true, true], "ShareShare".into()));
    assert_eq!(labels(&doc, shelf), ([false, false], "Shelf".into()));
    let_go(&mut doc, finger, to.0, to.1);
    assert!(has_class(&doc, share, "on"));
    // A tab at rest has no face: the lens clears away as it comes down, and
    // leaves nothing to vanish when it has.
    let faces = |doc: &DioxusDocument| {
        let inner = doc.inner.borrow();
        let lit = inner.query_selector_all(".unit-tabbar .unit-lens-face.lit");
        lit.unwrap().len()
    };
    let mut last = 1.0;
    for _ in 0..200 {
        let Some(&lens) = lenses(&doc).first() else {
            break;
        };
        assert_eq!(faces(&doc), 0);
        let style = attr(&doc, lens, "style").unwrap();
        let opacity = style.split("opacity: ").nth(1).unwrap();
        last = opacity.split(';').next().unwrap().parse::<f64>().unwrap();
        wait(&mut doc, 0.008);
    }
    assert!(lenses(&doc).is_empty());
    assert_eq!(labels(&doc, share), ([false, false], "Share".into()));
    assert!(last < 0.1, "all but clear as it goes: {last}");
}

/// A theme with no glass has no lens, nor a page that keeps still.
#[test]
fn there_is_no_lens_without_glass_or_motion() {
    let mut doc = page_moving(1200, 800);
    let track = first(&doc, ".unit-switch-track");
    let at = middle(&doc, track);
    press_at(&mut doc, BlitzPointerId::MOUSE, at.0, at.1);
    wait(&mut doc, 0.1);
    assert!(lenses(&doc).is_empty());
    let mut doc = page(1200, 800);
    let glass = find(&doc, ".unit-segment", "Glass");
    click(&mut doc, glass);
    press_at(&mut doc, BlitzPointerId::MOUSE, at.0, at.1);
    wait(&mut doc, 0.1);
    assert!(lenses(&doc).is_empty());
}

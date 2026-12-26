//! A navigation stack laid out by Blitz with no window, on frames the test
//! draws: what is where while one place slides over another, and a finger
//! that takes the top one away. Where things are is asked by what is pressed
//! at a point, which goes by a transform as a node's own box does not.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use atomic_refcell::AtomicRefCell;
use blitz_dom::{Document, DocumentConfig};
use blitz_traits::events::{
    BlitzPointerEvent, BlitzPointerId, MouseEventButton, MouseEventButtons, PointerCoords,
    PointerDetails, UiEvent,
};
use blitz_traits::shell::{ColorScheme, Viewport};
use dioxus::prelude::*;
use dioxus_native::DioxusDocument;
use keyboard_types::Modifiers;
use unit::prelude::*;

const WIDTH: f64 = 400.0;
const HEIGHT: f64 = 800.0;

type FrameWait = Rc<RefCell<(bool, Option<Waker>)>>;

/// What waits for the next frame, and what the page is asked to do.
#[derive(Clone, Default)]
struct Host {
    waits: Rc<RefCell<Vec<FrameWait>>>,
    /// How often the page was asked to go back.
    asked: Rc<RefCell<u32>>,
}

impl Host {
    fn next(&self) -> Pin<Box<dyn Future<Output = bool>>> {
        let wait = FrameWait::default();
        self.waits.borrow_mut().push(wait.clone());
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
        for wait in self.waits.take() {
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

    /// Frames until nothing moves.
    fn rest(&self, doc: &mut DioxusDocument) {
        for _ in 0..400 {
            if self.waits.borrow().is_empty() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
            self.draw(doc);
        }
        panic!("it never came to rest");
    }
}

#[derive(Props, Clone, PartialEq)]
struct Asked {
    keep: bool,
    /// Whether the page goes back when a finger asks it to.
    #[props(default = true)]
    goes: bool,
    /// How many places it begins with.
    depth: usize,
}

#[allow(non_snake_case)]
fn Page(asked: Asked) -> Element {
    rsx! {
        UnitRoot { theme: Theme::ios(), density: Density::Touch, Stacked { ..asked } }
    }
}

#[allow(non_snake_case)]
fn Stacked(asked: Asked) -> Element {
    let unit = use_unit();
    let host = use_hook(|| {
        let host = consume_context::<Host>();
        let frames = host.clone();
        unit.set_frames(move || frames.next());
        host
    });
    let mut depth = use_signal(|| asked.depth);
    let places = (0..depth())
        .map(|i| {
            Place::new(
                format!("p{i}"),
                rsx! { Leaf { i, onin: move |_| depth += 1, onroot: move |_| depth.set(1) } },
            )
        })
        .collect::<Vec<_>>();
    rsx! {
        div { style: "position: absolute; left: 0; top: 0; width: {WIDTH}px; height: {HEIGHT}px",
            NavStack { keep: asked.keep, places, onback: move |_| {
                *host.asked.borrow_mut() += 1;
                if asked.goes {
                    depth -= 1;
                }
            } }
        }
    }
}

/// A page that scrolls, with a button along its top to go in and one to go to
/// the root, both as wide as it is.
#[component]
fn Leaf(i: usize, onin: EventHandler<()>, onroot: EventHandler<()>) -> Element {
    let front = use_front();
    rsx! {
        div { id: "leaf{i}", "data-front": "{front}", style: "position: absolute; left: 0; top: 0; right: 0; bottom: 0; overflow-y: auto",
            div { id: "in{i}", style: "height: 50px", onclick: move |_| onin.call(()), "in" }
            div { id: "root{i}", style: "height: 50px", onclick: move |_| onroot.call(()), "root" }
            div { id: "rest{i}", style: "height: 3000px", "{i}" }
        }
    }
}

fn settle(doc: &mut DioxusDocument) {
    for _ in 0..3 {
        Document::poll(doc, Some(Context::from_waker(Waker::noop())));
        doc.inner.borrow_mut().resolve(0.0);
    }
}

fn page(asked: Asked) -> (DioxusDocument, Host) {
    let host = Host::default();
    let config = DocumentConfig {
        font_ctx: Some(blitz_dom::build_single_font_ctx(include_bytes!(
            "../blitz/InterVariable.ttf"
        ))),
        ..Default::default()
    };
    let vdom = VirtualDom::new_with_props(Page, asked).with_root_context(host.clone());
    let mut doc = DioxusDocument::new(vdom, config);
    doc.inner.borrow_mut().set_viewport(Viewport::new(
        WIDTH as u32,
        HEIGHT as u32,
        1.0,
        ColorScheme::Light,
    ));
    doc.initial_build();
    settle(&mut doc);
    (doc, host)
}

fn asked(depth: usize) -> Asked {
    Asked {
        keep: false,
        goes: true,
        depth,
    }
}

const FINGER: BlitzPointerId = BlitzPointerId::finger(1);

fn pointer(x: f64, y: f64, buttons: MouseEventButtons) -> BlitzPointerEvent {
    let (x, y) = (x as f32, y as f32);
    BlitzPointerEvent {
        id: FINGER,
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

fn down(doc: &mut DioxusDocument, x: f64, y: f64) {
    doc.handle_ui_event(UiEvent::PointerDown(pointer(
        x,
        y,
        MouseEventButtons::Primary,
    )));
    settle(doc);
}

/// To `x`, `y` in steps, resting there: a finger that is not flicking.
fn drag(doc: &mut DioxusDocument, from: (f64, f64), to: (f64, f64)) {
    for i in 1..=20 {
        let part = f64::from(i) / 20.0;
        let at = |a: f64, b: f64| a + (b - a) * part;
        doc.handle_ui_event(UiEvent::PointerMove(pointer(
            at(from.0, to.0),
            at(from.1, to.1),
            MouseEventButtons::Primary,
        )));
        settle(doc);
    }
    std::thread::sleep(Duration::from_millis(150));
}

fn up(doc: &mut DioxusDocument, x: f64, y: f64) {
    doc.handle_ui_event(UiEvent::PointerUp(pointer(x, y, MouseEventButtons::None)));
    settle(doc);
}

fn tap(doc: &mut DioxusDocument, x: f64, y: f64) {
    down(doc, x, y);
    up(doc, x, y);
}

/// Which place is drawn at `x`, over the drag's own field, which is over all.
fn at(doc: &DioxusDocument, x: f64) -> Option<String> {
    let inner = doc.inner.borrow();
    let mut node = Some(inner.hit(x as f32, 400.0)?.node_id);
    while let Some(id) = node {
        let n = inner.get_node(id)?;
        if let Some(id) = n.attr(blitz_dom::local_name!("id"))
            && id.starts_with("leaf")
        {
            return Some(id.to_string());
        }
        node = n.parent;
    }
    None
}

fn count(doc: &DioxusDocument, selector: &str) -> usize {
    let inner = doc.inner.borrow();
    inner.query_selector_all(selector).unwrap().len()
}

/// How far a place has been moved, as a part of the width.
fn moved(doc: &DioxusDocument, part: &str) -> f64 {
    let inner = doc.inner.borrow();
    let node = inner
        .query_selector(&format!(".unit-nav-place.{part}"))
        .unwrap()
        .unwrap_or_else(|| panic!("no place {part}"));
    let style = inner
        .get_node(node)
        .unwrap()
        .attr(blitz_dom::local_name!("style"))
        .unwrap()
        .to_string();
    let moved = style.split("translateX(").nth(1).unwrap();
    moved.split('%').next().unwrap().parse::<f64>().unwrap() / 100.0
}

#[test]
fn going_in_slides_the_new_place_over_the_old_one() {
    let (mut doc, host) = page(asked(1));
    tap(&mut doc, 200.0, 25.0);
    // Before the first frame it is all still off the page, and in front.
    assert_eq!(moved(&doc, "over"), 1.0);
    assert_eq!(moved(&doc, "under"), 0.0);
    assert_eq!(count(&doc, "#leaf0[data-front=\"false\"]"), 1);
    assert_eq!(count(&doc, "#leaf1[data-front=\"true\"]"), 1);
    std::thread::sleep(Duration::from_millis(20));
    host.draw(&mut doc);
    std::thread::sleep(Duration::from_millis(40));
    host.draw(&mut doc);
    let over = moved(&doc, "over");
    assert!(over > 0.0 && over < 1.0, "{over}");
    assert!((moved(&doc, "under") + 0.3 * (1.0 - over)).abs() < 0.001);
    let edge = over * WIDTH;
    assert_eq!(at(&doc, edge + 5.0).as_deref(), Some("leaf1"));
    host.rest(&mut doc);
    assert_eq!(at(&doc, 5.0).as_deref(), Some("leaf1"));
    assert_eq!(count(&doc, ".unit-nav-place"), 1);
    assert_eq!(count(&doc, ".unit-nav-place[style*=\"transform\"]"), 0);
}

#[test]
fn going_back_shows_the_place_under_as_the_top_one_leaves() {
    let (mut doc, host) = page(asked(4));
    assert_eq!(at(&doc, 200.0).as_deref(), Some("leaf3"));
    tap(&mut doc, 200.0, 75.0);
    std::thread::sleep(Duration::from_millis(40));
    host.draw(&mut doc);
    std::thread::sleep(Duration::from_millis(40));
    host.draw(&mut doc);
    assert_eq!(count(&doc, ".unit-nav-place"), 2, "the first and the last");
    assert_eq!(
        at(&doc, WIDTH - 2.0),
        None,
        "the one leaving is not pressed"
    );
    host.rest(&mut doc);
    assert_eq!(at(&doc, 200.0).as_deref(), Some("leaf0"));
}

#[test]
fn a_finger_from_the_edge_takes_the_top_place_with_it() {
    let (mut doc, host) = page(asked(2));
    down(&mut doc, 8.0, 400.0);
    drag(&mut doc, (8.0, 400.0), (308.0, 420.0));
    let over = moved(&doc, "over");
    assert!(over > 0.65 && over < 0.75, "{over}");
    assert_eq!(*host.asked.borrow(), 0);
    up(&mut doc, 308.0, 420.0);
    assert_eq!(*host.asked.borrow(), 1);
    host.rest(&mut doc);
    assert_eq!(at(&doc, 200.0).as_deref(), Some("leaf0"));
    assert_eq!(count(&doc, ".unit-drag-field.on"), 0);
}

#[test]
fn a_finger_that_stops_short_leaves_it_there() {
    let (mut doc, host) = page(asked(2));
    down(&mut doc, 8.0, 400.0);
    drag(&mut doc, (8.0, 400.0), (100.0, 400.0));
    up(&mut doc, 100.0, 400.0);
    host.rest(&mut doc);
    assert_eq!(*host.asked.borrow(), 0);
    assert_eq!(at(&doc, 200.0).as_deref(), Some("leaf1"));
    assert_eq!(count(&doc, ".unit-nav-place"), 1);
}

#[test]
fn a_page_that_stays_gets_its_place_back() {
    let (mut doc, host) = page(Asked {
        goes: false,
        ..asked(2)
    });
    down(&mut doc, 8.0, 400.0);
    drag(&mut doc, (8.0, 400.0), (350.0, 400.0));
    up(&mut doc, 350.0, 400.0);
    host.rest(&mut doc);
    assert_eq!(*host.asked.borrow(), 1);
    assert_eq!(at(&doc, 200.0).as_deref(), Some("leaf1"));
}

#[test]
fn a_finger_elsewhere_or_along_the_page_is_the_pages() {
    for (from, to) in [
        ((200.0, 400.0), (390.0, 400.0)),
        ((8.0, 600.0), (30.0, 300.0)),
    ] {
        let (mut doc, host) = page(asked(2));
        down(&mut doc, from.0, from.1);
        drag(&mut doc, from, to);
        assert_eq!(count(&doc, ".unit-nav-place"), 1, "{from:?} {to:?}");
        up(&mut doc, to.0, to.1);
        assert_eq!(*host.asked.borrow(), 0);
    }
}

#[test]
fn a_kept_place_is_scrolled_as_it_was_left() {
    for keep in [true, false] {
        let (mut doc, host) = page(Asked { keep, ..asked(1) });
        let leaf = |doc: &DioxusDocument| {
            let inner = doc.inner.borrow();
            inner.query_selector("#leaf0").unwrap().unwrap()
        };
        let node = leaf(&doc);
        let scrolled = |doc: &DioxusDocument| {
            let inner = doc.inner.borrow();
            inner.get_node(leaf(doc)).unwrap().scroll_offset().y
        };
        {
            let mut inner = doc.inner.borrow_mut();
            inner.get_node_mut(node).unwrap().scroll_offset_mut().y = 20.0;
        }
        settle(&mut doc);
        tap(&mut doc, 200.0, 25.0);
        host.rest(&mut doc);
        assert_eq!(count(&doc, "#leaf0"), usize::from(keep));
        assert_eq!(at(&doc, 200.0).as_deref(), Some("leaf1"));
        tap(&mut doc, 200.0, 75.0);
        host.rest(&mut doc);
        assert_eq!(at(&doc, 200.0).as_deref(), Some("leaf0"));
        assert_eq!(scrolled(&doc), if keep { 20.0 } else { 0.0 });
    }
}

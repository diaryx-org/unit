//! A phone's navigation stack: places one over another, the newest on top.
//! Going into one slides it over the place it was opened from, going back
//! slides it away, and a finger drawn in from the left edge takes it away by
//! hand, showing what is under it on the way.
//!
//! The page keeps the stack, a `Vec` of [`Place`]s with the root first, and
//! gives [`NavStack`] all of it each time. What the stack does about a change
//! follows from the change: more places on top of the same ones is going in,
//! fewer of the same ones is going back (over any number at once), and
//! anything else is somewhere else, shown at once.
//!
//! At rest a place has no transform on it, so that what it holds is laid out,
//! layered and pressed as it would be with no stack round it. Only while two
//! places slide does each carry one.
//!
//! How far, how fast and when a finger's drag counts as going back are iOS
//! 26's as [UiUi](https://github.com/ktiays/UiUi) (MIT) records them, in its
//! navigation controller.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::lens::{DragField, Sprung, asks_for_less, primary};
use crate::scroll::{Tracker, frames, now};
use crate::unit::{Unit, use_unit};

/// How far in from the left edge a finger may go down to take the top place
/// away, in CSS pixels.
const EDGE: f64 = 24.0;

/// How far it goes before it does.
const SLOP: f64 = 15.0;

/// How far the place under moves for the whole of the one over it.
const PARALLAX: f64 = 0.3;

/// How dark the place under is when it is covered.
const DIM: f64 = 0.1;

/// How far ahead a finger let go is taken to be going, in seconds.
const AHEAD: f64 = 0.35;

/// How far over a place has to be headed to go, in CSS pixels, or half the
/// width where that is less.
const FAR: f64 = 187.5;

/// The slide's spring: its swing in seconds, its damping, its push.
const SPRING: (f64, f64, f64) = (0.3, 1.0, 0.0);

/// The longest step the spring takes at once, in seconds: a place slow to
/// draw the first time slides in after it, and does not jump.
const LONGEST: f64 = 0.05;

/// A place in a [`NavStack`]: what is drawn there, under a name that is its
/// own among the places at its depth. A place with another name is another
/// place, and is drawn afresh.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub key: String,
    pub view: Element,
}

impl Place {
    pub fn new(key: impl Into<String>, view: Element) -> Place {
        Place {
            key: key.into(),
            view,
        }
    }
}

/// A place and how many are under it.
#[derive(Clone, Debug, PartialEq)]
struct Layer {
    depth: usize,
    place: Place,
}

impl Layer {
    fn of(places: &[Place], depth: usize) -> Option<Layer> {
        let place = places.get(depth)?.clone();
        Some(Layer { depth, place })
    }

    fn is(&self, other: &Layer) -> bool {
        self.depth == other.depth && self.place.key == other.place.key
    }

    fn on(&self, places: &[Place]) -> bool {
        places
            .get(self.depth)
            .is_some_and(|p| p.key == self.place.key)
    }

    fn id(&self) -> String {
        format!("{}-{}", self.depth, self.place.key)
    }
}

/// Two places, one sliding over the other.
#[derive(Clone, Debug)]
struct Slide {
    under: Layer,
    over: Layer,
}

/// What a place is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Rest,
    Under,
    Over,
    /// Kept for when it is come back to.
    Kept,
}

struct Model {
    places: Vec<Place>,
    slide: Option<Slide>,
    /// How far off the page the place over is: 0 covers it, 1 is gone.
    off: Sprung,
    /// Whether a finger has it.
    held: bool,
}

impl Model {
    /// The stack is now `places`. Whether something slides because of it.
    fn follow(&mut self, places: Vec<Place>, moves: bool) -> bool {
        let old = std::mem::replace(&mut self.places, places);
        let new = &self.places;
        let same = old
            .iter()
            .zip(new)
            .take_while(|(a, b)| a.key == b.key)
            .count();
        if same == old.len() && same == new.len() {
            if let Some(slide) = &mut self.slide {
                for side in [&mut slide.under, &mut slide.over] {
                    if side.on(new) {
                        side.place = new[side.depth].clone();
                    }
                }
            }
            return false;
        }
        self.held = false;
        let top = |places: &[Place]| Layer::of(places, places.len().checked_sub(1)?);
        let (under, over, to) = if same == old.len() {
            (top(&old), top(new), 0.0)
        } else if same == new.len() {
            (top(new), top(&old), 1.0)
        } else {
            (None, None, 0.0)
        };
        let (Some(under), Some(over), true) = (under, over, moves) else {
            self.slide = None;
            return false;
        };
        // Turned round on its way, it keeps its place and its speed.
        let turned = self
            .slide
            .as_ref()
            .is_some_and(|s| s.under.is(&under) && s.over.is(&over));
        if !turned {
            self.off = Sprung::resting(1.0 - to);
        }
        self.slide = Some(Slide { under, over });
        self.off.send(to, SPRING);
        true
    }

    /// Whether the place over is the top one, and not one on its way out.
    fn over_is_top(&self) -> bool {
        self.slide
            .as_ref()
            .is_some_and(|s| s.over.on(&self.places) && s.over.depth + 1 == self.places.len())
    }

    /// A finger takes the top place. Where it had got to, or nothing if there
    /// is nothing under it.
    fn hold(&mut self) -> Option<f64> {
        let under = Layer::of(&self.places, self.places.len().checked_sub(2)?)?;
        let over = Layer::of(&self.places, under.depth + 1)?;
        let has = self
            .slide
            .as_ref()
            .is_some_and(|s| s.under.is(&under) && s.over.is(&over));
        if !has {
            self.off = Sprung::resting(0.0);
        }
        self.slide = Some(Slide { under, over });
        self.held = true;
        Some(self.off.at)
    }

    /// The finger lets go at `speed`, in widths a second, of a page `width`
    /// wide, or is taken away and has none. Whether the place goes.
    fn release(&mut self, speed: Option<f64>, width: f64) -> bool {
        self.held = false;
        let goes = speed.is_some_and(|v| self.off.at + AHEAD * v > (FAR / width).min(0.5));
        self.off.speed = speed.unwrap_or(0.0);
        self.off.send(if goes { 1.0 } else { 0.0 }, SPRING);
        goes
    }

    /// `dt` seconds on. Whether anything still slides.
    fn advance(&mut self, dt: f64) -> bool {
        if self.slide.is_none() {
            return false;
        }
        if self.held {
            return true;
        }
        self.off.advance(dt.min(LONGEST));
        if self.off.moving(0.0005) {
            return true;
        }
        // Taken away by a finger, and the page did not go back: it returns.
        if self.off.to > 0.5 && self.over_is_top() {
            self.off.send(0.0, SPRING);
            return true;
        }
        self.slide = None;
        false
    }

    /// What is drawn, the lowest first.
    fn layers(&self, keep: bool) -> Vec<(Layer, Part)> {
        let top = self.places.len().saturating_sub(1);
        let part = |layer: &Layer| match &self.slide {
            Some(s) if s.under.is(layer) => Part::Under,
            Some(s) if s.over.is(layer) => Part::Over,
            None if layer.depth == top => Part::Rest,
            _ => Part::Kept,
        };
        let mut layers: Vec<_> = (0..self.places.len())
            .filter_map(|depth| Layer::of(&self.places, depth))
            .collect();
        if let Some(s) = &self.slide
            && !s.over.on(&self.places)
        {
            layers.push(s.over.clone());
        }
        layers
            .into_iter()
            .map(|l| (part(&l), l))
            .filter(|(part, _)| keep || *part != Part::Kept)
            .map(|(part, l)| (l, part))
            .collect()
    }
}

/// A finger that went down near the edge.
#[derive(Clone, Default)]
struct Press {
    id: i32,
    from: (f64, f64),
    /// The stack's width, once it is known.
    width: Option<f64>,
    /// Where the finger was as it took the place, and how far off that was.
    took: Option<(f64, f64)>,
    track: Tracker,
}

#[derive(Clone, Copy)]
struct Sliding {
    unit: Unit,
    model: CopyValue<Model>,
    /// Counts the frames, for the places that move with them.
    tick: Signal<u32>,
    /// Counts the slides that began by hand or ended, for the stack.
    turn: Signal<u32>,
    running: Signal<bool>,
}

impl PartialEq for Sliding {
    fn eq(&self, other: &Self) -> bool {
        self.model == other.model
    }
}

impl Sliding {
    fn run(self) {
        frames(self.unit, self.running, move |ms| {
            let Sliding {
                mut model,
                mut tick,
                mut turn,
                ..
            } = self;
            let held = model.peek().held;
            let on = model.write().advance(ms / 1000.0);
            if !on {
                turn += 1;
            } else if !held {
                tick += 1;
            }
            on
        });
    }
}

/// Whether the place a component is in is the one in front: the top of its
/// [`NavStack`], from the moment it is gone to until the moment it is left.
#[derive(Clone, Copy)]
struct Front(ReadSignal<bool>);

/// Whether the [`Place`] this is in is the one in front, and so has the keys,
/// the keyboard and whatever else there is one of; always, outside a
/// [`NavStack`]. While one place slides over another, both are drawn and one
/// is in front.
pub fn use_front() -> ReadSignal<bool> {
    let always = use_signal(|| true);
    try_use_context::<Front>().map_or(always.into(), |f| f.0)
}

/// Places one over another, of which the top one is seen: going into one and
/// back slides it, and so does a finger from the left edge. It fills what it
/// is in, and so does each place.
///
/// ```ignore
/// let mut open = use_signal(|| None::<String>);
/// let mut places = vec![Place::new("list", rsx! { List { onopen: move |n| open.set(Some(n)) } })];
/// if let Some(name) = open() {
///     places.push(Place::new(name.clone(), rsx! { Item { name } }));
/// }
/// rsx! { NavStack { places, onback: move |_| open.set(None) } }
/// ```
#[component]
pub fn NavStack(
    /// The places, the root first.
    places: Vec<Place>,
    /// A finger took the top place away: the page takes it off the stack. If
    /// it does not, the place comes back.
    onback: EventHandler<()>,
    /// Whether going in and back slide. Not where the window is so wide that
    /// a page crossing it is only a wait.
    #[props(default = true)]
    slides: bool,
    /// Whether a finger from the left edge goes back.
    #[props(default = true)]
    swipes: bool,
    /// Whether the places under the top one stay in the page, unseen, each as
    /// it was left: how far it was scrolled, what was typed in it. Otherwise
    /// one is made again as it is come back to, by a page that has its own
    /// way to keep those, or more places than it would keep.
    #[props(default = true)]
    keep: bool,
    #[props(default)] class: String,
) -> Element {
    let unit = use_unit();
    let first = places.clone();
    let mut sliding = Sliding {
        unit,
        model: use_hook(|| {
            CopyValue::new(Model {
                places: first,
                slide: None,
                off: Sprung::resting(0.0),
                held: false,
            })
        }),
        tick: use_signal(|| 0),
        turn: use_signal(|| 0),
        running: use_signal(|| false),
    };
    let mut root = use_signal(|| None::<Rc<MountedData>>);
    let mut press = use_hook(|| CopyValue::new(None::<Press>));
    let mut held = use_signal(|| false);

    sliding.turn.read();
    let motion = *unit.motion.read();
    let slides = slides
        && unit.theme.read().travel_ms(*unit.density.read(), motion) > 0.0
        && !asks_for_less(motion);
    if sliding.model.write().follow(places, slides) {
        // The frames begin once this has been drawn.
        spawn(async move { sliding.run() });
    }

    let (layers, swipes, moving) = {
        let model = sliding.model.peek();
        (
            model.layers(keep),
            swipes && slides && model.places.len() > 1,
            model.slide.is_some(),
        )
    };
    let top = sliding.model.peek().places.len().saturating_sub(1);

    let down = move |e: PointerEvent| {
        if !swipes || !primary(&e) || e.pointer_type() != "touch" {
            return;
        }
        if press.peek().is_some() {
            return;
        }
        let at = e.client_coordinates();
        press.set(Some(Press {
            id: e.pointer_id(),
            from: (at.x, at.y),
            ..Press::default()
        }));
        // In a task: Blitz is borrowed while it hands the page an event.
        spawn(async move {
            let Some(root) = root.peek().clone() else {
                return;
            };
            let rect = root.get_client_rect().await.ok();
            let near = rect.filter(|r| r.width() > 0.0 && at.x - r.origin.x < EDGE);
            match (near, press.write().as_mut()) {
                (Some(r), Some(p)) => p.width = Some(r.width()),
                (None, Some(_)) => {}
                (_, None) => return,
            }
            if near.is_none() {
                press.set(None);
            }
        });
    };
    let moved = move |e: PointerEvent| {
        let mut pressed = press.write();
        let Some(p) = pressed.as_mut().filter(|p| p.id == e.pointer_id()) else {
            return;
        };
        let at = e.client_coordinates();
        p.track.push(now(), at.x);
        let Some(width) = p.width else { return };
        if p.took.is_none() {
            let (dx, dy) = (at.x - p.from.0, at.y - p.from.1);
            if dx.abs().max(dy.abs()) <= SLOP {
                return;
            }
            // The other way, or along the page: scrolling, or a drag of
            // something else's.
            let off = (dx > dy.abs())
                .then(|| sliding.model.write().hold())
                .flatten();
            let Some(off) = off else {
                *pressed = None;
                return;
            };
            p.took = Some((at.x, off));
            held.set(true);
            sliding.turn += 1;
        }
        // A stack this one is in leaves the finger to it.
        e.stop_propagation();
        if let Some((x, off)) = p.took {
            let mut model = sliding.model.write();
            if model.held {
                model.off = Sprung::resting((off + (at.x - x) / width).clamp(0.0, 1.0));
                drop(model);
                sliding.tick += 1;
            }
        }
    };
    let mut lifted = move |e: PointerEvent, cancelled: bool| {
        if press.peek().as_ref().is_none_or(|p| p.id != e.pointer_id()) {
            return;
        }
        let Some(p) = press.write().take() else {
            return;
        };
        let (Some(width), Some(_)) = (p.width, p.took) else {
            return;
        };
        held.set(false);
        e.stop_propagation();
        // Unless the page went somewhere else meanwhile.
        if !sliding.model.peek().held {
            return;
        }
        let speed = (!cancelled).then(|| p.track.velocity(now()) * 1000.0 / width);
        let goes = sliding.model.write().release(speed, width);
        if goes {
            onback.call(());
        }
        sliding.run();
    };

    let moving = if moving { " moving" } else { "" };
    let swiped = if swipes { " swipes" } else { "" };
    rsx! {
        div {
            class: "unit-nav{moving}{swiped} {class}",
            onmounted: move |e| root.set(Some(e.data())),
            onpointerdown: down,
            onpointermove: moved,
            onpointerup: move |e| lifted(e, false),
            onpointercancel: move |e| lifted(e, true),
            for (layer, part) in layers {
                Shown { key: "{layer.id()}", sliding, part, front: layer.depth == top && part != Part::Kept, {layer.place.view} }
            }
            DragField { on: held() }
        }
    }
}

/// A place, where the slide has it.
#[component]
fn Shown(sliding: Sliding, part: Part, front: ReadSignal<bool>, children: Element) -> Element {
    use_context_provider(|| Front(front));
    let off = match part {
        Part::Under | Part::Over => {
            sliding.tick.read();
            sliding.model.peek().off.at.clamp(0.0, 1.0)
        }
        Part::Rest | Part::Kept => 0.0,
    };
    // By name: a browser keeps what a new style leaves out (dioxus-web).
    let still = "transform: none".to_string();
    let (class, style) = match part {
        Part::Rest => ("", still),
        Part::Kept => (" kept", still),
        Part::Over => (
            " over",
            format!("transform: translateX({:.3}%)", off * 100.0),
        ),
        Part::Under => (
            " under",
            format!(
                "transform: translateX({:.3}%)",
                (off - 1.0) * PARALLAX * 100.0
            ),
        ),
    };
    let dim = if part == Part::Under {
        (1.0 - off) * DIM
    } else {
        0.0
    };
    rsx! {
        div { class: "unit-nav-place{class}", style, "aria-hidden": (!front()).then_some("true"),
            {children}
            div { class: "unit-nav-dim", style: "opacity: {dim:.4}", "aria-hidden": "true" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(keys: &[&str]) -> Vec<Place> {
        keys.iter()
            .map(|k| Place::new(*k, VNode::empty()))
            .collect()
    }

    fn model(keys: &[&str]) -> Model {
        Model {
            places: places(keys),
            slide: None,
            off: Sprung::resting(0.0),
            held: false,
        }
    }

    fn drawn(m: &Model) -> Vec<(String, Part)> {
        m.layers(false)
            .into_iter()
            .map(|(l, p)| (l.place.key, p))
            .collect()
    }

    fn settle(m: &mut Model) {
        for _ in 0..1000 {
            if !m.advance(0.016) {
                return;
            }
        }
        panic!("it never came to rest");
    }

    #[test]
    fn going_in_and_back_slide_and_elsewhere_does_not() {
        let mut m = model(&["shelf"]);
        assert!(m.follow(places(&["shelf", "book"]), true));
        assert_eq!(m.off.at, 1.0);
        assert_eq!(
            drawn(&m),
            [("shelf".into(), Part::Under), ("book".into(), Part::Over)]
        );
        settle(&mut m);
        assert_eq!(drawn(&m), [("book".into(), Part::Rest)]);
        assert!(!m.follow(places(&["shelf", "other"]), true));
        assert_eq!(drawn(&m), [("other".into(), Part::Rest)]);
        assert!(m.follow(places(&["shelf"]), true));
        assert_eq!(
            drawn(&m),
            [("shelf".into(), Part::Under), ("other".into(), Part::Over)]
        );
        settle(&mut m);
        assert_eq!(drawn(&m), [("shelf".into(), Part::Rest)]);
    }

    #[test]
    fn back_over_several_shows_the_first_and_the_last() {
        let mut m = model(&["a", "b", "c", "d"]);
        assert!(m.follow(places(&["a"]), true));
        assert_eq!(
            drawn(&m),
            [("a".into(), Part::Under), ("d".into(), Part::Over)]
        );
    }

    #[test]
    fn back_before_it_has_come_in_turns_it_round_where_it_is() {
        let mut m = model(&["a"]);
        m.follow(places(&["a", "b"]), true);
        for _ in 0..4 {
            m.advance(0.016);
        }
        let at = m.off.at;
        assert!(at > 0.0 && at < 1.0);
        m.follow(places(&["a"]), true);
        assert_eq!(m.off.at, at);
        settle(&mut m);
        assert_eq!(drawn(&m), [("a".into(), Part::Rest)]);
    }

    #[test]
    fn a_drag_goes_by_where_it_is_headed() {
        let go = |at, speed| {
            let mut m = model(&["a", "b"]);
            m.hold();
            m.off = Sprung::resting(at);
            m.release(Some(speed), 400.0)
        };
        assert!(!go(0.2, 0.0));
        assert!(go(0.6, 0.0));
        assert!(go(0.1, 2.0), "a flick");
        assert!(!go(0.6, -2.0), "a flick back");
    }

    #[test]
    fn a_page_that_does_not_go_back_gets_its_place_again() {
        let mut m = model(&["a", "b"]);
        m.hold();
        m.off = Sprung::resting(0.7);
        assert!(m.release(Some(0.0), 400.0));
        settle(&mut m);
        assert_eq!(m.off.at, 0.0);
        assert_eq!(drawn(&m), [("b".into(), Part::Rest)]);
    }

    #[test]
    fn a_root_is_not_taken_away() {
        assert_eq!(model(&["a"]).hold(), None);
    }

    #[test]
    fn with_no_motion_it_is_there_at_once() {
        let mut m = model(&["a"]);
        assert!(!m.follow(places(&["a", "b"]), false));
        assert_eq!(drawn(&m), [("b".into(), Part::Rest)]);
    }
}

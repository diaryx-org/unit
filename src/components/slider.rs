//! A slider: a value between two bounds, dragged along a track or stepped by
//! the arrows.
//!
//! Where the pointer is along the track is read without measuring it. The
//! track is a row of equal stops, one per value it can take (at most
//! [`STOPS`] + 1), and the stop the pointer is over is the value: measuring
//! the track's width would need the DOM, which a page on dioxus-native can
//! only read from a task while Blitz holds it borrowed. So it works at any
//! width, in a browser and in Blitz alike.

use dioxus::html::{Key, NamedKey};
use dioxus::prelude::*;

use crate::lens::{Lens, LensFace, LensGlass, Sizes, hold_page, use_lens};
use crate::unit::{Kind, use_focus, use_unit};

/// The most stops a track is divided into.
pub const STOPS: usize = 100;

/// The values a slider's track stops at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Track {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl Track {
    /// How many steps from one end to the other, as stops: at most
    /// [`STOPS`].
    pub fn stops(&self) -> usize {
        let range = (self.max - self.min).max(0.0);
        if self.step <= 0.0 {
            return STOPS;
        }
        ((range / self.step).round() as usize).clamp(1, STOPS)
    }

    /// The value at stop `i`.
    pub fn at(&self, i: usize) -> f64 {
        let n = self.stops() as f64;
        self.snap(self.min + (self.max - self.min) * i as f64 / n)
    }

    /// `v` kept within the bounds and on a step.
    pub fn snap(&self, v: f64) -> f64 {
        let v = v.clamp(self.min, self.max);
        if self.step <= 0.0 {
            return v;
        }
        let snapped = self.min + ((v - self.min) / self.step).round() * self.step;
        snapped.clamp(self.min, self.max)
    }

    /// How far along the track `v` is, from 0 to 1.
    pub fn fraction(&self, v: f64) -> f64 {
        if self.max <= self.min {
            return 0.0;
        }
        ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }

    /// What a key does to `v`, or `None` for a key that does nothing.
    pub fn key(&self, key: &Key, v: f64) -> Option<f64> {
        let step = if self.step > 0.0 {
            self.step
        } else {
            (self.max - self.min) / STOPS as f64
        };
        let page = step * (self.stops() as f64 / 10.0).ceil().max(1.0);
        let next = match key {
            Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => v + step,
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => v - step,
            Key::Named(NamedKey::PageUp) => v + page,
            Key::Named(NamedKey::PageDown) => v - page,
            Key::Named(NamedKey::Home) => self.min,
            Key::Named(NamedKey::End) => self.max,
            _ => return None,
        };
        Some(self.snap(next))
    }
}

/// A slider from `min` to `max` in steps of `step` (0: as finely as the
/// track's [`STOPS`] allow). `onchange` is given each value it moves to.
#[component]
pub fn Slider(
    value: f64,
    onchange: EventHandler<f64>,
    #[props(default = 0.0)] min: f64,
    #[props(default = 1.0)] max: f64,
    #[props(default = 0.0)] step: f64,
    /// What it sets, for assistive tech.
    label: Option<String>,
    /// The value as words, where a number alone says too little: "50%".
    text: Option<String>,
    #[props(default)] disabled: bool,
) -> Element {
    let track = Track { min, max, step };
    let focus = use_focus(Kind::Widget, move |key, _| {
        if disabled {
            return false;
        }
        match track.key(key, value) {
            Some(v) => {
                if v != value {
                    onchange.call(v);
                }
                true
            }
            None => false,
        }
    });
    let n = track.stops();
    let part = track.fraction(value);
    let unit = use_unit();
    let lens = use_lens();
    // Where the slider is on the page, once a press has asked: its left and
    // its width. And which press asked, and whether it is still down.
    let mut placed = use_signal(|| None::<(f64, f64)>);
    let mut down = use_signal(|| false);
    // The rail's length: the slider's, less half a thumb at each end.
    let rail = move || {
        let inset = unit.metrics().thumb.inset;
        (*placed.peek()).map(|(_, w)| (w - 2.0 * inset).max(0.0))
    };
    // The part of the way along the thumb was last sent.
    let mut sent = use_signal(|| 0.0);
    let mut set = move |i: usize| {
        let v = track.at(i);
        sent.set(track.fraction(v));
        if let Some(rail) = rail() {
            lens.send(track.fraction(v) * rail, true);
        }
        if v != value && !disabled {
            onchange.call(v);
        }
    };
    // Where the slider is on the page, read as it is pressed: a finger in
    // a browser sends every move to the stop it went down on (iOS Safari
    // and Chrome both capture a touch), so the stops alone would never see
    // it travel. A move anywhere is read against the rail instead.
    let mut mounted = use_signal(|| None::<std::rc::Rc<MountedData>>);
    // Whether a press on it has begun to drag. From then the window's
    // pointer is the slider's, wherever it wanders: a finger drifts off a
    // rail a few points tall, and Blitz, unlike a browser, sends a finger's
    // moves to whatever is under it, the next slider down as readily.
    let mut dragging = use_signal(|| false);
    // Where the press that may become a drag went down.
    let mut pressed = use_signal(|| None::<(f64, f64)>);
    let taking = if dragging() { "auto" } else { "none" };
    // The thumb's press is over.
    let mut lift = move || {
        down.set(false);
        lens.lower();
    };
    // The lens, off the thumb at `from` and on to where it was sent.
    let raise = move |from: f64| {
        let Some(rail) = rail().filter(|_| !disabled && lens.on()) else {
            return;
        };
        let t = unit.metrics().thumb;
        lens.raise(from * rail, Sizes::knob(t.width, t.height));
        lens.send(*sent.peek() * rail, true);
    };
    // The stop under a pointer at `x` along the rail, which is in by the
    // thumb's inset at each end.
    let mut follow = move |x: f64| {
        let Some((left, width)) = *placed.peek() else {
            return;
        };
        let inset = unit.metrics().thumb.inset;
        if width > 2.0 * inset {
            let along = ((x - left - inset) / (width - 2.0 * inset)).clamp(0.0, 1.0);
            set((along * n as f64).round() as usize);
        }
    };
    let off = if disabled { " off" } else { "" };
    rsx! {
        div {
            class: "unit-slider{off}{focus.class()}",
            role: "slider",
            tabindex: if disabled { "-1" } else { "0" },
            "aria-label": label,
            "aria-valuenow": "{value}",
            "aria-valuemin": "{min}",
            "aria-valuemax": "{max}",
            "aria-valuetext": text,
            "aria-disabled": disabled.then_some("true"),
            onmounted: move |e: MountedEvent| mounted.set(Some(e.data())),
            // The drag ends where the pointer lifts, and a renderer may send
            // that to what was pressed rather than to what is under it.
            onpointerup: move |_| {
                pressed.set(None);
                dragging.set(false);
                lift();
            },
            onpointercancel: move |_| {
                pressed.set(None);
                dragging.set(false);
                lift();
            },
            onpointerleave: move |_| {
                if !*dragging.peek() {
                    lift();
                }
            },
            onpointerdown: move |e: PointerEvent| {
                let at = e.client_coordinates();
                pressed.set(Some((at.x, at.y)));
                dragging.set(false);
                focus.press();
                down.set(true);
                let finger = e.pointer_type() == "touch";
                if let Some(m) = mounted.peek().clone() {
                    spawn(async move {
                        if let Ok(r) = m.get_client_rect().await {
                            placed.set(Some((r.origin.x, r.size.width)));
                            if *down.peek() {
                                lens.press(finger, move || raise(part));
                            }
                        }
                    });
                }
            },
            // A press held and moved along the rail: the stop under it, and
            // the drag begun. Not at the press, nor by a move mostly up or
            // down: a finger that goes down on a slider and sets off that way
            // is scrolling the page, and the slider must leave it to.
            onpointermove: move |e: PointerEvent| {
                let Some((x0, y0)) = *pressed.peek() else {
                    return;
                };
                if e.held_buttons().is_empty() || placed.peek().is_none() || disabled {
                    return;
                }
                let at = e.client_coordinates();
                let (dx, dy) = ((at.x - x0).abs(), (at.y - y0).abs());
                if !*dragging.peek() {
                    if dx < 4.0 || dx < dy {
                        return;
                    }
                    dragging.set(true);
                    raise(part);
                }
                follow(at.x);
            },
            ontouchmove: move |e: TouchEvent| hold_page(*dragging.peek(), &e),
            onfocus: move |_| focus.dom_focus(),
            onblur: move |_| focus.dom_blur(),
            div { class: "unit-slider-rail", "aria-hidden": "true",
                div { class: "unit-slider-line" }
                Along { lens, part, rail: rail() }
            }
            // The stops: half a stop at each end, so stop i's middle is at
            // i/n of the way along, where its value is drawn.
            div { class: "unit-slider-stops", "aria-hidden": "true",
                for i in 0..=n {
                    div {
                        key: "{i}",
                        class: "unit-slider-stop",
                        style: if i == 0 || i == n { "flex-grow: 0.5" } else { "flex-grow: 1" },
                        onpointerdown: move |_| set(i),
                    }
                }
            }
            // While it is dragged, the window's pointer is the slider's.
            div {
                class: "unit-slider-drag",
                style: "position: fixed; left: 0; top: 0; right: 0; bottom: 0; z-index: 1000; touch-action: none; pointer-events: {taking};",
                onpointermove: move |e: PointerEvent| {
                    if e.held_buttons().is_empty() {
                        dragging.set(false);
                        lift();
                    } else {
                        follow(e.client_coordinates().x);
                    }
                },
                // A press that finds it still here ends it.
                onpointerdown: move |_| dragging.set(false),
                onpointerup: move |_| dragging.set(false),
                onpointercancel: move |_| dragging.set(false),
                onpointerleave: move |_| {
                    dragging.set(false);
                    lift();
                },
            }
        }
    }
}

/// The fill and the thumb at its end, `part` of the way along; and while the
/// thumb is a lens, wherever that is on its way there. Apart from the slider,
/// so that a frame of the lens draws these again and nothing else.
#[component]
fn Along(lens: Lens, part: f64, rail: Option<f64>) -> Element {
    let lit = lens.lit();
    let shown = match rail {
        Some(rail) if lit && rail > 0.0 => (lens.at() / rail).clamp(0.0, 1.0),
        _ => part,
    };
    let pct = shown * 100.0;
    rsx! {
        div { class: "unit-slider-fill", style: "width: {pct}%" }
        div { class: if lit { "unit-slider-thumb lit" } else { "unit-slider-thumb" }, style: "left: {pct}%" }
        LensFace { lens, class: "unit-lens-knob" }
        LensGlass { lens }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stepped_track_has_a_stop_per_value() {
        let t = Track {
            min: 0.0,
            max: 10.0,
            step: 2.0,
        };
        assert_eq!(t.stops(), 5);
        assert_eq!(t.at(0), 0.0);
        assert_eq!(t.at(3), 6.0);
        assert_eq!(t.at(5), 10.0);
    }

    #[test]
    fn a_continuous_track_is_cut_into_at_most_stops() {
        let t = Track {
            min: 0.0,
            max: 1.0,
            step: 0.0,
        };
        assert_eq!(t.stops(), STOPS);
        assert!((t.at(50) - 0.5).abs() < 1e-9);
        let fine = Track {
            min: 0.0,
            max: 1000.0,
            step: 1.0,
        };
        assert_eq!(fine.stops(), STOPS);
        assert_eq!(fine.at(1), 10.0);
    }

    #[test]
    fn the_keys_step_and_stay_inside() {
        let t = Track {
            min: 0.0,
            max: 10.0,
            step: 1.0,
        };
        let right = Key::Named(NamedKey::ArrowRight);
        assert_eq!(t.key(&right, 3.0), Some(4.0));
        assert_eq!(t.key(&right, 10.0), Some(10.0));
        assert_eq!(t.key(&Key::Named(NamedKey::PageDown), 1.0), Some(0.0));
        assert_eq!(t.key(&Key::Named(NamedKey::End), 1.0), Some(10.0));
        assert_eq!(t.key(&Key::Character("x".into()), 1.0), None);
        assert_eq!(t.snap(3.4), 3.0);
    }
}

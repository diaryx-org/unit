//! The lens: what marks the choice in a switch, a slider, a segmented control
//! or a tab bar, lifted off the control while it is pressed and on its way,
//! in a theme whose floats are glass ([`Shape::glassy`](crate::Shape::glassy)).
//!
//! At rest there is none: the control draws its knob, thumb or face as it
//! does in any theme. Pressed, the lens takes that face's place, swells past
//! the control, clears to glass that bends what is under it at its rim, and
//! goes where the pointer or the choice does, longer as it speeds up and
//! shorter as it slows. Let go, it settles into the face it came from.
//!
//! A row's labels are its own: under it is a copy of them, larger, in the
//! colour of the chosen one, and theirs are cut away there ([`LensLabel`]).
//!
//! It is two elements. The face is behind the control's labels, since at rest
//! it covers what is under it; the glass is over them, and bends them. Both
//! are always in the page, unseen at rest: Blitz does not lay out an
//! absolutely positioned element that a later frame inserts.
//!
//! The springs, the sizes and how the glass goes with them are iOS 26's as
//! [UiUi](https://github.com/ktiays/UiUi) (MIT) records them, in its
//! `LiquidLensView`, `FlexInteraction` and `GlassMaterialProvider`.

use std::f64::consts::TAU;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;

use crate::scroll::frames;
use crate::unit::{Unit, use_unit};

/// How long a lens stays up once lifted, in seconds: a tap shows it.
const HANG: f64 = 0.22;

/// How near to where it is going a lens let go comes down, in CSS pixels.
const NEAR: f64 = 8.0;

/// The longest step the springs take at once, in seconds: a page that was
/// held up moves on from where it was, and does not jump.
const LONGEST: f64 = 0.05;

/// How long a finger rests on a control before its lens lifts: one that
/// sets off sooner may be scrolling the page.
const REST: Duration = Duration::from_millis(100);

/// How far past its own box a label may be drawn, in CSS pixels.
const SPILL: f64 = 12.0;

/// How far a press goes along a control before it is a drag.
pub(crate) const SLOP: f64 = 4.0;

/// How long a spring takes to swing once, in seconds, how much it is damped
/// (1 does not overshoot), and the push it is given as it is sent somewhere
/// new.
pub(crate) type Spring = (f64, f64, f64);

/// A value on a spring. Sent somewhere new it keeps its speed, which a CSS
/// transition does not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sprung {
    pub at: f64,
    /// A second.
    pub speed: f64,
    pub to: f64,
    spring: Spring,
}

impl Sprung {
    pub fn resting(at: f64) -> Sprung {
        Sprung {
            at,
            speed: 0.0,
            to: at,
            spring: (0.25, 1.0, 0.0),
        }
    }

    pub fn send(&mut self, to: f64, spring: Spring) {
        let pull = (TAU / spring.0).powi(2);
        self.speed += (to - self.to) * pull * spring.2;
        self.to = to;
        self.spring = spring;
    }

    /// `dt` seconds on, exactly: the same however the time is cut up.
    pub fn advance(&mut self, dt: f64) {
        let (response, damping, _) = self.spring;
        let w = TAU / response;
        let (x0, v0) = (self.at - self.to, self.speed);
        let e = (-damping * w * dt).exp();
        let (x, v) = if damping < 1.0 {
            let wd = w * (1.0 - damping * damping).sqrt();
            let b = (v0 + damping * w * x0) / wd;
            let (sin, cos) = (wd * dt).sin_cos();
            (
                e * (x0 * cos + b * sin),
                e * ((b * wd - damping * w * x0) * cos - (x0 * wd + damping * w * b) * sin),
            )
        } else {
            let b = v0 + w * x0;
            (e * (x0 + b * dt), e * (v0 - w * b * dt))
        };
        self.at = self.to + x;
        self.speed = v;
    }

    /// Whether it is still to be seen moving, to `least`; at rest it is
    /// exactly where it was sent.
    pub fn moving(&mut self, least: f64) -> bool {
        if (self.at - self.to).abs() < least && self.speed.abs() < least * 10.0 {
            self.at = self.to;
            self.speed = 0.0;
            return false;
        }
        true
    }
}

/// Which lens: how it springs, and how much its glass bends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A switch's knob or a slider's thumb: it bounces.
    Knob,
    /// A segment's or a tab's: wider, and it does not.
    Choice,
}

/// A lens at rest and lifted, in CSS pixels: the face it lifts from, how
/// round that is, and how large it grows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sizes {
    pub kind: Kind,
    pub rest: (f64, f64),
    pub radius: f64,
    pub lifted: (f64, f64),
}

impl Sizes {
    /// A knob's or a thumb's, `w` by `h`: half as large again.
    pub fn knob(w: f64, h: f64) -> Sizes {
        Sizes {
            kind: Kind::Knob,
            rest: (w, h),
            radius: w.min(h) / 2.0,
            lifted: (w * 1.55, h * 1.55),
        }
    }

    /// A segment's or a tab's: past its edges by `by` in all.
    pub fn choice(w: f64, h: f64, radius: f64, by: (f64, f64)) -> Sizes {
        Sizes {
            kind: Kind::Choice,
            rest: (w, h),
            radius,
            lifted: (w + by.0, h + by.1),
        }
    }
}

/// The lens of one control: where it is and how it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Model {
    sizes: Sizes,
    /// Its middle, along the control.
    x: Sprung,
    w: Sprung,
    h: Sprung,
    /// 0 is the control's own face, and 1 clear glass.
    lift: Sprung,
    /// How it is stretched by its speeding up and slowing down.
    long: Sprung,
    tall: Sprung,
    /// How fast it is going, and gaining, smoothed over a few frames.
    pace: f64,
    gain: f64,
    up: bool,
    /// Seconds since it was lifted.
    since: f64,
    /// Let go, and to come down once it has been seen and is nearly there.
    letting: bool,
}

/// What of the lens is drawn: its box about its middle, how round it is, and
/// how far it has lifted.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    x: f64,
    w: f64,
    h: f64,
    radius: f64,
    lift: f64,
    kind: Kind,
}

impl Model {
    fn resting(x: f64, sizes: Sizes) -> Model {
        Model {
            sizes,
            x: Sprung::resting(x),
            w: Sprung::resting(sizes.rest.0),
            h: Sprung::resting(sizes.rest.1),
            lift: Sprung::resting(0.0),
            long: Sprung::resting(1.0),
            tall: Sprung::resting(1.0),
            pace: 0.0,
            gain: 0.0,
            up: false,
            since: 0.0,
            letting: false,
        }
    }

    /// The spring its size is on, going up or coming down.
    fn swell(&self, up: bool) -> Spring {
        match (self.sizes.kind, up) {
            (Kind::Knob, true) => (0.27, 0.625, 0.032),
            (Kind::Knob, false) => (0.5, 0.7, 0.016),
            (Kind::Choice, _) => (0.25, 1.0, 0.0),
        }
    }

    fn sized(&mut self) {
        let (w, h) = if self.up {
            self.sizes.lifted
        } else {
            self.sizes.rest
        };
        let spring = self.swell(self.up);
        self.w.send(w, spring);
        self.h.send(h, spring);
    }

    fn raise(&mut self) {
        self.letting = false;
        if self.up {
            return;
        }
        self.up = true;
        self.since = 0.0;
        self.lift.send(1.0, self.swell(true));
        self.sized();
    }

    fn lower(&mut self) {
        self.letting = self.up;
    }

    /// `dt` seconds on; whether anything is still to move.
    fn advance(&mut self, dt: f64) -> bool {
        let dt = dt.clamp(0.0, LONGEST);
        if dt == 0.0 {
            return true;
        }
        self.since += dt;
        if self.letting && self.since >= HANG && (self.x.at - self.x.to).abs() < NEAR {
            self.letting = false;
            self.up = false;
            self.lift.send(0.0, (0.4, 1.0, 0.0));
            self.sized();
        }
        for s in [&mut self.x, &mut self.w, &mut self.h, &mut self.lift] {
            s.advance(dt);
        }
        self.flex(dt);
        let mut moving = self.letting;
        for (s, least) in [
            (&mut self.x, 0.05),
            (&mut self.w, 0.05),
            (&mut self.h, 0.05),
            (&mut self.lift, 0.002),
            (&mut self.long, 0.001),
            (&mut self.tall, 0.001),
        ] {
            moving |= s.moving(least);
        }
        moving
    }

    /// Longer and lower as it gains speed, shorter and taller as it loses it:
    /// a small lens by a tenth at most, one the size of a tab by more, and
    /// more stiffly.
    fn flex(&mut self, dt: f64) {
        let (w, h) = if self.up {
            self.sizes.lifted
        } else {
            self.sizes.rest
        };
        let t = ((w.min(h) - 37.0) / 33.0).clamp(0.0, 1.0);
        let mix = |a: f64, b: f64| a + (b - a) * t;
        let pace = self.x.speed.abs();
        let share = 1.0 - (-dt / 0.03).exp();
        let smooth = self.pace + (pace - self.pace) * share;
        self.gain += ((smooth - self.pace) / dt - self.gain) * share;
        self.pace = smooth;
        let push = if self.up {
            self.gain / mix(2000.0, 2500.0)
        } else {
            0.0
        };
        let give = mix(10.0, 100.0);
        let (least, most) = (mix(0.9, 0.75), mix(1.1, 1.15));
        let bounds = |side: f64| {
            let side = side.max(1.0);
            (least.max(1.0 - give / side), most.min(1.0 + give / side))
        };
        let (x, y) = (bounds(w), bounds(h));
        let spring = (mix(0.444, 0.5), mix(0.56, 0.9), 0.0);
        self.long
            .send(soft(1.0 + push * (x.1 - 1.0), x.0, x.1), spring);
        self.tall
            .send(soft(1.0 + push * (y.0 - 1.0), y.0, y.1), spring);
        self.long.advance(dt);
        self.tall.advance(dt);
    }

    fn drawn(&self) -> Drawn {
        let w = (self.w.at * self.long.at).max(0.0);
        let h = (self.h.at * self.tall.at).max(0.0);
        let lift = self.lift.at.clamp(0.0, 1.0);
        let round = w.min(h) / 2.0;
        Drawn {
            x: self.x.at,
            w,
            h,
            radius: (self.sizes.radius + (round - self.sizes.radius) * lift).min(round),
            lift,
            kind: self.sizes.kind,
        }
    }
}

/// `v` between two bounds, giving a little past either.
fn soft(v: f64, lower: f64, upper: f64) -> f64 {
    let tail = (upper - lower) / 3.0;
    if tail <= 0.0 {
        lower
    } else if v < lower {
        lower + tail * (0.55 * (v - lower) / tail).tanh()
    } else if v > upper {
        upper + tail * (0.55 * (v - upper) / tail).tanh()
    } else {
        v
    }
}

/// Where a knob pulled to `x` is, between `least` and `most`: past either it
/// gives, by 12 pixels at the very most.
pub(crate) fn pulled(x: f64, least: f64, most: f64) -> f64 {
    let kept = x.clamp(least, most);
    let past = x - kept;
    kept + past.signum() * 12.0 * (1.0 - 1.0 / (past.abs() / 12.0 * 0.55 + 1.0))
}

impl Drawn {
    /// Its box, about its middle and the middle of the control's height. The
    /// box laid out is a whole number of pixels, and a transform moves it and
    /// makes up the rest: Blitz lays out to whole pixels, each edge by
    /// itself, so a lens placed by `left` and `width` would go in steps and
    /// tremble as it slowed. An even number, for its middle to be one too.
    fn place(&self) -> String {
        let whole = |side: f64| ((side / 2.0).round() * 2.0).max(2.0);
        let (w, h) = (whole(self.w), whole(self.h));
        format!(
            "width: {w}px; height: {h}px; margin-top: {}px; border-radius: {:.2}px; \
             transform: translateX({:.3}px) scale({:.5}, {:.5});",
            -h / 2.0,
            self.radius,
            self.x - w / 2.0,
            self.w / w,
            self.h / h,
        )
    }

    /// Its outline as an SVG path, in a box `w` by `h` of the control whose
    /// left edge is at `left` and whose top is `top` down the control's
    /// height; or, `without`, the rest of that box. `None` where the lens is
    /// clear of the box.
    fn outline(&self, (left, w, h): (f64, f64, f64), top: f64, without: bool) -> Option<String> {
        let (x0, x1) = (self.x - self.w / 2.0 - left, self.x + self.w / 2.0 - left);
        if x1 <= -SPILL || x0 >= w + SPILL {
            return None;
        }
        let (y0, y1) = ((h - self.h) / 2.0 - top, (h + self.h) / 2.0 - top);
        let r = self.radius.min(self.w / 2.0).min(self.h / 2.0);
        // Round one way, and the box the other, so that the lens is a hole
        // in it by either rule for filling a path. Its corners are curves
        // that pass for arcs, their handles `k` short of the corner.
        let k = r * (1.0 - 0.5523);
        let (l, t, e, b) = (x0 + r, y0 + r, x1 - r, y1 - r);
        let (lk, tk, ek, bk) = (x0 + k, y0 + k, x1 - k, y1 - k);
        let round = format!(
            "M{l:.2} {y0:.2}C{lk:.2} {y0:.2} {x0:.2} {tk:.2} {x0:.2} {t:.2}\
             V{b:.2}C{x0:.2} {bk:.2} {lk:.2} {y1:.2} {l:.2} {y1:.2}\
             H{e:.2}C{ek:.2} {y1:.2} {x1:.2} {bk:.2} {x1:.2} {b:.2}\
             V{t:.2}C{x1:.2} {tk:.2} {ek:.2} {y0:.2} {e:.2} {y0:.2}Z",
        );
        Some(if without {
            format!(
                "M{0:.2} {0:.2}H{1:.2}V{2:.2}H{0:.2}Z{round}",
                -SPILL,
                w + SPILL,
                h + SPILL
            )
        } else {
            round
        })
    }

    /// Its glass, clearer and stronger the further it has lifted: one of the
    /// materials Blitz draws, whose bend, bevel and light go with its height
    /// and its lift, and only the large one parting colours; and what a
    /// browser draws in place of that, which Blitz's material does not.
    fn glass(&self) -> String {
        let up = self.lift;
        let material = match self.kind {
            Kind::Knob => "slider",
            Kind::Choice => "control",
        };
        // A browser's: a bead with a little of its own light in it, lit at
        // the top left and opposite, in a dark hairline that shows it on
        // white. No backdrop filter: Safari leaves the layer of one that
        // moves this fast behind, as a ghost of the lens.
        format!(
            "--blitz-glass: {material} var(--unit-glass-scheme) {up:.3}; opacity: {:.3}; \
             background: linear-gradient(160deg, rgba(255, 255, 255, {:.3}), \
             rgba(255, 255, 255, {:.3}) 55%, rgba(255, 255, 255, {:.3})); \
             box-shadow: inset 1.5px 1.5px 1.5px -0.5px rgba(255, 255, 255, {:.3}), \
             inset -1.5px -1.5px 1.5px -0.5px rgba(255, 255, 255, {:.3}), \
             inset 0 0 6px rgba(255, 255, 255, {:.3}), \
             inset 0 -3px 6px -2px rgba(0, 0, 0, {:.3}), \
             0 0 0 0.75px rgba(0, 0, 0, {:.3}), \
             0 3px 8px rgba(0, 0, 0, {:.3});",
            // In over the first quarter of the lift, under a face still
            // nearly solid.
            (up * 4.0).min(1.0),
            0.34 * up,
            0.06 * up,
            0.2 * up,
            0.95 * up,
            0.8 * up,
            0.5 * up,
            0.12 * up,
            0.3 * up,
            0.16 * up,
        )
    }
}

/// The box of a lens that is down, and nothing drawn in it. Said and not left
/// out: dioxus-web keeps each property of an element's last style that its
/// next does not name, so an empty style there undoes nothing.
const DOWN: &str =
    "width: 1px; height: 1px; margin-top: 0; border-radius: 0; transform: none; opacity: 0;";

/// What else its glass has.
const CLEAR: &str = "--blitz-glass: none; background: none; box-shadow: none;";

/// One control's lens, for the control to lift, send and let go.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Lens {
    unit: Unit,
    model: Signal<Model>,
    lit: Signal<bool>,
    running: Signal<bool>,
    /// Which press this is, for one that lifts it after a wait.
    press: Signal<u64>,
}

pub(crate) fn use_lens() -> Lens {
    let unit = use_unit();
    Lens {
        unit,
        model: use_signal(|| Model::resting(0.0, Sizes::knob(0.0, 0.0))),
        lit: use_signal(|| false),
        running: use_signal(|| false),
        press: use_signal(|| 0),
    }
}

impl Lens {
    /// Whether this page has one: where floats are glass, things move, and
    /// the page is not a terminal's cells.
    pub fn on(&self) -> bool {
        let theme = self.unit.theme.peek();
        theme.shape.floats_glass()
            && theme.enter_ms(*self.unit.density.peek(), *self.unit.motion.peek()) > 0.0
            && !asks_for_less(*self.unit.motion.peek())
    }

    /// Whether it stands in for the control's own face, which is not drawn
    /// meanwhile.
    pub fn lit(&self) -> bool {
        *self.lit.read()
    }

    /// Lift it off the face at `x`; or, where it is still up or on its way
    /// down, from where it is.
    ///
    /// A press still waiting to lift it is done with: a drag got there first,
    /// and its lift would send the lens back.
    pub fn raise(mut self, x: f64, sizes: Sizes) {
        *self.press.write() += 1;
        if *self.lit.peek() {
            self.model.write().sizes = sizes;
        } else {
            self.model.set(Model::resting(x, sizes));
            self.lit.set(true);
        }
        self.model.write().raise();
        self.run();
    }

    /// As [`Lens::raise`], for a press: at once for a mouse's, and for a
    /// finger's once it has rested ([`REST`]).
    pub fn press(mut self, finger: bool, raise: impl FnOnce() + 'static) {
        *self.press.write() += 1;
        let this = *self.press.peek();
        match self.unit.sleep().filter(|_| finger) {
            None if finger => {}
            None => raise(),
            Some(sleep) => {
                spawn(async move {
                    sleep(REST).await;
                    if *self.press.peek() == this {
                        raise();
                    }
                });
            }
        }
    }

    /// Send its middle to `x`, dragged there or going of itself.
    pub fn send(mut self, x: f64, dragged: bool) {
        if !*self.lit.peek() {
            return;
        }
        let spring = match (self.model.peek().sizes.kind, dragged) {
            (Kind::Knob, true) => (0.2, 1.0, 0.0),
            (Kind::Knob, false) => (0.3, 1.0, 0.0),
            (Kind::Choice, true) => (0.2, 0.85, 0.0),
            (Kind::Choice, false) => (0.4, 0.85, 0.0),
        };
        self.model.write().x.send(x, spring);
        self.run();
    }

    /// Make it the size of another face, as it goes from one to the next.
    pub fn fit(mut self, sizes: Sizes) {
        if *self.lit.peek() && self.model.peek().sizes != sizes {
            let mut model = self.model.write();
            model.sizes = sizes;
            model.sized();
        }
    }

    /// The press is over: down, once it has been seen and is nearly there.
    pub fn lower(mut self) {
        *self.press.write() += 1;
        if *self.lit.peek() {
            self.model.write().lower();
            self.run();
        }
    }

    /// Where its middle is, as it moves.
    pub fn at(&self) -> f64 {
        self.model.read().x.at
    }

    fn run(self) {
        let lens = self;
        frames(self.unit, self.running, move |ms| {
            let (mut model, mut lit) = (lens.model, lens.lit);
            let moving = model.write().advance(ms / 1000.0);
            if !moving && !model.peek().up {
                lit.set(false);
            }
            moving
        });
    }
}

/// Whether a browser's reader has asked for less motion, where the page
/// leaves that to the system. Elsewhere the host says so itself.
pub(crate) fn asks_for_less(setting: crate::theme::MotionSetting) -> bool {
    #[cfg(target_arch = "wasm32")]
    if setting == crate::theme::MotionSetting::System {
        use wasm_bindgen::JsCast;
        let global = js_sys::global();
        return js_sys::Reflect::get(&global, &"matchMedia".into())
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
            .and_then(|f| {
                f.call1(&global, &"(prefers-reduced-motion: reduce)".into())
                    .ok()
            })
            .and_then(|m| js_sys::Reflect::get(&m, &"matches".into()).ok())
            .is_some_and(|m| m.is_truthy());
    }
    let _ = setting;
    false
}

/// The lens's solid face, behind the control's labels: `class` colours it.
#[component]
pub(crate) fn LensFace(lens: Lens, class: &'static str) -> Element {
    let style = lens.lit().then(|| {
        let d = lens.model.read().drawn();
        format!("{} opacity: {:.3};", d.place(), 1.0 - d.lift)
    });
    let lit = if style.is_some() { " lit" } else { "" };
    rsx! {
        div { class: "unit-lens-face {class}{lit}", "aria-hidden": "true",
              style: style.unwrap_or_else(|| DOWN.to_string()) }
    }
}

/// The lens's glass, over the control's labels.
#[component]
pub(crate) fn LensGlass(lens: Lens) -> Element {
    let style = lens.lit().then(|| {
        let d = lens.model.read().drawn();
        format!("{} {}", d.place(), d.glass())
    });
    let lit = if style.is_some() { " lit" } else { "" };
    rsx! {
        div { class: "unit-lens{lit}", "aria-hidden": "true",
              style: style.unwrap_or_else(|| format!("{DOWN} {CLEAR}")) }
    }
}

/// A label of a row of choices, and what the lens shows in its place: `copy`,
/// up to `grow` larger, inside the lens's outline, and the label itself
/// everywhere else. `at` is where the label's choice is in the row, once it
/// has been measured, and `top` how far down that box the label begins.
///
/// The box a press lands in is the choice's own and is never cut, as a
/// browser sends no press to what a clip has cut away.
#[component]
pub(crate) fn LensLabel(
    lens: Lens,
    at: Option<(f64, f64, f64)>,
    #[props(default)] top: f64,
    grow: f64,
    class: &'static str,
    copy: Element,
    children: Element,
) -> Element {
    let drawn = lens.lit().then(|| lens.model.read().drawn());
    let path = |top, without| {
        let d = drawn?.outline(at?, top, without)?;
        Some(format!("clip-path: path('{d}');"))
    };
    let (cut, kept) = (path(top, true), path(0.0, false));
    // Whole again by name, as [`DOWN`] is: left out, the hole would stay in the
    // label, and the chosen one's word be gone.
    let whole = || "clip-path: none;".to_string();
    let scale = 1.0 + grow * drawn.map_or(0.0, |d| d.lift);
    rsx! {
        span { class, style: cut.unwrap_or_else(whole), {children} }
        // Always there, and empty at rest: Blitz does not lay out an
        // absolutely positioned element that a later frame inserts.
        span { class: "unit-lens-copy", "aria-hidden": "true", style: kept.clone().unwrap_or_else(whole),
            if kept.is_some() {
                span { class, style: "transform: scale({scale:.4})", {copy} }
            }
        }
    }
}

/// While `on`, the window's pointer is the control's this is in, wherever it
/// goes: Blitz, unlike a browser, sends a finger's moves to whatever is under
/// it. Its events rise to the control as any child's do.
#[component]
pub(crate) fn DragField(on: bool) -> Element {
    rsx! {
        div { class: if on { "unit-drag-field on" } else { "unit-drag-field" }, "aria-hidden": "true" }
    }
}

/// Where a row of things is: the row's left edge and height, and each thing's
/// left edge, width and height.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Places {
    pub left: f64,
    pub each: Vec<(f64, f64, f64)>,
}

impl Places {
    /// The thing nearest `x`, in the window.
    pub fn at(&self, x: f64) -> Option<usize> {
        let x = x - self.left;
        let off = |&(left, w, _): &(f64, f64, f64)| (left - x).max(x - left - w).max(0.0);
        (0..self.each.len()).min_by(|&a, &b| off(&self.each[a]).total_cmp(&off(&self.each[b])))
    }

    /// The middle of thing `i`, along the row.
    pub fn middle(&self, i: usize) -> f64 {
        self.each.get(i).map_or(0.0, |&(left, w, _)| left + w / 2.0)
    }
}

/// The elements of a row, to be measured when it is pressed.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Row {
    root: Signal<Option<Rc<MountedData>>>,
    each: Signal<Vec<Option<Rc<MountedData>>>>,
}

pub(crate) fn use_row() -> Row {
    Row {
        root: use_signal(|| None),
        each: use_signal(Vec::new),
    }
}

impl Row {
    pub fn root(mut self, e: MountedEvent) {
        self.root.set(Some(e.data()));
    }

    pub fn mounted(mut self, i: usize, e: MountedEvent) {
        let mut each = self.each.write();
        if each.len() <= i {
            each.resize(i + 1, None);
        }
        each[i] = Some(e.data());
    }

    /// Where the first `n` are, now. In a task: Blitz is borrowed while it
    /// hands the page an event.
    pub async fn measure(self, n: usize) -> Option<Places> {
        let root = self.root.peek().clone()?;
        let left = root.get_client_rect().await.ok()?.origin.x;
        let mounted: Vec<_> = self.each.peek().iter().take(n).cloned().collect();
        let mut each = Vec::with_capacity(n);
        for m in mounted {
            let r = m?.get_client_rect().await.ok()?;
            each.push((r.origin.x - left, r.size.width, r.size.height));
        }
        (each.len() == n && n > 0).then_some(Places { left, each })
    }
}

/// How a row of choices takes its lens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fit {
    /// How far in from a choice's box its face is, across and down, in all.
    pub inset: (f64, f64),
    /// The face's corners; more than it has room for is a pill.
    pub radius: f64,
    /// How far past the face the lens grows, in all.
    pub by: (f64, f64),
    /// Pressed anywhere, the lens comes to the pointer and follows it, as a
    /// tab bar's does; otherwise only the chosen one is picked up, and it
    /// goes from choice to choice.
    pub anywhere: bool,
}

/// A press on a row of choices: a segmented control's or a tab bar's. Taps
/// are the control's own clicks; this adds the lens, and the choice dragged
/// from one to another.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Choosing {
    pub lens: Lens,
    pub row: Row,
    fit: Fit,
    places: Signal<Option<Places>>,
    /// Where it went down, and on which.
    from: Signal<Option<(f64, f64, Option<usize>)>>,
    dragging: Signal<bool>,
    /// The press became a drag, and the click that ends it chooses nothing.
    dragged: Signal<bool>,
    over: Signal<Option<usize>>,
}

pub(crate) fn use_choosing(fit: Fit) -> Choosing {
    let mut c = Choosing {
        lens: use_lens(),
        row: use_row(),
        fit,
        places: use_signal(|| None),
        from: use_signal(|| None),
        dragging: use_signal(|| false),
        dragged: use_signal(|| false),
        over: use_signal(|| None),
    };
    c.fit = fit;
    c
}

impl Choosing {
    /// Which is drawn as chosen: the one the lens has been dragged to, until
    /// it is let go.
    pub fn shown(&self, selected: Option<usize>) -> Option<usize> {
        (*self.over.read()).or(selected)
    }

    pub fn dragging(&self) -> bool {
        *self.dragging.read()
    }

    /// A finger's move: a drag under way keeps the page from scrolling.
    pub fn touched(&self, e: &TouchEvent) {
        hold_page(*self.dragging.peek(), e);
    }

    /// Where choice `i` is in the row, as last measured.
    pub fn place(&self, i: usize) -> Option<(f64, f64, f64)> {
        self.places.read().as_ref()?.each.get(i).copied()
    }

    fn sizes(&self, places: &Places, i: usize) -> Sizes {
        let (_, w, h) = places.each[i.min(places.each.len() - 1)];
        let (w, h) = (
            (w - self.fit.inset.0).max(0.0),
            (h - self.fit.inset.1).max(0.0),
        );
        Sizes::choice(w, h, self.fit.radius.min(w.min(h) / 2.0), self.fit.by)
    }

    pub fn down(mut self, e: &PointerEvent, n: usize, selected: Option<usize>) {
        self.dragged.set(false);
        if !self.lens.on() || !primary(e) {
            return;
        }
        let at = e.client_coordinates();
        let finger = e.pointer_type() == "touch";
        self.from.set(Some((at.x, at.y, None)));
        spawn(async move {
            let Some(places) = self.row.measure(n).await else {
                return;
            };
            let on = places.at(at.x);
            self.places.set(Some(places));
            if self.from.peek().is_none() {
                return;
            }
            self.from.set(Some((at.x, at.y, on)));
            let (Some(on), Some(selected)) = (on, selected) else {
                return;
            };
            if self.fit.anywhere || on == selected {
                self.lens.press(finger, move || self.lift(selected, on));
            }
        });
    }

    /// Up off choice `a`, and on to `b`.
    fn lift(self, a: usize, b: usize) {
        let Some(places) = self.places.peek().clone() else {
            return;
        };
        self.lens.raise(places.middle(a), self.sizes(&places, a));
        self.go(&places, b, false);
    }

    fn go(self, places: &Places, i: usize, dragged: bool) {
        self.lens.fit(self.sizes(places, i));
        self.lens.send(places.middle(i), dragged);
    }

    pub fn moved(mut self, e: &PointerEvent, selected: Option<usize>, pick: impl FnOnce(usize)) {
        let Some((x0, y0, Some(on))) = *self.from.peek() else {
            return;
        };
        if e.held_buttons().is_empty() {
            return self.up(selected, pick);
        }
        let at = e.client_coordinates();
        let (dx, dy) = (at.x - x0, at.y - y0);
        let (Some(places), Some(selected)) = (self.places.peek().clone(), selected) else {
            return;
        };
        if !*self.dragging.peek() {
            let taken = self.fit.anywhere || on == selected;
            if !taken || dx.abs() < SLOP || dx.abs() < dy.abs() {
                return;
            }
            self.dragging.set(true);
            self.dragged.set(true);
            self.lift(selected, on);
        }
        let Some(over) = places.at(at.x) else {
            return;
        };
        if *self.over.peek() != Some(over) {
            self.over.set(Some(over));
        }
        if self.fit.anywhere {
            // As far from the pointer as it was when it was taken up.
            let last = places.middle(places.each.len() - 1);
            let x = (places.middle(on) + dx).clamp(places.middle(0), last);
            self.lens.fit(self.sizes(&places, over));
            self.lens.send(x, true);
        } else {
            self.go(&places, over, true);
        }
    }

    /// The pointer lifted: a choice dragged somewhere is `pick`ed.
    pub fn up(mut self, selected: Option<usize>, pick: impl FnOnce(usize)) {
        let (dragging, over) = (*self.dragging.peek(), *self.over.peek());
        self.over();
        if let (true, Some(over)) = (dragging, over) {
            if let Some(places) = self.places.peek().clone() {
                self.go(&places, over, false);
            }
            if Some(over) != selected {
                pick(over);
            }
        }
        self.lens.lower();
    }

    /// The press came to nothing: the lens goes back.
    pub fn cancel(mut self, selected: Option<usize>) {
        if self.from.peek().is_none() {
            return;
        }
        self.over();
        if let (Some(places), Some(i)) = (self.places.peek().clone(), selected) {
            self.go(&places, i, false);
        }
        self.lens.lower();
    }

    fn over(&mut self) {
        self.from.set(None);
        if *self.dragging.peek() {
            self.dragging.set(false);
        }
        if self.over.peek().is_some() {
            self.over.set(None);
        }
    }

    /// Choice `i` was clicked: whether it is to be chosen, which it is not
    /// by the click that ends a drag. The lens goes there from `selected`.
    pub fn clicked(mut self, i: usize, selected: Option<usize>) -> bool {
        if *self.dragged.peek() {
            self.dragged.set(false);
            return false;
        }
        if let Some(from) = selected.filter(|_| self.lens.on()) {
            self.lift(from, i);
            self.lens.lower();
        }
        true
    }
}

/// Keep the page still under a finger that is `dragging` a control. The
/// control's `touch-action` lets the page scroll up and down until a drag
/// begins, and iOS Safari goes on letting it for the whole of the touch,
/// unless its moves are cancelled from the first of the drag.
pub(crate) fn hold_page(dragging: bool, e: &TouchEvent) {
    if dragging {
        e.prevent_default();
    }
}

/// Whether a press is the first button's, or a finger's.
pub(crate) fn primary(e: &PointerEvent) -> bool {
    use dioxus::html::input_data::MouseButton;
    e.trigger_button().is_none_or(|b| b == MouseButton::Primary)
}

impl Unit {
    /// The theme's sizes at the page's density.
    pub(crate) fn metrics(&self) -> crate::theme::Metrics {
        self.theme.peek().metrics(*self.density.peek()).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 1.0 / 60.0;

    fn settle(m: &mut Model) -> usize {
        (0..1000)
            .find(|_| !m.advance(FRAME))
            .expect("it comes to rest")
    }

    #[test]
    fn a_spring_goes_the_same_way_however_the_time_is_cut() {
        for damping in [0.6, 1.0] {
            let mut one = Sprung::resting(0.0);
            one.send(100.0, (0.4, damping, 0.0));
            let mut many = one;
            one.advance(0.1);
            for _ in 0..10 {
                many.advance(0.01);
            }
            assert!((one.at - many.at).abs() < 1e-9 && (one.speed - many.speed).abs() < 1e-6);
        }
    }

    #[test]
    fn sent_elsewhere_part_way_it_keeps_its_speed() {
        let mut s = Sprung::resting(0.0);
        s.send(100.0, (0.4, 1.0, 0.0));
        s.advance(0.1);
        let speed = s.speed;
        assert!(speed > 100.0);
        s.send(0.0, (0.4, 1.0, 0.0));
        assert_eq!(s.speed, speed);
        let turned = s.at;
        s.advance(0.01);
        assert!(s.at > turned, "it carries on before it turns back");
    }

    /// A tap's lens is up long enough to be seen, and comes back to the very
    /// face it left.
    #[test]
    fn a_tap_lifts_it_and_it_settles_into_its_face() {
        let sizes = Sizes::knob(37.0, 24.0);
        let mut m = Model::resting(20.5, sizes);
        m.raise();
        m.lower();
        for _ in 0..12 {
            assert!(m.advance(FRAME));
        }
        assert!(m.up && m.drawn().w > 50.0 && m.drawn().lift > 0.9);
        settle(&mut m);
        let d = m.drawn();
        assert!(!m.up);
        assert_eq!((d.x, d.w, d.h, d.lift), (20.5, 37.0, 24.0, 0.0));
        assert_eq!(d.radius, 12.0);
    }

    #[test]
    fn held_it_stays_up_and_let_go_far_away_it_comes_down_as_it_arrives() {
        let mut m = Model::resting(0.0, Sizes::choice(80.0, 40.0, 8.0, (24.0, 16.0)));
        m.raise();
        settle(&mut m);
        assert!(m.up);
        m.x.send(300.0, (0.4, 0.85, 0.0));
        m.lower();
        while m.up {
            assert!(m.advance(FRAME));
        }
        assert!((m.x.at - 300.0).abs() < NEAR + 5.0, "{}", m.x.at);
    }

    #[test]
    fn it_is_longer_as_it_sets_off_and_shorter_as_it_stops() {
        let mut m = Model::resting(0.0, Sizes::knob(37.0, 24.0));
        m.raise();
        settle(&mut m);
        m.x.send(200.0, (0.3, 1.0, 0.0));
        let (mut least, mut most) = (1.0_f64, 1.0_f64);
        while m.advance(FRAME) {
            least = least.min(m.long.at);
            most = most.max(m.long.at);
        }
        assert!(most > 1.03 && least < 0.97, "{least} to {most}");
        assert!(most < 1.25 && least > 0.75, "{least} to {most}");
    }

    /// What is laid out is whole pixels, and what is drawn is exact.
    #[test]
    fn its_box_is_whole_pixels_and_its_place_is_not_rounded() {
        let mut d = Model::resting(40.3, Sizes::knob(37.4, 24.0)).drawn();
        d.h = 25.5;
        let style = d.place();
        assert!(
            style.starts_with("width: 38px; height: 26px; margin-top: -13px;"),
            "{style}"
        );
        assert!(
            style.contains("translateX(21.300px) scale(0.98421, 0.98077)"),
            "{style}"
        );
    }

    #[test]
    fn its_outline_is_a_hole_in_a_labels_box_and_nothing_away_from_it() {
        let d = Model::resting(40.0, Sizes::knob(20.0, 20.0)).drawn();
        let (near, far) = ((25.0, 30.0, 40.0), (100.0, 30.0, 40.0));
        let kept = d.outline(near, 0.0, false).unwrap();
        // From 30 to 50 along the row, and 10 to 30 down it.
        assert!(kept.starts_with("M15.00 10.00C"), "{kept}");
        assert!(d.outline(near, 0.0, true).unwrap().ends_with(&kept));
        // The label begins 2 pixels down its box.
        assert!(
            d.outline(near, 2.0, false)
                .unwrap()
                .starts_with("M15.00 8.00C")
        );
        assert_eq!(d.outline(far, 0.0, true), None);
    }

    #[test]
    fn a_knob_gives_a_little_past_its_ends() {
        assert_eq!(pulled(30.0, 20.0, 40.0), 30.0);
        let past = pulled(60.0, 20.0, 40.0);
        assert!(past > 42.0 && past < 52.0);
        assert!(pulled(-1e6, 20.0, 40.0) > 8.0 - 1e-9);
    }

    #[test]
    fn the_nearest_of_a_row_is_found_past_its_ends_too() {
        let p = Places {
            left: 100.0,
            each: vec![(2.0, 40.0, 30.0), (44.0, 60.0, 30.0)],
        };
        assert_eq!(p.at(0.0), Some(0));
        assert_eq!(p.at(141.0), Some(0));
        assert_eq!(p.at(150.0), Some(1));
        assert_eq!(p.at(999.0), Some(1));
        assert_eq!(p.middle(1), 74.0);
        assert_eq!(Places::default().at(1.0), None);
    }
}

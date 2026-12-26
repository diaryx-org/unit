//! Scrolling and zooming, as a model a view keeps and draws itself from.
//!
//! A scroll view that wraps its content and moves it does not fit every
//! view: an editor draws only the rows in its viewport, and so has to know
//! where the viewport is to know what to draw. So unit's scrolling is the
//! part every view shares, and no element: a [`Scroll`] holds where the
//! viewport is over the content and how far the content is zoomed, and
//! answers the wheel, a pinch, a move to keep a box in view, and the
//! bounds; [`Glide`] and [`Tracker`] carry a finger's throw on after it lets
//! go, as a phone's scroll view does. A view reads the offset and the zoom
//! and places what it draws by them.
//!
//! Distances are CSS pixels. A content box is given at zoom 1, and the
//! offset is in the zoomed content: the content's point `(x, y)` is drawn at
//! `(x · zoom − offset.x, y · zoom − offset.y)` in the viewport. Times are
//! milliseconds from any start the caller keeps, so that the model reads no
//! clock and works the same in a browser.
//!
//! A wheel's delta is Blitz's (winit's) convention: positive moves toward
//! the top and the left.
//!
//! A view that takes the wheel cancels its event (`prevent_default`), or the
//! renderer scrolls whatever round the view scrolls as well, the page
//! itself among them: a browser and Blitz both skip their own scrolling
//! for a wheel event a handler cancelled.
//!
//! A view that carries a throw on reads the time with [`now`] and moves its
//! [`Glide`] a frame at a time with [`frames`].
//!
//! A trackpad's fingers move a view as a finger on it does, past either end
//! and back: [`Wheel`] says what each wheel event does to it, from whose
//! doing the event is ([`hand`]).
//!
//! [`ScrollBar`](crate::ScrollBar) draws a scroll's bar along either axis
//! from the same model: [`Scroll::thumb`] is where its thumb is, and
//! [`Scroll::offset_at`] the offset a thumb dragged somewhere stands for.

use std::collections::VecDeque;

use dioxus::html::WheelData;
use dioxus::html::geometry::WheelDelta;

use crate::Axis;

/// The shortest a scroll bar's thumb is drawn, in CSS pixels, however long
/// the content.
pub const SHORTEST_THUMB: f64 = 24.0;

/// One line of a wheel that counts in lines, in CSS pixels.
pub const LINE: f64 = 20.0;

/// How far a wheel or a pinch goes to double the zoom, in CSS pixels of
/// its delta.
const PER_DOUBLING: f64 = 140.0;

/// A wheel's delta, in CSS pixels: as it came, a line [`LINE`] tall, or a
/// page `page` tall.
///
/// In Blitz's convention whatever the renderer: positive toward the top and
/// the left. A browser's (the DOM's `deltaY`, which dioxus-web passes on as
/// it is) runs the other way, and is turned round: where the browser draws
/// the page, not where Blitz draws it in a browser's canvas, whose wheel
/// winit has turned round already.
pub fn wheel_delta(delta: WheelDelta, page: f64) -> (f64, f64) {
    let (x, y) = match delta {
        WheelDelta::Pixels(v) => (v.x, v.y),
        WheelDelta::Lines(v) => (v.x * LINE, v.y * LINE),
        WheelDelta::Pages(v) => (v.x * page, v.y * page),
    };
    if browser_draws() { (-x, -y) } else { (x, y) }
}

/// Whether the browser itself lays out and draws the page (dioxus-web), so
/// that an event carries the DOM's own numbers: unit's root is then an
/// element of the browser's document. In a canvas Blitz draws, the document
/// holds the canvas and nothing of unit's.
#[cfg(target_arch = "wasm32")]
fn browser_draws() -> bool {
    use wasm_bindgen::JsCast;
    thread_local! {
        // Asked once it is wanted, which is after the root is drawn.
        static DRAWS: std::cell::OnceCell<bool> = const { std::cell::OnceCell::new() };
    }
    DRAWS.with(|draws| {
        *draws.get_or_init(|| {
            let document = js_sys::Reflect::get(&js_sys::global(), &"document".into()).ok();
            document
                .as_ref()
                .and_then(|d| js_sys::Reflect::get(d, &"querySelector".into()).ok())
                .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
                .zip(document.as_ref())
                .and_then(|(find, d)| find.call1(d, &".unit-root".into()).ok())
                .is_some_and(|found| found.is_object())
        })
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn browser_draws() -> bool {
    false
}

/// How much a wheel turned `dy` CSS pixels zooms in (or, negative, out): a
/// factor to multiply the zoom by.
pub fn zoom_factor(dy: f64) -> f64 {
    (dy / PER_DOUBLING).exp2()
}

/// Where a viewport is over its content, and how far the content is zoomed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scroll {
    /// The viewport's top left, in the zoomed content.
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
    /// The viewport's size.
    pub view: (f64, f64),
    /// The content's size at zoom 1.
    pub content: (f64, f64),
    /// How far past the content's end the viewport may go, zoomed: room
    /// under the last line, as an editor leaves it.
    pub slack: f64,
    /// The least and the most the content may be zoomed.
    pub zooms: (f64, f64),
}

impl Default for Scroll {
    fn default() -> Self {
        Scroll {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
            view: (0.0, 0.0),
            content: (0.0, 0.0),
            slack: 0.0,
            zooms: (1.0, 1.0),
        }
    }
}

impl Scroll {
    /// A viewport `view` at the top of `content`, unzoomed, which does not
    /// zoom.
    pub fn new(view: (f64, f64), content: (f64, f64)) -> Self {
        Scroll {
            view,
            content,
            ..Scroll::default()
        }
    }

    /// The same, zoomable between `least` and `most`.
    pub fn zoomable(mut self, least: f64, most: f64) -> Self {
        self.zooms = (least, most);
        self
    }

    /// The content's size as zoomed.
    pub fn zoomed(&self) -> (f64, f64) {
        (self.content.0 * self.zoom, self.content.1 * self.zoom)
    }

    /// The offsets the viewport may go between, across and down. Content
    /// narrower than the viewport sits in its middle: both ends are the
    /// offset that centres it.
    pub fn range(&self) -> ((f64, f64), (f64, f64)) {
        let (w, h) = self.zoomed();
        let across = if w < self.view.0 {
            let mid = -(self.view.0 - w) / 2.0;
            (mid, mid)
        } else {
            (0.0, w - self.view.0)
        };
        let down = (0.0, (h + self.slack - self.view.1).max(0.0));
        (across, down)
    }

    /// The offset kept within [`Self::range`].
    pub fn clamp(&mut self) {
        let ((x0, x1), (y0, y1)) = self.range();
        self.x = self.x.clamp(x0, x1);
        self.y = self.y.clamp(y0, y1);
    }

    /// Move by a wheel's delta (see [`wheel_delta`]): positive toward the
    /// top and the left. Whether the viewport moved.
    pub fn wheel(&mut self, dx: f64, dy: f64) -> bool {
        let before = (self.x, self.y);
        self.x -= dx;
        self.y -= dy;
        self.clamp();
        (self.x, self.y) != before
    }

    /// Zoom by `factor`, keeping the content under the viewport's point
    /// (`px`, `py`) where it is. Whether the zoom changed.
    pub fn zoom_at(&mut self, factor: f64, px: f64, py: f64) -> bool {
        self.zoom_to(self.zoom * factor, px, py)
    }

    /// Zoom to `zoom`, kept within [`Self::zooms`], keeping the content under
    /// the viewport's point (`px`, `py`) where it is.
    pub fn zoom_to(&mut self, zoom: f64, px: f64, py: f64) -> bool {
        let zoom = zoom.clamp(self.zooms.0, self.zooms.1);
        if zoom == self.zoom {
            return false;
        }
        let (cx, cy) = self.to_content(px, py);
        self.zoom = zoom;
        self.x = cx * zoom - px;
        self.y = cy * zoom - py;
        self.clamp();
        true
    }

    /// The content's point (at zoom 1) under the viewport's (`px`, `py`).
    pub fn to_content(&self, px: f64, py: f64) -> (f64, f64) {
        ((px + self.x) / self.zoom, (py + self.y) / self.zoom)
    }

    /// Where the content's point (`x`, `y`) (at zoom 1) is in the viewport.
    pub fn to_view(&self, x: f64, y: f64) -> (f64, f64) {
        (x * self.zoom - self.x, y * self.zoom - self.y)
    }

    /// The offset along `axis`, the least and the most it may be, the
    /// viewport's length and the content's (its room past the end
    /// counted).
    fn along(&self, axis: Axis) -> (f64, (f64, f64), f64, f64) {
        let (across, down) = self.range();
        let (w, h) = self.zoomed();
        match axis {
            Axis::Vertical => (self.y, down, self.view.1, h + self.slack),
            Axis::Horizontal => (self.x, across, self.view.0, w),
        }
    }

    /// Where a scroll bar's thumb is along `axis`: its start and length on a
    /// track as long as the viewport, or `None` when there is nothing to
    /// scroll that way.
    pub fn thumb(&self, axis: Axis) -> Option<(f64, f64)> {
        let (pos, (lo, hi), view, content) = self.along(axis);
        if hi - lo < 0.5 || view <= 0.0 {
            return None;
        }
        let len = (view * view / content.max(view)).clamp(SHORTEST_THUMB.min(view), view);
        let start = ((pos - lo) / (hi - lo)).clamp(0.0, 1.0) * (view - len);
        Some((start, len))
    }

    /// The offset along `axis` a thumb whose start is dragged to `start` on
    /// the track stands for.
    pub fn offset_at(&self, axis: Axis, start: f64) -> f64 {
        let (pos, (lo, hi), view, _) = self.along(axis);
        let Some((_, len)) = self.thumb(axis) else {
            return pos;
        };
        let room = (view - len).max(1.0);
        lo + (start / room).clamp(0.0, 1.0) * (hi - lo)
    }

    /// The offset along `axis` a screen on toward the end, or back toward
    /// the start: what a press on a scroll bar's track asks for.
    pub fn page(&self, axis: Axis, toward_end: bool) -> f64 {
        let (pos, (lo, hi), view, _) = self.along(axis);
        let step = (view - 2.0 * LINE).max(LINE);
        let to = if toward_end { pos + step } else { pos - step };
        to.clamp(lo, hi)
    }

    /// Move just far enough that the content's box (`x`, `y`, `w`, `h`) (at
    /// zoom 1) is in view, `margin` CSS pixels clear of the viewport's edges
    /// where there is room for that: as it is, if it is in view already.
    /// Whether the viewport moved.
    pub fn reveal(&mut self, (x, y, w, h): (f64, f64, f64, f64), margin: f64) -> bool {
        let before = (self.x, self.y);
        let z = self.zoom;
        let (x0, y0, x1, y1) = (x * z, y * z, (x + w) * z, (y + h) * z);
        let mx = margin.min((self.view.0 - (x1 - x0)).max(0.0) / 2.0);
        let my = margin.min((self.view.1 - (y1 - y0)).max(0.0) / 2.0);
        if y0 < self.y {
            self.y = y0 - my;
        } else if y1 > self.y + self.view.1 {
            self.y = y1 + my - self.view.1;
        }
        if x0 < self.x {
            self.x = x0 - mx;
        } else if x1 > self.x + self.view.0 {
            self.x = x1 + mx - self.view.0;
        }
        self.clamp();
        (self.x, self.y) != before
    }
}

// ── A throw ───────────────────────────────────────────────────────────────
//
// Scrolling as a phone's own scroll view does it: the finger's speed carried
// on when it lets go and slowing as UIKit's `UIScrollView` slows, a stretch
// past either end that gives less the further it is pulled, and a spring
// back to the end once the finger is gone.
//
// The numbers are UIKit's: a scroll view's normal deceleration rate is 0.998
// — the speed kept per millisecond — and its rubber band gives
// `(1 − 1 / (x·0.55 / d + 1))·d` for a pull of `x` past an end of a view `d`
// tall. The spring back is critically damped, so it settles without a
// wobble, in about a third of a second.
//
// Pure arithmetic over positions and milliseconds, so that a frame that comes
// late moves the page as far as an on-time one would have.

/// The speed kept per millisecond (`UIScrollView.DecelerationRate.normal`).
pub const DECELERATION: f64 = 0.998;

/// How stiff the rubber band is (UIKit's constant).
const RUBBER: f64 = 0.55;

/// How quickly the spring back settles, per millisecond: about a third of a
/// second from a full stretch.
pub(crate) const SPRING: f64 = 0.012;

/// Below this speed, in CSS pixels a millisecond, a glide has stopped.
pub(crate) const STOPPED: f64 = 0.01;

/// How far back the finger's speed is read from, in milliseconds: the last
/// stretch of the drag, as UIKit reads it.
const WINDOW: f64 = 80.0;

/// How long a finger can rest before it lets go and still throw the page:
/// held still longer than this, it lets go of a page that is not moving.
const REST: f64 = 50.0;

/// Where a page pulled to `raw` shows, for a view `d` tall that may go from
/// `min` to `max`: `raw` itself between them, and past either, the rubber
/// band's share of the pull.
pub fn rubber(raw: f64, min: f64, max: f64, d: f64) -> f64 {
    let give = |x: f64| (1.0 - 1.0 / (x * RUBBER / d.max(1.0) + 1.0)) * d.max(1.0);
    if raw < min {
        min - give(min - raw)
    } else if raw > max {
        max + give(raw - max)
    } else {
        raw
    }
}

/// A critically damped spring `dt` milliseconds on: from `x0` away from
/// where it rests, moving at `v0` a millisecond, where it is and how fast.
/// It settles in about a third of a second, without a wobble.
pub(crate) fn spring(x0: f64, v0: f64, dt: f64) -> (f64, f64) {
    let w = SPRING;
    let e = (-w * dt).exp();
    let x = (x0 + (v0 + w * x0) * dt) * e;
    let v = (v0 - w * dt * (v0 + w * x0)) * e;
    (x, v)
}

/// The pull that [`rubber`] shows as `shown`.
fn pulled(shown: f64, min: f64, max: f64, d: f64) -> f64 {
    let d = d.max(1.0);
    let take = |x: f64| (1.0 / (1.0 - (x / d).min(0.99)) - 1.0) * d / RUBBER;
    if shown < min {
        min - take(min - shown)
    } else if shown > max {
        max + take(shown - max)
    } else {
        shown
    }
}

// ── A trackpad ────────────────────────────────────────────────────────────

/// Whose doing a wheel event is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    /// A mouse wheel's notch, or a device that does not say.
    Notch,
    /// Fingers on a trackpad, moving the view.
    Fingers,
    /// The fingers lifted.
    Lifted,
    /// The momentum they left the view with, which the system carries on.
    Momentum,
}

/// Reads whose doing a wheel event is from the renderer's own event.
pub type ReadHand = fn(&WheelData) -> Hand;

static READ_HAND: std::sync::OnceLock<ReadHand> = std::sync::OnceLock::new();

/// Have [`hand`] ask `read`. The host does, once (`unit-native` does it for
/// Blitz): Dioxus's own wheel event says nothing of a trackpad's phases.
pub fn set_read_hand(read: ReadHand) {
    let _ = READ_HAND.set(read);
}

/// Whose doing the wheel event `e` is: a [`Hand::Notch`] where the renderer
/// does not say, as a browser does not.
pub fn hand(e: &WheelData) -> Hand {
    READ_HAND.get().map_or(Hand::Notch, |read| read(e))
}

/// What a wheel event does to a view, along one axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wheeled {
    /// Nothing: a view moving by itself carries on.
    Stay,
    /// The view goes here, and one moving by itself stops.
    To(f64),
    /// The view is let go of, and carries on by itself from where it is at
    /// this speed, in CSS pixels a millisecond: a [`Glide`]'s, which takes
    /// it past an end and back.
    Go(f64),
}

/// A view moved by a wheel or a trackpad, along one axis. Fingers pull it
/// past either end as one on a phone does ([`rubber`]), and it springs back
/// as they lift; momentum that reaches an end carries on past it and comes
/// back. A mouse's wheel stops at the end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wheel {
    /// When the last event came, in milliseconds.
    last: f64,
    /// The momentum under way has nothing more to do: it has thrown the view
    /// past an end, or follows fingers that let it go there.
    spent: bool,
}

impl Wheel {
    /// An event of `by` CSS pixels, positive toward the end, over a view `d`
    /// long that is at `at` and may go from `min` to `max`.
    pub fn turn(
        &mut self,
        hand: Hand,
        by: f64,
        at: f64,
        (min, max): (f64, f64),
        d: f64,
        now: f64,
    ) -> Wheeled {
        let since = (now - self.last).clamp(4.0, 50.0);
        self.last = now;
        let past = at < min || at > max;
        if matches!(hand, Hand::Notch | Hand::Fingers) {
            self.spent = false;
        }
        match hand {
            Hand::Notch | Hand::Fingers if by == 0.0 => Wheeled::Stay,
            // A view on its way back from past an end is not hurried.
            Hand::Notch if (at < min && by < 0.0) || (at > max && by > 0.0) => Wheeled::Stay,
            Hand::Notch => Wheeled::To((at + by).clamp(min, max)),
            Hand::Fingers => Wheeled::To(rubber(pulled(at, min, max, d) + by, min, max, d)),
            Hand::Lifted if past => {
                self.spent = true;
                Wheeled::Go(0.0)
            }
            Hand::Lifted => Wheeled::Stay,
            Hand::Momentum if self.spent || past || by == 0.0 => Wheeled::Stay,
            Hand::Momentum if at + by < min || at + by > max => {
                self.spent = true;
                Wheeled::Go(by / since)
            }
            Hand::Momentum => Wheeled::To(at + by),
        }
    }
}

pub use crate::components::viewer::frames;

/// Milliseconds from a start of its own: the time a [`Tracker`] is given
/// and a throw is timed by. The system's clock, or a browser's.
pub fn now() -> f64 {
    crate::components::viewer::now_ms().unwrap_or(0.0)
}

/// The finger's recent positions, for its speed when it lets go.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Tracker {
    samples: VecDeque<(f64, f64)>,
}

impl Tracker {
    /// Begin again: a finger went down.
    pub fn reset(&mut self) {
        self.samples.clear();
    }

    /// The finger is at `y` at `now`, in milliseconds.
    pub fn push(&mut self, now: f64, y: f64) {
        self.samples.push_back((now, y));
        while self.samples.front().is_some_and(|(t, _)| now - t > WINDOW) {
            self.samples.pop_front();
        }
    }

    /// The finger's speed as it lets go at `now`, in CSS pixels a
    /// millisecond: over the last stretch of the drag, or nothing if it had
    /// come to rest.
    pub fn velocity(&self, now: f64) -> f64 {
        let (Some(&(t0, y0)), Some(&(t1, y1))) = (self.samples.front(), self.samples.back()) else {
            return 0.0;
        };
        if now - t1 > REST {
            return 0.0;
        }
        let span = t1 - t0;
        if span < 1.0 {
            return 0.0;
        }
        (y1 - y0) / span
    }
}

/// A page moving on its own: gliding, slowing, and — past an end — sprung
/// back to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    /// Where the page is, and its speed in CSS pixels a millisecond.
    pub pos: f64,
    pub vel: f64,
    /// The ends it may rest between.
    pub min: f64,
    pub max: f64,
}

impl Glide {
    /// Move it on by `dt` milliseconds. Whether it is still moving.
    pub fn step(&mut self, dt: f64) -> bool {
        let dt = dt.clamp(0.0, 100.0);
        let edge = if self.pos < self.min {
            Some(self.min)
        } else if self.pos > self.max {
            Some(self.max)
        } else {
            None
        };
        match edge {
            // Between the ends: the speed decays exponentially, and the page
            // goes as far as that speed carries it over `dt`.
            None => {
                let k = DECELERATION.ln();
                let kept = DECELERATION.powf(dt);
                self.pos += self.vel * (kept - 1.0) / k;
                self.vel *= kept;
                if self.vel.abs() < STOPPED {
                    self.vel = 0.0;
                    self.pos = self.pos.clamp(self.min, self.max);
                    return false;
                }
                true
            }
            // Past one: a critically damped spring to it, which takes the
            // speed it came with and turns it round.
            Some(edge) => {
                let (x, v) = spring(self.pos - edge, self.vel, dt);
                self.pos = edge + x;
                self.vel = v;
                if x.abs() < 0.5 && v.abs() < STOPPED {
                    self.pos = edge;
                    self.vel = 0.0;
                    return false;
                }
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A view 100 × 100 over content 100 × 400.
    fn tall() -> Scroll {
        Scroll::new((100.0, 100.0), (100.0, 400.0))
    }

    #[test]
    fn a_wheel_turned_down_moves_toward_the_end_and_stops_there() {
        let mut s = tall();
        // Blitz's convention: a negative delta is a wheel turned down.
        assert!(s.wheel(0.0, -30.0));
        assert_eq!(s.y, 30.0);
        s.wheel(0.0, -1000.0);
        assert_eq!(s.y, 300.0);
        assert!(!s.wheel(0.0, -10.0), "at the end already");
        s.wheel(0.0, 1000.0);
        assert_eq!(s.y, 0.0);
    }

    #[test]
    fn fingers_on_a_trackpad_pull_past_the_end_and_a_wheel_does_not() {
        let turn = |w: &mut Wheel, hand, by, at| w.turn(hand, by, at, (0.0, 300.0), 100.0, 0.0);
        let mut w = Wheel::default();
        assert_eq!(turn(&mut w, Hand::Notch, 40.0, 290.0), Wheeled::To(300.0));
        // Two pulls go as far as one of both, and as far back.
        let Wheeled::To(once) = turn(&mut w, Hand::Fingers, 50.0, 300.0) else {
            panic!("fingers move it");
        };
        let Wheeled::To(half) = turn(&mut w, Hand::Fingers, 25.0, 300.0) else {
            panic!("fingers move it");
        };
        assert!(half > 305.0 && once > half && once - half < half - 300.0);
        let Wheeled::To(twice) = turn(&mut w, Hand::Fingers, 25.0, half) else {
            panic!("fingers move it");
        };
        assert!((twice - once).abs() < 1e-9);
        let Wheeled::To(back) = turn(&mut w, Hand::Fingers, -60.0, once) else {
            panic!("fingers move it");
        };
        assert!((back - 290.0).abs() < 1e-9);
        // Let go of there, it springs back, and what momentum follows is not
        // to pull it out again.
        assert_eq!(turn(&mut w, Hand::Lifted, 0.0, once), Wheeled::Go(0.0));
        assert_eq!(turn(&mut w, Hand::Momentum, 30.0, once), Wheeled::Stay);
        assert_eq!(turn(&mut w, Hand::Momentum, 30.0, 300.0), Wheeled::Stay);
    }

    #[test]
    fn momentum_that_reaches_an_end_goes_past_it_once() {
        let mut w = Wheel::default();
        let mut turn = |by, at, now| w.turn(Hand::Momentum, by, at, (0.0, 300.0), 100.0, now);
        assert_eq!(turn(-20.0, 50.0, 0.0), Wheeled::To(30.0));
        assert_eq!(turn(-20.0, 30.0, 10.0), Wheeled::To(10.0));
        assert_eq!(turn(-20.0, 10.0, 20.0), Wheeled::Go(-2.0));
        assert_eq!(turn(-20.0, 5.0, 30.0), Wheeled::Stay);
    }

    #[test]
    fn slack_lets_the_view_go_past_the_end() {
        let mut s = tall();
        s.slack = 50.0;
        s.wheel(0.0, -1000.0);
        assert_eq!(s.y, 350.0);
    }

    #[test]
    fn a_zoom_keeps_the_point_under_the_pointer() {
        let mut s = tall().zoomable(0.5, 4.0);
        s.wheel(0.0, -40.0);
        let under = s.to_content(30.0, 60.0);
        assert!(s.zoom_at(2.0, 30.0, 60.0));
        assert_eq!(s.zoom, 2.0);
        let (px, py) = s.to_view(under.0, under.1);
        assert!(
            (px - 30.0).abs() < 1e-9 && (py - 60.0).abs() < 1e-9,
            "{px}, {py}"
        );
        // Within its bounds, and no further.
        assert!(s.zoom_at(10.0, 0.0, 0.0));
        assert_eq!(s.zoom, 4.0);
        assert!(!s.zoom_at(2.0, 0.0, 0.0));
    }

    #[test]
    fn content_narrower_than_the_view_sits_in_its_middle() {
        let mut s = tall().zoomable(0.5, 4.0);
        s.zoom_to(0.5, 0.0, 0.0);
        s.clamp();
        assert_eq!(s.x, -25.0);
        // Zoomed in, it scrolls across.
        s.zoom_to(2.0, 0.0, 0.0);
        assert!(s.wheel(-500.0, 0.0));
        assert_eq!(s.x, 100.0);
    }

    #[test]
    fn a_box_out_of_view_is_brought_in_and_one_in_view_is_left() {
        let mut s = tall();
        assert!(!s.reveal((0.0, 40.0, 10.0, 10.0), 8.0));
        assert!(s.reveal((0.0, 250.0, 10.0, 10.0), 8.0));
        assert_eq!(s.y, 250.0 + 10.0 + 8.0 - 100.0);
        assert!(s.reveal((0.0, 20.0, 10.0, 10.0), 8.0));
        assert_eq!(s.y, 12.0);
    }

    /// The thumb is as long as the share of the content in view, and as far
    /// along the track as the view is along the content; dragged to a
    /// place, it stands for the offset that puts it there.
    #[test]
    fn the_thumb_stands_for_the_view() {
        let mut s = tall();
        assert_eq!(s.thumb(Axis::Vertical), Some((0.0, 25.0)));
        assert_eq!(s.thumb(Axis::Horizontal), None, "nothing to scroll across");
        s.wheel(0.0, -150.0);
        assert_eq!(s.thumb(Axis::Vertical), Some((37.5, 25.0)));
        assert_eq!(s.offset_at(Axis::Vertical, 75.0), 300.0);
        assert_eq!(s.offset_at(Axis::Vertical, 37.5), 150.0);
        assert_eq!(s.page(Axis::Vertical, true), 150.0 + 100.0 - 2.0 * LINE);
        assert_eq!(s.page(Axis::Vertical, false), 150.0 - (100.0 - 2.0 * LINE));
        // A very long content still has a thumb a hand can take.
        s.content.1 = 1.0e6;
        assert_eq!(s.thumb(Axis::Vertical).unwrap().1, SHORTEST_THUMB);
    }

    #[test]
    fn a_wheel_in_lines_or_pages_is_in_pixels() {
        use dioxus::html::geometry::{LinesVector, PagesVector, PixelsVector3D};
        assert_eq!(
            wheel_delta(
                WheelDelta::Pixels(PixelsVector3D::new(1.0, -3.0, 0.0)),
                500.0
            ),
            (1.0, -3.0)
        );
        assert_eq!(
            wheel_delta(WheelDelta::Lines(LinesVector::new(0.0, -2.0, 0.0)), 500.0),
            (0.0, -40.0)
        );
        assert_eq!(
            wheel_delta(WheelDelta::Pages(PagesVector::new(0.0, 1.0, 0.0)), 500.0),
            (0.0, 500.0)
        );
        assert_eq!(zoom_factor(PER_DOUBLING), 2.0);
        assert_eq!(zoom_factor(-PER_DOUBLING), 0.5);
    }

    fn run(mut g: Glide) -> (Glide, f64) {
        let mut t = 0.0;
        while g.step(8.0) {
            t += 8.0;
            assert!(t < 10_000.0, "a glide ends");
        }
        (g, t)
    }

    #[test]
    fn a_throw_travels_as_far_as_uikits() {
        // UIKit's distance for a throw at v: v·d / (1 − d), with d per ms.
        let v = 2.0;
        let (g, t) = run(Glide {
            pos: 0.0,
            vel: v,
            min: 0.0,
            max: 1e9,
        });
        let expected = v * DECELERATION / (1.0 - DECELERATION);
        assert!(
            (g.pos - expected).abs() < expected * 0.02,
            "{} vs {expected}",
            g.pos
        );
        assert!(t > 1000.0 && t < 4000.0, "about two seconds: {t}");
    }

    #[test]
    fn a_frame_late_goes_as_far_as_two_on_time() {
        let mut a = Glide {
            pos: 0.0,
            vel: 1.0,
            min: 0.0,
            max: 1e9,
        };
        let mut b = a;
        a.step(16.0);
        b.step(8.0);
        b.step(8.0);
        assert!((a.pos - b.pos).abs() < 1e-9);
    }

    #[test]
    fn a_throw_past_the_end_springs_back_to_it() {
        let (g, _) = run(Glide {
            pos: 990.0,
            vel: 3.0,
            min: 0.0,
            max: 1000.0,
        });
        assert_eq!(g.pos, 1000.0);
        let (g, _) = run(Glide {
            pos: -60.0,
            vel: 0.0,
            min: 0.0,
            max: 1000.0,
        });
        assert_eq!(g.pos, 0.0);
    }

    #[test]
    fn the_rubber_band_gives_less_the_further_it_is_pulled() {
        let d = 800.0;
        assert_eq!(rubber(400.0, 0.0, 1000.0, d), 400.0);
        let a = rubber(-100.0, 0.0, 1000.0, d);
        let b = rubber(-200.0, 0.0, 1000.0, d);
        assert!(a < 0.0 && a > -100.0);
        assert!(b < a && (b - a).abs() < 100.0);
        assert!(
            rubber(1e6, 0.0, 1000.0, d) < 1000.0 + d,
            "never past a view's height"
        );
    }

    #[test]
    fn a_finger_at_rest_throws_nothing() {
        let mut t = Tracker::default();
        t.push(0.0, 0.0);
        t.push(40.0, 80.0);
        assert_eq!(t.velocity(40.0), 2.0);
        assert_eq!(t.velocity(40.0 + REST + 1.0), 0.0);
    }
}

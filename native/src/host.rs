//! What a window's host tells unit, read here once for every app: the
//! window's size, its safe area, the soft keyboard over it, whether the
//! system is dark and asks for less motion; and what unit asks of a host,
//! a sleep, the window's frames and the system's menus.
//!
//! An app launched by dioxus-native mounts [`Host`] first under its
//! `UnitRoot`, and that is all. One that runs its own event loop calls
//! [`equip`] once for each page, and [`measure`]`(…).`[`tell`](Measured::tell)
//! when its window changes and whenever [`watch`] calls. [`use_measured`] is
//! those facts as a signal, for an app that lays itself out by them.
//!
//! | | Keyboard | Safe area | Dark | Less motion |
//! |---|---|---|---|---|
//! | iOS | UIKit's notifications | winit | `UIScreen`'s traits | UIKit |
//! | macOS | | winit | winit | `NSWorkspace` |
//! | a browser's canvas | `visualViewport` | winit | winit | the browser's media query |
//! | Android | the app ([`supply`]) | the app | the app | the app |
//! | Linux, Windows | | | winit | |

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use dioxus::prelude::*;
use dioxus_native::winit::event::WindowEvent;
use dioxus_native::winit::window::Window;
use dioxus_native::{BlitzWheelPhase, BlitzWheelSource, NativeWheelData};
use unit::scroll::Hand;
use unit::{Insets, Unit, use_unit};

/// A window's facts, in CSS pixels ([`measure`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Measured {
    pub width: f64,
    pub height: f64,
    pub safe: Insets,
    /// How far the soft keyboard covers the window from its bottom, the
    /// safe area under it included.
    pub keyboard: f64,
    /// Whether the system is dark, and whether it asks for less motion:
    /// `None` where it does not say.
    pub dark: Option<bool>,
    pub still: Option<bool>,
}

impl Measured {
    /// Tell `unit`, which draws again only for what has changed. Called in
    /// the page's runtime.
    pub fn tell(&self, unit: Unit) {
        unit.set_viewport(self.width, self.height);
        unit.set_insets(self.safe);
        unit.set_keyboard(self.keyboard);
        unit.set_system_dark(self.dark);
        unit.set_system_still(self.still);
    }
}

/// What an app reads for itself where this crate cannot: Android, whose
/// window winit says nothing of but its size, and which is asked by JNI.
pub type Supply = fn(&dyn Window, &mut Measured);

/// Have `f` amend everything [`measure`] reads from now on, on this thread:
/// it is given what was read and writes over what it knows better. Called
/// once, before the first window's page is drawn.
pub fn supply(f: Supply) {
    SUPPLY.set(Some(f));
}

/// Whose doing a wheel event is, as Blitz has it from winit.
fn hand(e: &WheelData) -> Hand {
    let Some(e) = e.downcast::<NativeWheelData>() else {
        return Hand::Notch;
    };
    match (e.source(), e.phase()) {
        (BlitzWheelSource::Momentum, _) => Hand::Momentum,
        (BlitzWheelSource::Finger, BlitzWheelPhase::Ended | BlitzWheelPhase::Cancelled) => {
            Hand::Lifted
        }
        (BlitzWheelSource::Finger, _) => Hand::Fingers,
        _ => Hand::Notch,
    }
}

/// Read `window`'s facts, now.
///
/// `UNIT_SAFE` (top, right, bottom, left) and `UNIT_KEYBOARD` stand in for a
/// phone's on a desktop, in CSS pixels.
pub fn measure(window: &dyn Window) -> Measured {
    // Every host reads its window by this before its page is drawn.
    unit::scroll::set_read_hand(hand);
    let scale = window.scale_factor();
    let (size, safe) = (window.surface_size(), window.safe_area());
    let height = f64::from(size.height) / scale;
    let mut safe = Insets {
        top: f64::from(safe.top) / scale,
        right: f64::from(safe.right) / scale,
        bottom: f64::from(safe.bottom) / scale,
        left: f64::from(safe.left) / scale,
    };
    let mut keyboard = (height - keyboard_top()).max(0.0);
    #[cfg(not(any(target_arch = "wasm32", target_os = "ios", target_os = "android")))]
    {
        let numbers = |name: &str| -> Option<Vec<f64>> {
            let said = std::env::var(name).ok()?;
            said.split(',').map(|n| n.trim().parse().ok()).collect()
        };
        if let Some([top, right, bottom, left]) = numbers("UNIT_SAFE").as_deref() {
            safe = Insets {
                top: *top,
                right: *right,
                bottom: *bottom,
                left: *left,
            };
        }
        if let Some([covered]) = numbers("UNIT_KEYBOARD").as_deref() {
            keyboard = *covered;
        }
    }
    #[cfg(any(target_arch = "wasm32", target_os = "ios", target_os = "android"))]
    let _ = (&mut safe, &mut keyboard);
    let mut measured = Measured {
        width: f64::from(size.width) / scale,
        height,
        safe,
        keyboard,
        dark: system_dark(window),
        still: system_still(),
    };
    if let Some(f) = SUPPLY.get() {
        f(window, &mut measured);
    }
    measured
}

/// Whether the system draws dark.
fn system_dark(window: &dyn Window) -> Option<bool> {
    #[cfg(target_os = "ios")]
    {
        let _ = window;
        crate::uikit::dark()
    }
    #[cfg(not(target_os = "ios"))]
    window
        .theme()
        .map(|t| t == dioxus_native::winit::window::Theme::Dark)
}

/// Whether the system asks for less motion.
fn system_still() -> Option<bool> {
    #[cfg(target_os = "ios")]
    return crate::uikit::still();
    #[cfg(target_os = "macos")]
    return crate::macos::still();
    #[cfg(target_arch = "wasm32")]
    return crate::browser::still();
    #[cfg(not(any(target_os = "ios", target_os = "macos", target_arch = "wasm32")))]
    None
}

type Watcher = Rc<dyn Fn()>;

thread_local! {
    /// The soft keyboard's top edge, in CSS pixels from the top of the
    /// screen; infinity while it is down.
    static KEYBOARD: Cell<f64> = const { Cell::new(f64::INFINITY) };
    static WATCHERS: RefCell<Vec<(u64, Watcher)>> = const { RefCell::new(Vec::new()) };
    static SUPPLY: Cell<Option<Supply>> = const { Cell::new(None) };
    static OBSERVING: Cell<bool> = const { Cell::new(false) };
}

/// The soft keyboard's top edge, in CSS pixels from the top of the screen;
/// infinity while it is down, and where there is none.
pub fn keyboard_top() -> f64 {
    KEYBOARD.get()
}

/// What the platform's observer calls as the keyboard moves.
#[cfg_attr(not(any(target_os = "ios", target_arch = "wasm32")), allow(dead_code))]
pub(crate) fn keyboard_moved(top: f64) {
    if KEYBOARD.replace(top) != top {
        changed();
    }
}

/// Something [`measure`] reads, and no window event tells of, has changed.
#[cfg_attr(not(any(target_os = "ios", target_arch = "wasm32")), allow(dead_code))]
pub(crate) fn changed() {
    // Out of the list first: a watcher may end itself, or start another.
    let all: Vec<Watcher> = WATCHERS.with_borrow(|w| w.iter().map(|(_, f)| f.clone()).collect());
    for f in all {
        f();
    }
}

/// Stops its watching when it is dropped.
#[must_use = "watching ends when this is dropped"]
pub struct Watch(u64);

impl Drop for Watch {
    fn drop(&mut self) {
        // At the thread's end the list may have gone first.
        let _ = WATCHERS.try_with(|w| w.borrow_mut().retain(|(id, _)| *id != self.0));
    }
}

/// Call `f` when something [`measure`] reads changes that no window event
/// tells of: the keyboard, and on a phone the system going dark. It is called
/// on the main thread, from inside the platform's own callback and outside
/// any Dioxus runtime: post to the app's loop, or enter the page's.
pub fn watch(f: impl Fn() + 'static) -> Watch {
    if !OBSERVING.replace(true) {
        #[cfg(target_os = "ios")]
        crate::uikit::observe();
        #[cfg(target_arch = "wasm32")]
        crate::browser::observe();
    }
    let id = unit::next_id();
    WATCHERS.with_borrow_mut(|w| w.push((id, Rc::new(f))));
    Watch(id)
}

/// Give `unit` what it asks of a host: a sleep, for a held finger and what
/// fades, and what shows the system's menus over `window`. Once a page. The
/// clipboard and the keys are the app's to give.
pub fn equip(unit: Unit, window: &dyn Window) {
    unit.set_timer(sleep);
    unit.set_presenter(crate::presenter(window));
}

/// A future done after `time`, on a thread of its own: a window's page has
/// no runtime of its own to time things with.
#[cfg(not(target_arch = "wasm32"))]
pub fn sleep(time: Duration) -> Pin<Box<dyn Future<Output = ()>>> {
    use std::sync::Mutex;
    use std::task::{Context, Poll, Waker};

    struct Sleep(Arc<Mutex<(bool, Option<Waker>)>>);
    impl Future for Sleep {
        type Output = ();
        fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            let mut s = self.0.lock().expect("no panic holds it");
            if s.0 {
                return Poll::Ready(());
            }
            s.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    }
    let state = Arc::new(Mutex::new((false, None::<Waker>)));
    let theirs = state.clone();
    let done = move || {
        let mut s = theirs.lock().expect("no panic holds it");
        s.0 = true;
        if let Some(waker) = s.1.take() {
            waker.wake();
        }
    };
    let started = std::thread::Builder::new()
        .name("unit-sleep".into())
        .stack_size(64 * 1024)
        .spawn({
            let done = done.clone();
            move || {
                std::thread::sleep(time);
                done();
            }
        });
    // No thread to be had: no wait, rather than one without an end.
    if started.is_err() {
        done();
    }
    Box::pin(Sleep(state))
}

/// A future done after `time`: the browser's own timer.
#[cfg(target_arch = "wasm32")]
pub fn sleep(time: Duration) -> Pin<Box<dyn Future<Output = ()>>> {
    Box::pin(crate::browser::timeout(time))
}

/// The page's host, for an app launched by dioxus-native: it tells unit all
/// of [`Measured`] now and as it changes, and gives it the window's frames
/// and all of [`equip`]'s. Mounted first under `UnitRoot`. In a page with no
/// window (a test, a picture) it does nothing but tell unit what it is given.
#[component]
pub fn Host(
    /// The window's size where the page has no window to ask.
    size: Option<(f64, f64)>,
    /// All of its facts, likewise: a phone's safe area and keyboard drawn
    /// with no phone.
    measured: Option<Measured>,
) -> Element {
    let unit = use_unit();
    if let Some(measured) = measured {
        measured.tell(unit);
        return rsx! {};
    }
    if let Some((width, height)) = size {
        unit.set_viewport(width, height);
        return rsx! {};
    }
    let window = use_hook(try_consume_context::<Arc<dyn Window>>);
    if window.is_none() {
        return rsx! {};
    }
    rsx! { Windowed {} }
}

#[component]
fn Windowed() -> Element {
    let unit = use_unit();
    let window = dioxus_native::use_window();
    let measured = use_measured();
    // As it is drawn, so that what is mounted after it is drawn once, right.
    measured.read().tell(unit);
    use_hook(move || {
        equip(unit, &*window);
        if let Some(shell) = try_consume_context::<Arc<dyn blitz_traits::shell::ShellProvider>>() {
            // Held weakly: the shell holds its window, which stays on
            // screen, drawn no more, for as long as anything holds it.
            let shell = Arc::downgrade(&shell);
            unit.set_frames(move || match shell.upgrade() {
                Some(shell) => Box::pin(blitz_traits::shell::next_frame(&*shell)),
                None => Box::pin(async { false }),
            });
        }
    });
    rsx! {}
}

/// The facts of the window this page is in, kept as they change: what
/// [`Host`] tells unit, for an app that needs them above its `UnitRoot` or
/// lays its own page out by them. The page must have a window.
pub fn use_measured() -> ReadSignal<Measured> {
    let window = dioxus_native::use_window();
    let mut measured = use_signal(|| measure(&*window));
    let mut now = move || {
        let m = measure(&*window);
        if *measured.peek() != m {
            measured.set(m);
        }
    };
    use_hook({
        let mut now = now.clone();
        move || {
            // The platform calls outside the page's runtime, where nothing
            // can be drawn from: a task of the page's hears it.
            let mark = Rc::new(Bell::default());
            let watch = watch({
                let mark = mark.clone();
                move || mark.ring()
            });
            spawn(async move {
                let _watch = watch;
                loop {
                    mark.rung().await;
                    now();
                }
            });
        }
    });
    // Android tells winit of its bars and its keyboard, and winit tells
    // nobody (`InsetsChanged`, a TODO of its): asked for instead.
    #[cfg(target_os = "android")]
    use_hook({
        let mut now = now.clone();
        move || {
            spawn(async move {
                loop {
                    sleep(Duration::from_millis(100)).await;
                    now();
                }
            })
        }
    });
    dioxus_native::use_window_event(move |event, _| match event {
        WindowEvent::SurfaceResized(_)
        | WindowEvent::ScaleFactorChanged { .. }
        | WindowEvent::ThemeChanged(_)
        | WindowEvent::Focused(_) => now(),
        // A phone's window says its safe area changed by a redraw alone.
        WindowEvent::RedrawRequested if cfg!(target_os = "ios") => now(),
        _ => {}
    });
    measured.into()
}

/// Rung outside the page's runtime, heard by a task in it.
#[derive(Default)]
struct Bell {
    rung: Cell<bool>,
    waker: RefCell<Option<std::task::Waker>>,
}

impl Bell {
    fn ring(&self) {
        self.rung.set(true);
        if let Some(waker) = self.waker.take() {
            waker.wake();
        }
    }

    fn rung(&self) -> impl Future<Output = ()> + '_ {
        std::future::poll_fn(|cx| {
            if self.rung.take() {
                return std::task::Poll::Ready(());
            }
            self.waker.replace(Some(cx.waker().clone()));
            std::task::Poll::Pending
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_watcher_hears_the_keyboard_until_it_is_dropped() {
        let heard = Rc::new(Cell::new(0));
        let watching = watch({
            let heard = heard.clone();
            move || heard.set(heard.get() + 1)
        });
        keyboard_moved(500.0);
        keyboard_moved(500.0);
        assert_eq!(heard.get(), 1, "once for one move");
        assert_eq!(keyboard_top(), 500.0);
        drop(watching);
        keyboard_moved(f64::INFINITY);
        assert_eq!(heard.get(), 1);
    }

    #[test]
    fn a_bell_rung_before_it_is_listened_to_is_heard() {
        let bell = Bell::default();
        bell.ring();
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(std::pin::pin!(bell.rung()).poll(&mut cx).is_ready());
        assert!(std::pin::pin!(bell.rung()).poll(&mut cx).is_pending());
    }
}

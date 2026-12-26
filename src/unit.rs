//! The [`Unit`]: one per page, made by [`UnitRoot`], and reached by every
//! component under it through context. It holds the page's overlay (menus,
//! the dialog, toasts: `layer.rs`) and which control the keys go to.
//!
//! **Focus is the page's own.** Blitz moves DOM focus only to a text field
//! on a press, never to a button, and a page cannot move it from code
//! (`MountedData::set_focus` from a task finds Blitz's document borrowed and
//! panics). So a control says it has the keys when it is pressed, or when
//! the renderer focuses it (Tab, in a browser and in Blitz), and gives them
//! up when it is blurred or a press lands anywhere else in the page. The
//! control with the keys is drawn with a ring, the same on every renderer.
//!
//! **Keys come one of two ways** ([`Keys`]): as DOM events at the root,
//! which is how a browser and dioxus-native's `launch` deliver them; or
//! from a host that reads them itself — an editor that takes keys from
//! winit — which calls [`Unit::key`] before it uses one. Either way they go
//! to an open menu or dialog first, then to the control with the keys.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::html::{Key, Modifiers, NamedKey};
use dioxus::prelude::*;

use crate::layer::LayerState;
use crate::present::{Presenter, Presents};
use crate::theme::{Accent, Appearance, Density, MotionSetting, SystemColours, Theme};

/// What the host answers for the page: the clipboard, for a dialog's field.
pub trait Clipboard {
    fn read(&self) -> Option<String>;
    fn write(&self, text: &str);
}

/// Room at each edge of the window that the page's content keeps clear of,
/// in CSS pixels: a phone's status bar and home indicator.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

/// How keys reach the page's controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Keys {
    /// As DOM events, bubbling to the root: a browser, dioxus-native's
    /// `launch`.
    #[default]
    Page,
    /// From the host, which calls [`Unit::key`] and [`Unit::text`] first and
    /// uses a key itself only when they did not take it.
    Host,
}

/// What a control does with keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Pressed by Return and Space — by the renderer itself where it does
    /// that (a browser), and by the page where it does not (Blitz).
    Button,
    /// Takes its own keys: the arrows of a slider, a radio group, tabs.
    Widget,
    /// A real `<input>`: its keys are the renderer's to type with, and the
    /// host's to hand over ([`Unit::typing`]).
    Text,
}

pub(crate) type KeyFn = Rc<dyn Fn(&Key, Modifiers) -> bool>;
type Close = Rc<dyn Fn()>;

/// The control that has the keys.
#[derive(Clone, Copy)]
pub(crate) struct Focused {
    pub id: u64,
    pub kind: Kind,
    /// Its key handler, as of its last render.
    pub keys: CopyValue<Option<KeyFn>>,
    /// Whether the renderer focused it too (Tab, a browser's press): then a
    /// renderer that presses buttons on Return does so itself.
    pub dom: bool,
}

/// A page's components' shared state, as every component and the host hold
/// it: a cheap, `Copy` handle.
#[derive(Clone, Copy)]
pub struct Unit {
    pub(crate) layer: Signal<LayerState>,
    focused: Signal<Option<u64>>,
    focus: CopyValue<Option<Focused>>,
    /// Set by a control's press, so the root's handler for the same press,
    /// which bubbles to it after, knows not to take the keys away.
    claimed: CopyValue<bool>,
    /// Whether the last of the user's input was a key rather than a press:
    /// a ring drawn only then ([`Focus::ring`]) shows where Tab went and
    /// not where a pointer just pressed.
    keyed: Signal<bool>,
    pub(crate) clipboard: CopyValue<Option<Rc<dyn Clipboard>>>,
    pub(crate) keys: CopyValue<Keys>,
    activates: CopyValue<bool>,
    pub(crate) density: CopyValue<Density>,
    /// The modals open, by id, and what closes each: the last opened first.
    modals: CopyValue<Vec<(u64, Close)>>,
    /// The page's theme and appearance, which an icon's colour is chosen
    /// from (`icon.rs`).
    pub(crate) theme: CopyValue<Theme>,
    pub(crate) appearance: Signal<Appearance>,
    /// The window's safe area, and how far the soft keyboard covers the
    /// page from the bottom: what sheets, dialogs and toasts keep clear of.
    pub(crate) edges: Signal<(Insets, f64)>,
    /// The window's size, as [`LayerState::viewport`] has it, apart from the
    /// overlay's state so that reading it is not reading that.
    pub(crate) size: Signal<(f64, f64)>,
    /// What the system says of itself ([`Unit::set_system_dark`]).
    pub(crate) system: Signal<crate::window::System>,
    /// The host's sleep, which times a long press (`hold.rs`).
    pub(crate) timer: CopyValue<Option<crate::components::hold::Sleep>>,
    pub(crate) frames: CopyValue<Option<crate::components::hold::NextFrame>>,
    /// Whether the page moves, as its root says.
    pub(crate) motion: CopyValue<MotionSetting>,
    /// Where the finger now on a menu came down, in the window: `None` for
    /// a mouse, and for a finger that came down anywhere else.
    pub(crate) finger: CopyValue<Option<(f64, f64)>>,
    /// The host's own limits on a menu's size, over the density's:
    /// [`Sizes::tall`](crate::menu::Sizes::tall) and
    /// [`Sizes::max_width`](crate::menu::Sizes::max_width).
    menu_limits: CopyValue<(Option<f64>, Option<f64>)>,
    /// What shows the system's own menus, and whether the page asks for
    /// them (`present.rs`).
    pub(crate) presenter: CopyValue<Option<Rc<dyn Presenter>>>,
    pub(crate) presents: CopyValue<Presents>,
}

impl PartialEq for Unit {
    fn eq(&self, other: &Self) -> bool {
        self.layer == other.layer
    }
}

thread_local! {
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

/// A number no other call in this thread returns: an element's `id`.
pub fn next_id() -> u64 {
    NEXT_ID.with(|n| {
        let id = n.get();
        n.set(id + 1);
        id
    })
}

/// The page's [`Unit`], from a component under [`UnitRoot`].
pub fn use_unit() -> Unit {
    use_context::<Unit>()
}

/// How far a finger may drift between coming down on a menu's item and
/// lifting, in CSS pixels, and still have tapped it.
const FINGER_SLOP: f64 = 10.0;

/// Make the page's [`Unit`] and give it to every component under this one,
/// for a page that lays out its own root rather than using [`UnitRoot`]. It
/// is what [`UnitRoot`] calls.
pub fn use_unit_provider(keys: Keys, activates: bool) -> Unit {
    let unit = use_context_provider(|| Unit {
        layer: Signal::new(LayerState::default()),
        focused: Signal::new(None),
        focus: CopyValue::new(None),
        claimed: CopyValue::new(false),
        keyed: Signal::new(false),
        clipboard: CopyValue::new(None),
        keys: CopyValue::new(keys),
        activates: CopyValue::new(activates),
        density: CopyValue::new(Density::Regular),
        modals: CopyValue::new(Vec::new()),
        theme: CopyValue::new(Theme::default()),
        appearance: Signal::new(Appearance::System),
        edges: Signal::new((Insets::default(), 0.0)),
        size: Signal::new((0.0, 0.0)),
        system: Signal::new(Default::default()),
        timer: CopyValue::new(None),
        frames: CopyValue::new(None),
        motion: CopyValue::new(MotionSetting::System),
        finger: CopyValue::new(None),
        menu_limits: CopyValue::new((None, None)),
        presenter: CopyValue::new(None),
        presents: CopyValue::new(Presents::Unit),
    });
    unit.keys.clone().set(keys);
    unit.activates.clone().set(activates);
    unit
}

impl Unit {
    /// The window's size, in CSS pixels, which menus are kept inside and a
    /// photo viewer zooms within: set it whenever the window's changes. The
    /// root sets it itself where the renderer reports an element's size (a
    /// browser); Blitz reports none, and its host sets it.
    pub fn set_viewport(&self, width: f64, height: f64) {
        let mut l = self.layer;
        if l.peek().viewport != (width, height) {
            l.write().viewport = (width, height);
        }
        let mut size = self.size;
        if *size.peek() != (width, height) {
            size.set((width, height));
        }
    }

    /// The window's safe area, which sheets, dialogs and toasts keep clear
    /// of: set it where the window has one (a phone) and whenever it
    /// changes. Blitz's viewport is the whole window, so the renderer does
    /// not keep the page out of it.
    pub fn set_insets(&self, safe: Insets) {
        let mut e = self.edges;
        if e.peek().0 != safe {
            e.write().0 = safe;
        }
    }

    /// How far the soft keyboard covers the page from its bottom, in CSS
    /// pixels, or 0 with none: a sheet sits above it, and a toast. A host
    /// reads it from the platform (UIKit's keyboard frame) and sets it as
    /// it changes.
    pub fn set_keyboard(&self, height: f64) {
        let mut e = self.edges;
        if e.peek().1 != height {
            e.write().1 = height;
        }
    }

    /// How much of the page's room a menu may take before it scrolls, as a
    /// share of the height left between the safe area and the keyboard
    /// ([`Sizes::tall`](crate::menu::Sizes::tall)): `Some(0.7)` for menus
    /// up to seven tenths of it, `Some(1.0)` for all of it, `None` for the
    /// density's own, half of it under a finger and all of it under a
    /// pointer. It holds for menus opened after.
    pub fn set_menu_tall(&self, share: Option<f64>) {
        self.menu_limits.clone().write().0 = share;
    }

    /// The widest a menu is drawn, in CSS pixels
    /// ([`Sizes::max_width`](crate::menu::Sizes::max_width)), or `None` for
    /// the density's own. It holds for menus opened after.
    pub fn set_menu_width(&self, most: Option<f64>) {
        self.menu_limits.clone().write().1 = most;
    }

    /// The sizes a menu opened now is laid out by: the density's, with the
    /// host's limits ([`Unit::set_menu_tall`], [`Unit::set_menu_width`]).
    pub fn menu_sizes(&self) -> crate::menu::Sizes {
        use crate::menu::Sizes;
        let mut sizes = match *self.density.peek() {
            Density::Regular => Sizes::REGULAR,
            Density::Touch => Sizes::TOUCH,
            Density::Cell => Sizes::CELL,
        };
        let (tall, wide) = *self.menu_limits.peek();
        if let Some(tall) = tall {
            sizes.tall = tall.clamp(0.0, 1.0);
        }
        if let Some(wide) = wide {
            sizes.max_width = wide;
        }
        sizes
    }

    /// Whether a menu pours out of what opened it and back into it: where
    /// what floats is glass ([`Shape::glassy`](crate::Shape::glassy)), the
    /// theme's menus pour ([`Motion::pour`](crate::Motion::pour)), and the
    /// page is not a terminal's cells.
    pub(crate) fn pours(&self) -> bool {
        let theme = self.theme.peek();
        theme.shape.floats_glass()
            && theme.motion.pour < 1.0
            && *self.density.peek() != Density::Cell
    }

    /// The safe area, and the keyboard's height, as last set.
    pub fn edges(&self) -> (Insets, f64) {
        *self.edges.read()
    }

    /// Where a dialog's field reads and writes the clipboard, when the host
    /// hands it keys ([`Keys::Host`]).
    pub fn set_clipboard(&self, clipboard: Rc<dyn Clipboard>) {
        self.clipboard.clone().set(Some(clipboard));
    }

    /// Whether `e` is a finger lifting somewhere other than where it came
    /// down on a menu: it was scrolling the menu, or trying to, and picks
    /// nothing. A mouse picks wherever it is let go, having been dragged
    /// there from the menu's button.
    pub(crate) fn strayed(&self, e: &PointerEvent) -> bool {
        if e.pointer_type() != "touch" {
            return false;
        }
        let at = e.client_coordinates();
        match self.finger.clone().take() {
            Some((x, y)) => (at.x - x).hypot(at.y - y) > FINGER_SLOP,
            None => true,
        }
    }

    /// Whether a menu or a dialog is open.
    pub fn is_open(&self) -> bool {
        self.layer.peek().is_open()
    }

    /// Whether a real text field has the keys: a host that reads keys itself
    /// gives them to the renderer while it does.
    pub fn typing(&self) -> bool {
        self.focus.peek().is_some_and(|f| f.kind == Kind::Text)
    }

    /// Whether the control `id` has the keys.
    pub fn is_focused(&self, id: u64) -> bool {
        *self.focused.read() == Some(id)
    }

    /// The id of the control that has the keys.
    pub fn focused(&self) -> Option<u64> {
        *self.focused.peek()
    }

    pub(crate) fn take_focus(&self, f: Focused) {
        let same = self
            .focus
            .peek()
            .is_some_and(|g| g.id == f.id && g.dom == f.dom);
        self.focus.clone().set(Some(f));
        if !same && *self.focused.peek() != Some(f.id) {
            self.focused.clone().set(Some(f.id));
        }
    }

    /// The control with the keys, to give them back to later.
    pub(crate) fn current(&self) -> Option<Focused> {
        *self.focus.peek()
    }

    /// Give the keys back to `f`, as [`Unit::current`] read it, or to
    /// nothing.
    pub(crate) fn restore(&self, f: Option<Focused>) {
        match f {
            Some(f) => self.take_focus(f),
            None => self.blur(),
        }
    }

    /// The control `id` was blurred by the renderer.
    pub(crate) fn blurred(&self, id: u64) {
        if self.focus.peek().is_some_and(|f| f.id == id) {
            self.blur();
        }
    }

    /// No control has the keys. A host calls it when a press goes to
    /// something of its own.
    pub fn blur(&self) {
        if self.focus.peek().is_some() {
            self.focus.clone().set(None);
        }
        if self.focused.peek().is_some() {
            self.focused.clone().set(None);
        }
    }

    /// A press in the page is a control's, and keeps the keys where it put
    /// them.
    pub(crate) fn claim(&self) {
        self.claimed.clone().set(true);
        self.keyed(false);
    }

    fn keyed(&self, keyed: bool) {
        if *self.keyed.peek() != keyed {
            self.keyed.clone().set(keyed);
        }
    }

    /// The root's own handler for a press, after any control's.
    pub(crate) fn pressed_root(&self) {
        let claimed = *self.claimed.peek();
        self.claimed.clone().set(false);
        self.keyed(false);
        if !claimed {
            self.blur();
        }
    }

    /// A key, before anything else has it: whether the page took it. An open
    /// menu takes every key, as a system menu does, but those it has no use
    /// for: those close it and go on (⌘S with a menu open still saves). A
    /// dialog takes every key. With neither, the control with the keys has
    /// it.
    pub fn key(&self, key: &Key, mods: Modifiers) -> bool {
        self.keyed(true);
        if self.layer.peek().is_open() {
            return self.layer_key(key, mods);
        }
        if matches!(key, Key::Named(NamedKey::Escape)) {
            let top = self.modals.peek().last().map(|(_, c)| c.clone());
            if let Some(close) = top {
                close();
                return true;
            }
        }
        let Some(f) = *self.focus.peek() else {
            return false;
        };
        match f.kind {
            Kind::Text => return false,
            Kind::Button => {
                let press = matches!(key, Key::Named(NamedKey::Enter))
                    || matches!(key, Key::Character(c) if c == " ");
                if press && f.dom && *self.activates.peek() {
                    return false;
                }
            }
            Kind::Widget => {}
        }
        if matches!(key, Key::Named(NamedKey::Escape)) {
            self.blur();
            return true;
        }
        let keys = f.keys.peek().clone();
        keys.is_some_and(|k| k(key, mods))
    }

    /// Text from the input method — an accent, a composition's commit, the
    /// soft keyboard's — when the host hands it over: whether the page took
    /// it.
    pub fn text(&self, text: &str) -> bool {
        self.layer_text(text)
    }

    /// The modal `id` is open, closed by `close`, or (`None`) not open.
    pub(crate) fn modal(&self, id: u64, close: Option<Rc<dyn Fn()>>) {
        let mut m = self.modals;
        let at = m.peek().iter().position(|(i, _)| *i == id);
        match (at, close) {
            (Some(at), Some(c)) => m.write()[at].1 = c,
            (None, Some(c)) => m.write().push((id, c)),
            (Some(at), None) => {
                m.write().remove(at);
            }
            (None, None) => {}
        }
    }

    /// The theme and appearance the page is drawn in, for what is coloured
    /// from Rust rather than CSS: an icon. [`UnitRoot`] sets them; a page
    /// that lays out its own root calls it.
    pub fn set_theme(&self, theme: &Theme, appearance: Appearance) {
        if *self.theme.peek() != *theme {
            self.theme.clone().set(theme.clone());
        }
        if *self.appearance.peek() != appearance {
            self.appearance.clone().set(appearance);
        }
    }

    /// How long what goes takes to go, for what Rust holds on to while it
    /// does (a menu, a toast, an app's own preview): `None` where nothing moves, or where there is
    /// no way to wait (no host's sleep, and not a browser), so it goes at
    /// once.
    pub fn exit_time(&self) -> Option<Duration> {
        let can_wait = self.sleep().is_some();
        let ms = self
            .theme
            .peek()
            .exit_ms(*self.density.peek(), *self.motion.peek());
        (can_wait && ms > 0.0).then(|| Duration::from_millis(ms as u64))
    }

    /// How the page waits: the host's sleep ([`Unit::set_timer`]), or in a
    /// browser its own timer; `None` where neither is, and nothing can be
    /// timed.
    pub(crate) fn sleep(&self) -> Option<crate::components::hold::Sleep> {
        let host = self.timer.peek().clone();
        if host.is_some() || !cfg!(target_arch = "wasm32") {
            return host;
        }
        Some(Rc::new(|time| Box::pin(browser_sleep(time))))
    }

    /// Do `then` once `time` has passed, where the page can wait; at once
    /// where it cannot.
    pub(crate) fn after(&self, time: Duration, then: impl FnOnce() + 'static) {
        let sleep = self.sleep();
        dioxus::core::spawn_forever(async move {
            if let Some(sleep) = sleep {
                sleep(time).await;
            }
            then();
        });
    }

    /// The page's stylesheet: `theme`'s properties and every component's
    /// styles. [`UnitRoot`] puts it in the page, unless told not to.
    pub fn stylesheet(theme: &Theme) -> String {
        format!("{}{}", theme.css(), crate::style::CSS)
    }
}

/// A focusable control's link to the page's [`Unit`]: made by
/// [`use_focus`], and wired to the control's element.
#[derive(Clone, Copy, PartialEq)]
pub struct Focus {
    pub id: u64,
    kind: Kind,
    unit: Unit,
    keys: CopyValue<Option<KeyFn>>,
    /// Whether this control has the keys. A memo, so that a control is
    /// drawn again when it gains or loses them, and not every control on
    /// the page each time they move: a press anywhere moves them.
    has: Memo<bool>,
}

/// A control that can have the keys: `keys` is called with each key while it
/// does, and says whether it used it. Call it on every render, so the
/// handler sees the control's latest props.
pub fn use_focus(kind: Kind, keys: impl Fn(&Key, Modifiers) -> bool + 'static) -> Focus {
    let unit = use_unit();
    let id = use_hook(next_id);
    let has = use_memo(move || *unit.focused.read() == Some(id));
    let f = use_hook(|| Focus {
        id,
        kind,
        unit,
        keys: CopyValue::new(None),
        has,
    });
    f.keys.clone().set(Some(Rc::new(keys)));
    // A control taken out of the page gives up the keys: its handler is
    // dropped with it, and a key for it would find nothing to call.
    use_drop(move || f.unit.blurred(f.id));
    f
}

impl Focus {
    /// Whether this control has the keys — read, so the control redraws its
    /// ring when that changes.
    pub fn is_focused(&self) -> bool {
        *self.has.read()
    }

    fn focused(&self, dom: bool) -> Focused {
        Focused {
            id: self.id,
            kind: self.kind,
            keys: self.keys,
            dom,
        }
    }

    /// The control was pressed: it has the keys.
    pub fn press(&self) {
        self.unit.claim();
        let dom = self
            .unit
            .focus
            .peek()
            .is_some_and(|f| f.id == self.id && f.dom);
        self.unit.take_focus(self.focused(dom));
    }

    /// The control takes the keys with no press: what opens over the page
    /// and is driven by them, a photo viewer.
    pub(crate) fn take(&self) {
        self.unit.take_focus(self.focused(false));
    }

    /// The control was pressed, and refuses the keys: they stay with
    /// whatever had them, which may be the host's own.
    pub fn press_refused(&self) {
        self.unit.claim();
    }

    /// The renderer focused the control.
    pub fn dom_focus(&self) {
        self.unit.take_focus(self.focused(true));
    }

    /// The renderer blurred the control.
    pub fn dom_blur(&self) {
        self.unit.blurred(self.id);
    }

    /// Whether the control has the keys and the last input was a key: where
    /// a ring shows that Tab put them, as a browser's `:focus-visible`
    /// does, and not on every row a finger or the mouse presses.
    pub fn ring(&self) -> bool {
        self.is_focused() && *self.unit.keyed.read()
    }

    /// The class the control's element adds while it shows the ring: while
    /// it has the keys and they came by a key ([`Focus::ring`]), as a
    /// browser's `:focus-visible`; a press with the mouse or a finger draws
    /// none. A text field shows it from a press too, as where typing goes.
    pub fn class(&self) -> &'static str {
        if self.ring() || (self.kind == Kind::Text && self.is_focused()) {
            " unit-focused"
        } else {
            ""
        }
    }
}

/// The system's colours, light and dark, as a page follows them; `None`
/// where unit reads none.
type Colours = Signal<Option<(SystemColours, SystemColours)>>;

#[cfg(all(feature = "apple", target_os = "macos"))]
fn use_system_colours() -> Option<Colours> {
    Some(crate::macos::use_colours())
}

#[cfg(not(all(feature = "apple", target_os = "macos")))]
fn use_system_colours() -> Option<Colours> {
    None
}

/// The root of a page of components: the theme's stylesheet, the page, and
/// over it the overlay where menus, dialogs and toasts are drawn. Everything
/// that uses a component goes under it.
#[component]
pub fn UnitRoot(
    /// How keys reach the controls.
    #[props(default)]
    keys: Keys,
    #[props(default)] appearance: Appearance,
    /// A pointer's sizes or a finger's: the device's own
    /// ([`Density::detected`]) unless given.
    #[props(default = Density::detected())]
    density: Density,
    /// Where the accent comes from: the theme's, or the system's where unit
    /// can read one ([`Accent::System`]). Unless given, the system's with the
    /// platform's theme, and a theme's own with one that is given.
    accent: Option<Accent>,
    /// Whether the renderer presses a focused button on Return and Space
    /// itself, as a browser does and Blitz does not.
    #[props(default = cfg!(target_arch = "wasm32"))]
    activates: bool,
    /// The theme. Unless given, the one drawn after the platform the page is
    /// on ([`Look::platform`](crate::Look::platform)), so an app that asks
    /// for nothing looks as its neighbours do; in a terminal's cells, which
    /// have no platform's look, [`Theme::default`].
    theme: Option<Theme>,
    /// Who draws a context menu: unit, or the system, where the host has
    /// given unit what shows one ([`Unit::set_presenter`]). Unless given,
    /// the system with the platform's theme, and unit with one that is given.
    presents: Option<Presents>,
    /// Whether the page moves: as the system asks, unless the host knows
    /// better ([`MotionSetting`]).
    #[props(default)]
    motion: MotionSetting,
    /// Whether the theme's stylesheet goes in the page, in a `<style>`. A
    /// web page rendered on a server serves [`Unit::stylesheet`] as a file
    /// of its own instead, which a browser caches, and passes `false`.
    #[props(default = true)]
    stylesheet: bool,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let unit = use_unit_provider(keys, activates);
    unit.density.clone().set(density);
    // The platform's look, where the page asks for none of its own.
    let look = use_hook(crate::platform::Look::platform);
    let asked = theme.is_some() || density == Density::Cell;
    let mut theme = theme.unwrap_or_else(|| if asked { Theme::default() } else { look.theme });
    let accent = accent.unwrap_or(if asked { Accent::Theme } else { look.accent });
    let presents = presents.unwrap_or(if asked { Presents::Unit } else { look.presents });
    unit.set_presents(presents);
    // What the page leaves to the system, and the host knows of it.
    let told = *unit.system.read();
    let appearance = match (appearance, told.dark) {
        (Appearance::System, Some(true)) => Appearance::Dark,
        (Appearance::System, Some(false)) => Appearance::Light,
        (chosen, _) => chosen,
    };
    let motion = match (motion, told.still) {
        (MotionSetting::System, Some(true)) => MotionSetting::Reduced,
        (MotionSetting::System, Some(false)) => MotionSetting::Full,
        (chosen, _) => chosen,
    };
    if *unit.motion.peek() != motion {
        unit.motion.clone().set(motion);
    }
    let system = use_system_colours();
    if accent == Accent::System
        && let Some((light, dark)) = system.and_then(|colours| colours())
    {
        theme.light = theme.light.with(light);
        theme.dark = theme.dark.with(dark);
    }
    unit.set_theme(&theme, appearance);
    let css = use_memo(use_reactive!(|theme| Unit::stylesheet(&theme)));
    let page_keys = keys == Keys::Page;
    rsx! {
        if stylesheet {
            style { {css()} }
        }
        div {
            class: "unit-root {class}",
            "data-appearance": appearance.attr(),
            "data-density": density.attr(),
            "data-motion": motion.attr(),
            // Whether what floats is glass, for what glass is laid out
            // otherwise for: a tab bar, an alert.
            "data-glass": (theme.shape.floats_glass() && density != Density::Cell).then_some("true"),
            // A browser sends keys to the focused element, and to the body
            // with none: a press inside the page focuses the root, so its
            // keys reach it here. Blitz focuses nothing on a press but a
            // field, and sends keys to the document's root element with
            // nothing focused: a host that needs every key reads them itself.
            tabindex: page_keys.then_some("-1"),
            onpointerdown: move |_| unit.pressed_root(),
            onkeydown: move |e: KeyboardEvent| {
                if page_keys && unit.key(&e.key(), e.modifiers()) {
                    e.prevent_default();
                    e.stop_propagation();
                }
            },
            {children}
            {crate::layer::render(unit)}
        }
    }
}

/// A browser's timer (`setTimeout`), for what waits with no sleep from the
/// host. Nothing waits anywhere else: [`Unit::exit_time`] says so first.
#[cfg(target_arch = "wasm32")]
async fn browser_sleep(time: Duration) {
    use wasm_bindgen::JsCast;
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let global = js_sys::global();
        let set = js_sys::Reflect::get(&global, &"setTimeout".into())
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
        match set {
            Some(set) => {
                let _ = set.call2(&global, &resolve, &(time.as_millis() as f64).into());
            }
            None => {
                let _ = resolve.call0(&wasm_bindgen::JsValue::NULL);
            }
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

#[cfg(not(target_arch = "wasm32"))]
async fn browser_sleep(_time: Duration) {}

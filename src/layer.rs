//! The overlay: one per page, over everything else, where its menus, its
//! dialog and its toasts are drawn.
//!
//! It is mounted with the page and never unmounted: its backdrop, a fixed
//! number of menu levels, the dialog and the toasts' stack are always in the
//! tree, shown or hidden, and moved by their style. Blitz lays out an
//! absolutely positioned element on the first paint and not when a later
//! frame inserts it, and skips painting a child that hangs past its parent's
//! box — so an overlay made when a menu opens, inside the button that opened
//! it, would not be drawn. One made at the page's root from the start is.
//!
//! The overlay itself is never hidden: showing a box in the same frame as
//! rows arrive in an absolutely positioned child of it leaves blitz-dom
//! 0.3.0-beta.4 a freed node in its layout tree, and every layout after
//! panics. It lets the pointer through instead (`pointer-events: none`), and
//! what it holds is shown and hidden.
//!
//! Everything here acts on pointer events, not mouse events: Blitz sends a
//! finger's press as pointer and touch events and no mouse events.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::html::{Key, Modifiers, NamedKey};
use dioxus::prelude::*;

use crate::actions::{ActionSheet, SheetAction};
use crate::dialog::{Answer, Dialog, Field, FieldKey};
use crate::icon::{Icon, Ink, paths};
use crate::menu::{Entry, Level, Menu, Outcome, Rect};
use crate::unit::{Keys, Unit, next_id};

/// How many levels deep a menu may go: the first and three submenus.
pub const LEVELS: usize = 4;

/// How many toasts are shown at once; older ones wait.
pub const TOASTS: usize = 3;

type Pick = Rc<dyn Fn(usize)>;
type Done = Rc<dyn Fn(Answer)>;
type Action = Rc<dyn Fn()>;
type Choose = Rc<dyn Fn(Option<usize>)>;

/// A short notice at the bottom of the page, until it is dismissed or, with
/// `lasts`, until that long has gone by.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub message: String,
    /// A button beside the message, and the id [`Unit::toast`]'s handler is
    /// given when it is pressed.
    pub action: Option<String>,
    pub tone: Tone,
    /// How long it is shown, timed by the host's sleep
    /// ([`Unit::set_timer`]); with none, or no sleep, until it is dismissed.
    pub lasts: Option<Duration>,
}

/// What a toast or a badge says about its message.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Neutral,
    Success,
    Warning,
    Danger,
}

impl Tone {
    pub(crate) fn class(self) -> &'static str {
        match self {
            Tone::Neutral => "",
            Tone::Success => " unit-success",
            Tone::Warning => " unit-warning",
            Tone::Danger => " unit-danger",
        }
    }
}

impl Toast {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            action: None,
            tone: Tone::Neutral,
            lasts: None,
        }
    }

    /// Gone by itself after `time`: an Undo offered for a few seconds.
    pub fn lasts(mut self, time: Duration) -> Self {
        self.lasts = Some(time);
        self
    }

    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.action = Some(label.into());
        self
    }

    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
}

/// What the overlay shows.
#[derive(Clone, Default)]
pub(crate) struct LayerState {
    menu: Option<(Menu, Pick)>,
    /// The control that opened the menu, by its focus id: read out as
    /// expanded.
    owner: Option<u64>,
    dialog: Option<(Dialog, Done)>,
    actions: Option<(ActionSheet, Choose)>,
    /// Each toast, its id and its action's handler, oldest first.
    toasts: Vec<(u64, Toast, Option<Action>)>,
    /// A menu just closed, drawn going (`unit-leaving`) until its motion
    /// ends, and which closing it was: a drawing only, which nothing reads
    /// and no pointer reaches.
    leaving: Option<(Vec<Level>, u64)>,
    /// The toasts going, by id: drawn going until their motion ends, and
    /// then taken away.
    leaving_toasts: Vec<u64>,
    /// The page's size, which a menu is kept inside.
    pub viewport: (f64, f64),
}

impl LayerState {
    pub fn is_open(&self) -> bool {
        self.menu.is_some() || self.dialog.is_some() || self.actions.is_some()
    }

    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
    }

    /// The control whose menu is open.
    pub fn menu_owner(&self) -> Option<u64> {
        self.menu.as_ref().and(self.owner)
    }
}

impl Unit {
    /// Open `entries` with the first level's top-left at `at`; `above` is
    /// the height of the control it opened under, which it opens above
    /// instead where there is no room below. `pick` is given the chosen
    /// item's id, after the menu has closed.
    ///
    /// Where the theme's menus pour (its floats are glass), it pours out of
    /// the control: taken to be `above` square, over `at`, as a bar's icon
    /// button is, or with no `above` a row's height round the point itself,
    /// a context menu's. [`Unit::open_menu_out_of`] names the control's box.
    pub fn open_menu(
        &self,
        entries: Vec<Entry>,
        at: (f64, f64),
        above: f64,
        pick: impl FnMut(usize) + 'static,
    ) {
        self.open_menu_from(0, None, entries, at, above, pick);
    }

    /// [`Unit::open_menu`], out of the control whose box in the window is
    /// `source` (left, top, width, height): where the theme's menus pour,
    /// the menu leaves that box and goes back into it, parting from the
    /// control's shape in glass, which is taken to be round at its ends.
    pub fn open_menu_out_of(
        &self,
        source: Rect,
        entries: Vec<Entry>,
        at: (f64, f64),
        above: f64,
        pick: impl FnMut(usize) + 'static,
    ) {
        let round = source.2.min(source.3) / 2.0;
        self.open_menu_from(0, Some((source, round)), entries, at, above, pick);
    }

    /// [`Unit::open_menu`], for the control `owner`, whose box and corners
    /// are `source`.
    pub(crate) fn open_menu_from(
        &self,
        owner: u64,
        source: Option<(Rect, f64)>,
        entries: Vec<Entry>,
        at: (f64, f64),
        above: f64,
        pick: impl FnMut(usize) + 'static,
    ) {
        let pick = RefCell::new(pick);
        let mut l = self.layer;
        let viewport = l.peek().viewport;
        let viewport = if viewport.0 > 0.0 {
            viewport
        } else {
            (1e5, 1e5)
        };
        let sizes = self.menu_sizes();
        let (safe, keyboard) = self.edges();
        let clear = (safe.top, safe.bottom.max(keyboard));
        let menu = Menu::open_clear(entries, at, above, viewport, clear, sizes);
        let menu = match source {
            Some((source, round)) => menu.out_of(source).out_of_a_control(round),
            // No control named: a guess at one, or a point, with no shape
            // of its own to draw.
            None if above > 0.0 => menu.out_of((at.0, at.1 - above, above, above)),
            None => {
                let drop = sizes.item;
                menu.out_of((at.0 - drop / 2.0, at.1 - drop / 2.0, drop, drop))
            }
        };
        let mut w = l.write();
        // A new menu is drawn alone, not over the last one going.
        w.leaving = None;
        w.menu = Some((menu, Rc::new(move |i| (pick.borrow_mut())(i))));
        w.owner = (owner != 0).then_some(owner);
    }

    /// Highlight the open menu's first item, as a menu opened by a key does:
    /// for a host that opens [`Unit::open_menu`] from a key of its own.
    pub fn hot_first(&self) {
        let mut l = self.layer;
        if let Some((m, _)) = l.write().menu.as_mut() {
            m.hot_first();
        }
    }

    /// Open `dialog`; `done` is given how it ended, after it has closed.
    pub fn open_dialog(&self, dialog: Dialog, done: impl FnMut(Answer) + 'static) {
        let done = RefCell::new(done);
        let mut l = self.layer;
        let mut w = l.write();
        self.let_menu_go(&mut w);
        w.dialog = Some((dialog, Rc::new(move |a| (done.borrow_mut())(a))));
    }

    /// Open `sheet`; `choose` is given the chosen action's id, or `None`
    /// when it was cancelled, after it has closed.
    pub fn open_actions(&self, sheet: ActionSheet, choose: impl FnMut(Option<usize>) + 'static) {
        let choose = RefCell::new(choose);
        let mut l = self.layer;
        let mut w = l.write();
        self.let_menu_go(&mut w);
        w.actions = Some((sheet, Rc::new(move |a| (choose.borrow_mut())(a))));
    }

    fn step_actions(&self, down: bool) {
        let mut l = self.layer;
        if let Some((s, _)) = l.write().actions.as_mut() {
            s.step(down);
        }
    }

    /// Choose what the keys have highlighted, if anything.
    fn choose_hot(&self) {
        let chosen = self
            .layer
            .peek()
            .actions
            .as_ref()
            .and_then(|(s, _)| s.chosen());
        if let Some(c) = chosen {
            self.choose(c);
        }
    }

    fn choose(&self, action: Option<usize>) {
        let mut l = self.layer;
        let choose = l.write().actions.take().map(|(_, c)| c);
        if let Some(c) = choose {
            c(action);
        }
    }

    /// Close the open menu, choosing nothing from it, and give back what it
    /// would have chosen with: it goes in its own motion where the page
    /// moves, as a drawing that nothing reads, and is gone at once where it
    /// does not.
    fn let_menu_go(&self, w: &mut LayerState) -> Option<Pick> {
        let (menu, pick) = w.menu.take()?;
        if let Some(time) = self.exit_time() {
            let token = next_id();
            w.leaving = Some((menu.levels, token));
            let unit = *self;
            self.after(time, move || {
                let mut l = unit.layer;
                if l.peek().leaving.as_ref().is_some_and(|(_, t)| *t == token) {
                    l.write().leaving = None;
                }
            });
        }
        Some(pick)
    }

    /// Close whatever is open, choosing nothing.
    pub fn close(&self) {
        let mut l = self.layer;
        if l.peek().menu.is_some() {
            self.let_menu_go(&mut l.write());
        } else if l.peek().actions.is_some() {
            self.choose(None);
        } else if l.peek().dialog.is_some() {
            self.answer(Answer::Cancel);
        }
    }

    /// Show `toast` until it is dismissed. The id dismisses it from code
    /// ([`Unit::dismiss`]).
    pub fn toast(&self, toast: Toast) -> u64 {
        self.push_toast(toast, None)
    }

    /// Show `toast`, and call `action` when its action is pressed, which
    /// dismisses it too.
    pub fn toast_with(&self, toast: Toast, action: impl FnMut() + 'static) -> u64 {
        let action = RefCell::new(action);
        self.push_toast(toast, Some(Rc::new(move || (action.borrow_mut())())))
    }

    fn push_toast(&self, toast: Toast, action: Option<Action>) -> u64 {
        let id = next_id();
        let lasts = toast.lasts;
        self.layer.clone().write().toasts.push((id, toast, action));
        let sleep = self.timer.peek().clone();
        if let (Some(time), Some(sleep)) = (lasts, sleep) {
            let unit = *self;
            // The root's, not the caller's: the sheet that showed it may
            // be gone before the time is up.
            dioxus::core::spawn_forever(async move {
                sleep(time).await;
                unit.dismiss(id);
            });
        }
        id
    }

    /// Take the toast `id` away: in its own motion where the page moves,
    /// and at once where it does not.
    pub fn dismiss(&self, id: u64) {
        let mut l = self.layer;
        let there = l.peek().toasts.iter().any(|(t, ..)| *t == id);
        if !there || l.peek().leaving_toasts.contains(&id) {
            return;
        }
        let gone = move |unit: Unit| {
            let mut l = unit.layer;
            let mut w = l.write();
            w.toasts.retain(|(t, ..)| *t != id);
            w.leaving_toasts.retain(|t| *t != id);
        };
        match self.exit_time() {
            Some(time) => {
                l.write().leaving_toasts.push(id);
                let unit = *self;
                self.after(time, move || gone(unit));
            }
            None => gone(*self),
        }
    }

    pub(crate) fn layer_key(&self, key: &Key, mods: Modifiers) -> bool {
        let mut l = self.layer;
        if l.peek().menu.is_some() {
            let outcome = l
                .write()
                .menu
                .as_mut()
                .map_or(Outcome::Ignored, |(m, _)| m.key(key, mods));
            return self.settle(outcome);
        }
        if l.peek().actions.is_some() {
            let shift = mods.contains(Modifiers::SHIFT);
            match key {
                Key::Named(NamedKey::Escape) => self.choose(None),
                Key::Named(NamedKey::ArrowDown) => self.step_actions(true),
                Key::Named(NamedKey::ArrowUp) => self.step_actions(false),
                Key::Named(NamedKey::Tab) => self.step_actions(!shift),
                Key::Named(NamedKey::Enter) => self.choose_hot(),
                Key::Character(c) if c == " " => self.choose_hot(),
                _ => {}
            }
            return true;
        }
        if l.peek().dialog.is_none() {
            return false;
        }
        match key {
            Key::Named(NamedKey::Escape) => self.answer(Answer::Cancel),
            Key::Named(NamedKey::Enter) => {
                let text = l
                    .peek()
                    .dialog
                    .as_ref()
                    .map(|(d, _)| d.text())
                    .unwrap_or_default();
                self.answer(Answer::Ok(text));
            }
            // A real `<input>` types for itself.
            _ if *self.keys.peek() == Keys::Page => return false,
            _ => {
                let outcome = l
                    .write()
                    .dialog
                    .as_mut()
                    .and_then(|(d, _)| d.field.as_mut())
                    .map(|f| f.key(key, mods));
                match outcome {
                    Some(FieldKey::Paste) => {
                        if let Some(t) = self.clipboard.peek().as_ref().and_then(|c| c.read()) {
                            self.type_text(&t);
                        }
                    }
                    Some(FieldKey::Copy(t)) => {
                        if let Some(c) = self.clipboard.peek().as_ref() {
                            c.write(&t);
                        }
                    }
                    _ => {}
                }
            }
        }
        true
    }

    pub(crate) fn layer_text(&self, text: &str) -> bool {
        let l = self.layer.peek();
        if l.dialog.is_none() {
            return l.menu.is_some() || l.actions.is_some();
        }
        drop(l);
        self.type_text(text);
        true
    }

    fn type_text(&self, text: &str) {
        let mut l = self.layer;
        if let Some(f) = l
            .write()
            .dialog
            .as_mut()
            .and_then(|(d, _)| d.field.as_mut())
        {
            f.insert(text);
        }
    }

    /// Carry out what the menu said.
    fn settle(&self, outcome: Outcome) -> bool {
        let mut l = self.layer;
        match outcome {
            Outcome::Ignored => false,
            Outcome::Handled => true,
            Outcome::Close => {
                self.let_menu_go(&mut l.write());
                true
            }
            Outcome::Pick(id) => {
                let pick = self.let_menu_go(&mut l.write());
                if let Some(p) = pick {
                    p(id);
                }
                true
            }
        }
    }

    fn answer(&self, a: Answer) {
        let mut l = self.layer;
        let done = l.write().dialog.take().map(|(_, d)| d);
        if let Some(d) = done {
            d(a);
        }
    }
}

/// The overlay's markup: last in the root's.
pub(crate) fn render(unit: Unit) -> Element {
    rsx! { LayerView { unit } }
}

#[component]
fn LayerView(unit: Unit) -> Element {
    let l = unit.layer.read();
    let menu = l.menu.is_some();
    let levels: Vec<Option<Level>> = (0..LEVELS)
        .map(|i| l.menu.as_ref().and_then(|(m, _)| m.levels.get(i).cloned()))
        .collect();
    // Which levels have a submenu standing over them.
    let under: Vec<bool> = (0..LEVELS)
        .map(|i| l.menu.as_ref().is_some_and(|(m, _)| m.under(i)))
        .collect();
    let dialog = l.dialog.as_ref().map(|(d, _)| d.clone());
    let actions = l.actions.as_ref().map(|(a, _)| a.clone());
    let leaving: Vec<Option<Level>> = (0..LEVELS)
        .map(|i| {
            l.leaving
                .as_ref()
                .and_then(|(levels, _)| levels.get(i).cloned())
        })
        .collect();
    let toasts: Vec<(u64, Toast, bool)> = l
        .toasts
        .iter()
        .take(TOASTS)
        .map(|(id, t, _)| (*id, t.clone(), l.leaving_toasts.contains(id)))
        .collect();
    drop(l);
    let pours = unit.pours();
    let (safe, keyboard) = unit.edges();
    let toasts_bottom = safe.bottom.max(keyboard) + 16.0;
    let backdrop = if menu || dialog.is_some() || actions.is_some() {
        "block"
    } else {
        "none"
    };
    let scrim = if dialog.is_some() || actions.is_some() {
        " unit-scrim"
    } else {
        ""
    };
    let gliding = use_signal(|| false);
    let lift = move || {
        let mut l = unit.layer;
        let held = l.peek().menu.as_ref().is_some_and(|(m, _)| m.held());
        let goes = held
            && l.write()
                .menu
                .as_mut()
                .is_some_and(|(m, _)| m.finger_up(crate::scroll::now()));
        if goes {
            carry_on(unit, gliding);
        }
    };
    // The layer itself is always displayed, and lets the pointer through to
    // the page; what it holds is shown and hidden.
    rsx! {
        div { class: "unit-layer",
            // The layer covers the window, fixed, whatever the page's
            // length: its size is the window's, where the renderer reports
            // one (a browser). The page's root is as long as the page.
            onresize: move |e: ResizeEvent| {
                if let Ok(size) = e.get_border_box_size() {
                    unit.set_viewport(size.width, size.height);
                }
            },
            // A finger that came down on a menu scrolls it, wherever it has
            // got to since, and lifting leaves it moving: on at the finger's
            // speed, or back from past an end.
            onpointermove: move |e: PointerEvent| {
                if e.pointer_type() != "touch" {
                    return;
                }
                let y = e.client_coordinates().y;
                let mut l = unit.layer;
                let held = l.peek().menu.as_ref().is_some_and(|(m, _)| m.held());
                if held && let Some((m, _)) = l.write().menu.as_mut() {
                    m.finger_move(y, crate::scroll::now());
                }
            },
            onpointerup: move |_| lift(),
            onpointercancel: move |_| lift(),
            // A press anywhere outside a menu closes it, and outside a dialog
            // or an action sheet cancels it, as Escape does; it is not also
            // a press on whatever is under it. (What a dialog or a sheet sits
            // in lets the pointer through to here.)
            div { class: "unit-backdrop{scrim}", style: "display: {backdrop}",
                "aria-hidden": "true",
                // The page under a menu, a dialog or a sheet stays where it
                // is: the wheel over it is not the page's.
                onwheel: move |e: WheelEvent| {
                    e.prevent_default();
                    e.stop_propagation();
                },
                onpointerdown: move |e: PointerEvent| {
                    e.prevent_default();
                    e.stop_propagation();
                    let mut l = unit.layer;
                    if l.peek().menu.is_some() {
                        unit.let_menu_go(&mut l.write());
                    } else if l.peek().actions.is_some() {
                        unit.choose(None);
                    } else if l.peek().dialog.is_some() {
                        unit.answer(Answer::Cancel);
                    }
                },
            }
            for (depth, level) in levels.into_iter().enumerate() {
                MenuLevel { key: "{depth}", unit, depth, level, gliding, pours, under: under[depth] }
            }
            // The menu just closed, going: after the live levels, so that
            // whatever looks for a menu finds the one open first.
            for (depth, level) in leaving.into_iter().enumerate() {
                MenuLevel { key: "leaving-{depth}", unit, depth, level, gliding, pours, leaving: true }
            }
            DialogView { unit, dialog, top: safe.top, bottom: safe.bottom.max(keyboard) }
            ActionsView { unit, sheet: actions, bottom: safe.bottom }
            div { class: "unit-toasts", role: "status", "aria-live": "polite",
                style: "bottom: {toasts_bottom}px",
                for (id, t, going) in toasts {
                    ToastView { key: "{id}", unit, id, toast: t, leaving: going }
                }
            }
        }
    }
}

/// Which opening of a level is pouring into place, and when it will have:
/// the clock's milliseconds ([`crate::scroll::now`]).
type Until = CopyValue<(u64, f64)>;

/// Whether a level is still pouring into place.
fn pouring(until: Until) -> bool {
    crate::scroll::now() < until.peek().1
}

/// Carry on the level of the menu that was let go of moving, or past an end
/// ([`Menu::glide`]).
fn carry_on(unit: Unit, gliding: Signal<bool>) {
    crate::scroll::frames(unit, gliding, move |dt| {
        let mut l = unit.layer;
        l.write().menu.as_mut().is_some_and(|(m, _)| m.glide(dt))
    });
}

/// One level of the open menu, or, `leaving`, of the menu just closed: a
/// drawing going in its own motion that nothing reads and no pointer
/// reaches.
#[component]
fn MenuLevel(
    unit: Unit,
    depth: usize,
    level: Option<Level>,
    /// Whether a level is moving by itself ([`carry_on`]).
    gliding: Signal<bool>,
    /// Whether the theme's menus pour out of what opened them.
    #[props(default)]
    pours: bool,
    #[props(default)] leaving: bool,
    /// Whether a submenu stands over it: it is dimmed, no row of it is
    /// lit, and a press on it goes back to it.
    #[props(default)]
    under: bool,
) -> Element {
    // One template whether the level is open or not: Blitz does not lay out
    // an absolutely positioned element a later frame inserts, so this one is
    // only ever restyled. Its rows are in a box of their own, which scrolls
    // where the level is taller than the page has room for, and that box is
    // a new one for every level opened: an element keeps how far it was
    // scrolled, and Blitz goes on drawing its content that far up when what
    // it holds next is short enough to fit, out of the top of the menu.
    let (style, rows) = match &level {
        Some(l) => (
            format!(
                "display: block; left: {}px; top: {}px; width: {}px{}",
                l.left,
                l.top,
                l.width,
                if pours { pour(l) } else { String::new() }
            ),
            Some((
                l.opening,
                // Taller than the page has room for: that tall, less the
                // menu's own padding and border, and scrolling.
                // The rows are scrolled by the menu itself (`Menu::finger_move`,
                // `Menu::wheel`), not by the renderer, which lights rows as
                // they pass: the box only clips them. What is behind the menu takes no scroll from it.
                match l.clip {
                    Some(_) => format!(
                        "height: {}px; overflow: hidden; overscroll-behavior: contain",
                        l.view()
                    ),
                    None => {
                        "height: auto; overflow: hidden; overscroll-behavior: contain".to_string()
                    }
                },
                -l.scroll,
                l.view(),
                l.entries.clone(),
                // The row that opened a submenu standing over this level is
                // under it: lit, it would show past the submenu's edge.
                l.hot.filter(|_| !under),
                l.cell,
                l.back.clone(),
            )),
        ),
        None => ("display: none".to_string(), None),
    };
    // A level that pours is drawn, as it starts, where the control or the row
    // it opened out of is, and a renderer finds it there under the pointer
    // that has just pressed that row: until it has reached its own place,
    // two fifths of the way through its motion, its rows take no pointer.
    let mut until = use_hook(|| CopyValue::new((u64::MAX, 0.0f64)));
    if let Some(l) = level
        .as_ref()
        .filter(|l| pours && !leaving && until.peek().0 != l.opening)
    {
        let enter = unit
            .theme
            .peek()
            .enter_ms(*unit.density.peek(), *unit.motion.peek());
        until.set((l.opening, crate::scroll::now() + 0.4 * enter));
    }
    let (class, role) = match (leaving, pours, under) {
        (true, true, _) => ("unit-menu unit-pours unit-leaving", "presentation"),
        (true, false, _) => ("unit-menu unit-leaving", "presentation"),
        (false, true, true) => ("unit-menu unit-pours unit-under", "menu"),
        (false, true, false) => ("unit-menu unit-pours", "menu"),
        (false, false, true) => ("unit-menu unit-under", "menu"),
        (false, false, false) => ("unit-menu", "menu"),
    };
    // Which opening's way back the pointer came down on: its lift there
    // goes back, and the lift of the press that opened the level, which
    // finds the way back under it, does not.
    let mut backing = use_hook(|| CopyValue::new(u64::MAX));
    // The control a pouring level opened out of, drawn in glass where the
    // control is, with nothing in it: the level and it are one body of glass
    // (the group both are in), so the level leaves it by a neck, as a drop
    // leaves the water it falls from, and comes back to it the same way.
    // It is there only while the level pours.
    let control = match level.as_ref().and_then(|l| Some((l.source?, l.round?))) {
        Some(((x, y, w, h), round)) if pours => {
            format!(
                "display: block; left: {x}px; top: {y}px; width: {w}px; height: {h}px; border-radius: {round}px"
            )
        }
        _ => "display: none".to_string(),
    };
    let body = match (pours, leaving) {
        (true, true) => "unit-menu-body unit-pours unit-leaving",
        (true, false) => "unit-menu-body unit-pours",
        _ => "unit-menu-body",
    };
    rsx! {
        div { class: body,
        div { class, role, style,
            "aria-hidden": if level.is_none() || leaving { "true" } else { "false" },
            onpointerdown: move |e: PointerEvent| {
                e.prevent_default();
                e.stop_propagation();
                // Where a finger came down, for its lift to be a tap or not.
                let at = e.client_coordinates();
                let finger = e.pointer_type() == "touch";
                unit.finger.clone().set(finger.then_some((at.x, at.y)));
                let mut l = unit.layer;
                if let Some((m, _)) = l.write().menu.as_mut() {
                    // A press on a level a submenu stands over is the way
                    // back to it, and chooses nothing.
                    m.press_under(depth);
                    m.press();
                    // A finger holds the level, to scroll it (`Layer`).
                    if finger {
                        m.finger_down(depth, at.y, crate::scroll::now());
                    }
                }
            },
            for (opening, style, top, view, entries, hot, cell, back) in rows {
                div { key: "{opening}", class: "unit-menu-rows", style,
                    onwheel: move |e: WheelEvent| {
                        e.prevent_default();
                        e.stop_propagation();
                        // The wheel's own way is up (`wheel_delta`); the rows'
                        // scroll is how far down they have gone.
                        let (_, dy) = crate::scroll::wheel_delta(e.delta(), view);
                        let mut l = unit.layer;
                        let hand = crate::scroll::hand(&e.data());
                        let goes = l.write().menu.as_mut().is_some_and(|(m, _)| {
                            m.wheel(depth, hand, -dy, crate::scroll::now())
                        });
                        if goes {
                            carry_on(unit, gliding);
                        }
                    },
                    div { style: "position: relative; top: {top}px",
                        // A level standing over its parent begins with the
                        // row that opened it, which it covers: the way back.
                        if let Some(label) = back {
                            div { class: "unit-item unit-menu-back", role: "menuitem",
                                "aria-label": "Back from {label}",
                                onpointerdown: move |_| backing.set(opening),
                                onpointerup: move |e: PointerEvent| {
                                    let pressed = std::mem::replace(&mut *backing.write(), u64::MAX);
                                    if unit.strayed(&e) || pouring(until) || pressed != opening {
                                        return;
                                    }
                                    e.stop_propagation();
                                    let mut l = unit.layer;
                                    if let Some((m, _)) = l.write().menu.as_mut() {
                                        m.back(depth);
                                    }
                                },
                                span { class: "unit-tick", "aria-hidden": "true",
                                    Icon { d: paths::CHEVRON_LEFT, size: 14.0 }
                                }
                                span { class: "unit-label", span { "{label}" } }
                                span { class: "unit-key" }
                            }
                        }
                        for (i, entry) in entries.iter().enumerate() {
                            {entry_view(unit, depth, i, entry, (hot == Some(i)).then_some(cell), until, under)}
                        }
                    }
                }
            }
        }
        div { class: "unit-menu-control", style: control, "aria-hidden": "true" }
        }
    }
}

/// Where a level that pours starts from and goes back to, as the custom
/// properties its keyframes are written in (`unit-pour-out`, `style.rs`):
/// the move and the scale, from its own top left corner, that draw it as the
/// box it opened out of ([`Level::source`]), and the corners that make that
/// box the shape of what it opened out of: a control's corners
/// ([`Level::round`]), or a drop, round at its ends.
fn pour(level: &Level) -> String {
    let Some((mut x, mut y, mut w, mut h)) = level.source else {
        // By name: a browser keeps what a new style leaves out (dioxus-web),
        // and would pour this level out of the last one's control.
        return "; --unit-pour-x: 0px; --unit-pour-y: 0px; --unit-pour-sx: 1; --unit-pour-sy: 1; \
                --unit-pour-rx: 0px; --unit-pour-ry: 0px"
            .to_string();
    };
    let pill = w.min(h) / 2.0;
    let round = level.round.unwrap_or(pill).min(pill).max(0.5);
    // A pane of a body of glass has one radius for its corners, the smaller
    // of each corner's two, scaled as its area is (Blitz's glass.rs): a box
    // scaled more one way than the other is squarer there than its corners
    // ask. Corners short of a pill's ask for more, by as much; a pill's
    // have no more to ask for, so a level out of a pill starts a little
    // inside it, where its corners do not show past the control's own shape.
    if level.round.is_some() && round >= pill - 0.5 {
        let inset = 0.07 * w.min(h);
        (x, y, w, h) = (x + inset, y + inset, w - 2.0 * inset, h - 2.0 * inset);
    }
    let (wide, tall) = (level.width.max(1.0), level.shown().max(1.0));
    // Never nothing: a box scaled to nothing has no way back.
    let (sx, sy) = ((w / wide).clamp(0.02, 1.0), (h / tall).clamp(0.02, 1.0));
    let more = (sx.max(sy) / sx.min(sy)).sqrt().min(pill / round).max(1.0);
    format!(
        "; --unit-pour-x: {:.2}px; --unit-pour-y: {:.2}px; --unit-pour-sx: {:.4}; --unit-pour-sy: {:.4}; \
         --unit-pour-rx: {:.2}px; --unit-pour-ry: {:.2}px",
        x - level.left,
        y - level.top,
        sx,
        sy,
        round * more / sx,
        round * more / sy,
    )
}

/// Entry `i` of level `depth`; `lit` where it is highlighted, with which
/// of a palette's cells is.
///
/// `until` is when its level has poured into place ([`MenuLevel`]): before
/// then the pointer does nothing to it.
fn entry_view(
    unit: Unit,
    depth: usize,
    i: usize,
    entry: &Entry,
    lit: Option<usize>,
    until: Until,
    under: bool,
) -> Element {
    if let Entry::Palette(items) = entry {
        return palette_view(unit, depth, i, items, lit, until, under);
    }
    let hot = lit.is_some();
    let light = move || {
        let mut l = unit.layer;
        let now = l
            .peek()
            .menu
            .as_ref()
            .and_then(|(m, _)| m.levels.get(depth).map(|l| l.hot));
        let armed = l.peek().menu.as_ref().is_some_and(|(m, _)| m.armed);
        if (now != Some(Some(i)) || !armed)
            && let Some((m, _)) = l.write().menu.as_mut()
        {
            m.hover(depth, i);
        }
    };
    // A mouse lights what it is over. A finger passing over a row is
    // scrolling, or about to: it lights the row it comes down on, until it
    // moves off (`Menu::finger_move`).
    let hover = move |e: PointerEvent| {
        if e.pointer_type() != "touch" && !pouring(until) && !under {
            light();
        }
    };
    let press = move |e: PointerEvent| {
        if e.pointer_type() == "touch" && !pouring(until) && !under {
            light();
        }
    };
    let release = move |e: PointerEvent| {
        // A finger that moved was scrolling: the lift is the layer's.
        if unit.strayed(&e) || pouring(until) {
            return;
        }
        e.stop_propagation();
        let mut l = unit.layer;
        let outcome = l
            .write()
            .menu
            .as_mut()
            .map_or(Outcome::Ignored, |(m, _)| m.release(depth, i));
        unit.settle(outcome);
    };
    let class = |enabled: bool, destructive: bool| {
        format!(
            "unit-item{}{}{}",
            if hot { " hot" } else { "" },
            if enabled { "" } else { " off" },
            if destructive { " danger" } else { "" }
        )
    };
    match entry {
        Entry::Separator => rsx! {
            div { class: "unit-sep", role: "separator", div { class: "unit-rule" } }
        },
        Entry::Header(label) => rsx! {
            div { class: "unit-item unit-header", role: "presentation",
                span { class: "unit-tick" }
                span { class: "unit-label", span { "{label}" } }
            }
        },
        Entry::Item(item) => {
            let shortcut = item.shortcut.clone().unwrap_or_default();
            let role = if item.checkable {
                "menuitemcheckbox"
            } else {
                "menuitem"
            };
            let ink = match () {
                _ if !item.enabled => Ink::Dim,
                // The row's own colour, which is the theme's for a lit one.
                _ if hot => Ink::Text,
                _ if item.destructive => Ink::Danger,
                _ => Ink::Text,
            };
            rsx! {
                div { class: class(item.enabled, item.destructive), role,
                    "aria-checked": item.checkable.then(|| item.checked.to_string()),
                    "aria-disabled": (!item.enabled).then_some("true"),
                    "aria-label": "{item.label}",
                    onpointerdown: press, onpointermove: hover, onpointerup: release,
                    span { class: "unit-tick", "aria-hidden": "true",
                        if item.checked { Icon { d: paths::CHECK, size: 14.0 } }
                    }
                    if let Some(colour) = &item.dot {
                        span { class: "unit-item-dot", "aria-hidden": "true",
                            span { style: "background: {colour}" }
                        }
                    } else if let Some(d) = item.icon {
                        Icon { d, ink, size: 16.0 }
                    }
                    span { class: "unit-label", span { "{item.label}" } }
                    span { class: "unit-key", "aria-hidden": "true", "{shortcut}" }
                }
            }
        }
        Entry::Submenu { label, enabled, .. } => rsx! {
            div { class: class(*enabled, false), role: "menuitem", "aria-haspopup": "menu",
                "aria-disabled": (!enabled).then_some("true"),
                "aria-label": "{label}",
                onpointermove: hover, onpointerup: release,
                span { class: "unit-tick" }
                span { class: "unit-label", span { "{label}" } }
                span { class: "unit-key", "aria-hidden": "true",
                    Icon { d: paths::CHEVRON_RIGHT, size: 14.0 }
                }
            }
        },
        Entry::Palette(_) => unreachable!("drawn by palette_view"),
    }
}

/// A palette: its items side by side in one row, each an icon over its
/// label, a group of menu items to assistive tech.
fn palette_view(
    unit: Unit,
    depth: usize,
    i: usize,
    items: &[crate::menu::Item],
    lit: Option<usize>,
    until: Until,
    under: bool,
) -> Element {
    // Words alone, with no icons: a row's height, a segmented choice.
    let plain = items.iter().all(|i| !i.marked());
    let cells = items.iter().cloned().enumerate().map(|(cell, item)| {
        let hot = lit == Some(cell);
        let light = move || {
            let mut l = unit.layer;
            let now = l
                .peek()
                .menu
                .as_ref()
                .and_then(|(m, _)| m.levels.get(depth).map(|l| (l.hot, l.cell)));
            let armed = l.peek().menu.as_ref().is_some_and(|(m, _)| m.armed);
            if (now != Some((Some(i), cell)) || !armed)
                && let Some((m, _)) = l.write().menu.as_mut()
            {
                m.hover_at(depth, i, cell);
            }
        };
        let hover = move |e: PointerEvent| {
            if e.pointer_type() != "touch" && !pouring(until) && !under {
                light();
            }
        };
        let press = move |e: PointerEvent| {
            if e.pointer_type() == "touch" && !pouring(until) && !under {
                light();
            }
        };
        let release = move |e: PointerEvent| {
            if unit.strayed(&e) || pouring(until) {
                return;
            }
            e.stop_propagation();
            let mut l = unit.layer;
            let outcome = l
                .write()
                .menu
                .as_mut()
                .map_or(Outcome::Ignored, |(m, _)| m.release_at(depth, i, cell));
            unit.settle(outcome);
        };
        let class = format!(
            "unit-cell{}{}{}{}",
            if hot { " hot" } else { "" },
            if item.checked { " on" } else { "" },
            if item.enabled { "" } else { " off" },
            if item.destructive { " danger" } else { "" },
        );
        let ink = match () {
            _ if !item.enabled => Ink::Dim,
            // The row's own colour, which is the theme's for a lit one.
            _ if hot => Ink::Text,
            _ if item.destructive => Ink::Danger,
            _ if item.checked => Ink::Accent,
            _ => Ink::Text,
        };
        let role = if item.checkable {
            "menuitemcheckbox"
        } else {
            "menuitem"
        };
        rsx! {
            div { key: "{cell}", class, role,
                "aria-checked": item.checkable.then(|| item.checked.to_string()),
                "aria-disabled": (!item.enabled).then_some("true"),
                "aria-label": "{item.label}",
                onpointerdown: press, onpointermove: hover, onpointerup: release,
                if let Some(colour) = &item.dot {
                    span { class: "unit-item-dot", "aria-hidden": "true",
                        span { style: "background: {colour}" }
                    }
                } else if let Some(d) = item.icon {
                    Icon { d, ink, size: 18.0 }
                }
                span { class: "unit-cell-label", "aria-hidden": "true", "{item.label}" }
            }
        }
    });
    rsx! {
        div { class: if plain { "unit-palette plain" } else { "unit-palette" }, role: "group",
            {cells}
        }
    }
}

#[component]
fn DialogView(unit: Unit, dialog: Option<Dialog>, top: f64, bottom: f64) -> Element {
    // One template open or closed, for the reason a menu level has one.
    let ids = use_hook(|| (next_id(), next_id()));
    let display = if dialog.is_some() { "flex" } else { "none" };
    let d = dialog.unwrap_or_else(|| Dialog::new(""));
    let page = *unit.keys.peek() == Keys::Page;
    let clear = if *unit.density.peek() == crate::Density::Cell {
        72.0
    } else {
        16.0
    };
    let button = move |label: String, ok: bool, destructive: bool| {
        let class = match (ok, destructive) {
            (true, true) => "unit-button unit-danger",
            (true, false) => "unit-button unit-primary",
            _ => "unit-button",
        };
        rsx! {
            button { class, r#type: "button",
                onpointerdown: move |e: PointerEvent| {
                    e.stop_propagation();
                },
                onclick: move |e: MouseEvent| {
                    e.stop_propagation();
                    if ok {
                        let text = unit.layer.peek().dialog.as_ref()
                            .map(|(d, _)| d.text()).unwrap_or_default();
                        unit.answer(Answer::Ok(text));
                    } else {
                        unit.answer(Answer::Cancel);
                    }
                },
                "{label}"
            }
        }
    };
    let (title_id, message_id) = (format!("unit-{}", ids.0), format!("unit-{}", ids.1));
    rsx! {
        // In the middle of the window, clear of the safe area and the
        // keyboard; a terminal's at the top, under where its menus open.
        div { class: "unit-dialog-place",
            style: "display: {display}; padding-top: {top + clear}px; padding-bottom: {bottom + 16.0}px",
            div { class: "unit-dialog", role: "dialog", "aria-modal": "true",
                "aria-labelledby": "{title_id}",
                "aria-describedby": d.message.is_some().then(|| message_id.clone()),
                onpointerdown: move |e: PointerEvent| {
                    e.stop_propagation();
                },
                div { class: "unit-dialog-title", id: "{title_id}", "{d.title}" }
                if let Some(m) = &d.message {
                    div { class: "unit-dialog-message", id: "{message_id}", "{m}" }
                }
                if let Some(f) = &d.field {
                    if page {
                        input { class: "unit-input", r#type: "text",
                            value: "{f.text}", placeholder: "{f.placeholder}",
                            "aria-label": "{d.title}",
                            oninput: move |e: FormEvent| {
                                let mut l = unit.layer;
                                if let Some(f) = l.write().dialog.as_mut().and_then(|(d, _)| d.field.as_mut()) {
                                    f.set(e.value());
                                }
                            },
                        }
                    } else {
                        {field_view(f, &d.title)}
                    }
                }
                div { class: "unit-dialog-buttons",
                    if let Some(c) = d.cancel.clone() {
                        {button(c, false, false)}
                    }
                    {button(d.ok.clone(), true, d.destructive)}
                }
            }
        }
    }
}

#[component]
fn ActionsView(unit: Unit, sheet: Option<ActionSheet>, bottom: f64) -> Element {
    // One template open or closed, for the reason a menu level has one.
    let title_id = use_hook(|| format!("unit-{}", next_id()));
    let display = if sheet.is_some() { "flex" } else { "none" };
    let s = sheet.unwrap_or_else(|| ActionSheet::new(Vec::new()));
    rsx! {
        div { class: "unit-actions-place", style: "display: {display}; padding-bottom: {bottom + 8.0}px",
            div { class: "unit-actions", role: "dialog", "aria-modal": "true",
                "aria-labelledby": s.title.is_some().then(|| title_id.clone()),
                onpointerdown: move |e: PointerEvent| e.stop_propagation(),
                div { class: "unit-actions-group", role: "menu",
                    if s.title.is_some() || s.message.is_some() {
                        div { class: "unit-actions-head",
                            if let Some(t) = &s.title {
                                div { class: "unit-actions-title", id: "{title_id}", "{t}" }
                            }
                            if let Some(m) = &s.message {
                                div { class: "unit-actions-message", "{m}" }
                            }
                        }
                    }
                    for (i, a) in s.actions.iter().cloned().enumerate() {
                        {action_view(unit, a, s.hot == Some(i))}
                    }
                }
                button {
                    class: if s.hot == Some(s.actions.len()) { "unit-actions-cancel hot" } else { "unit-actions-cancel" },
                    r#type: "button",
                    "aria-label": "{s.cancel}",
                    onpointerdown: move |e: PointerEvent| e.stop_propagation(),
                    onclick: move |e: MouseEvent| {
                        e.stop_propagation();
                        unit.choose(None);
                    },
                    "{s.cancel}"
                }
            }
        }
    }
}

fn action_view(unit: Unit, a: SheetAction, hot: bool) -> Element {
    let ink = match () {
        _ if !a.enabled => Ink::Dim,
        _ if a.destructive => Ink::Danger,
        _ => Ink::Accent,
    };
    let class = format!(
        "unit-action{}{}{}",
        if a.destructive { " danger" } else { "" },
        if a.enabled { "" } else { " off" },
        if hot { " hot" } else { "" }
    );
    let id = a.id;
    let enabled = a.enabled;
    rsx! {
        button { key: "{id}", class, r#type: "button", role: "menuitem",
            disabled: !enabled,
            "aria-label": "{a.label}",
            onpointerdown: move |e: PointerEvent| e.stop_propagation(),
            onclick: move |e: MouseEvent| {
                e.stop_propagation();
                if enabled {
                    unit.choose(Some(id));
                }
            },
            if let Some(d) = a.icon {
                Icon { d, ink }
            }
            span { "{a.label}" }
        }
    }
}

/// The page's own field, drawn: the text, a caret, the selection.
fn field_view(f: &Field, label: &str) -> Element {
    let (before, after) = f.split();
    let class = if f.all {
        "unit-input unit-field all"
    } else {
        "unit-input unit-field"
    };
    if f.text.is_empty() {
        return rsx! {
            div { class, role: "textbox", "aria-label": "{label}",
                span { class: "unit-caret" }
                span { class: "unit-placeholder", "{f.placeholder}" }
            }
        };
    }
    rsx! {
        div { class, role: "textbox", "aria-label": "{label}",
            span { "{before}" }
            span { class: "unit-caret" }
            span { "{after}" }
        }
    }
}

#[component]
fn ToastView(unit: Unit, id: u64, toast: Toast, #[props(default)] leaving: bool) -> Element {
    let act = move |e: MouseEvent| {
        e.stop_propagation();
        let action = unit
            .layer
            .peek()
            .toasts
            .iter()
            .find(|(t, ..)| *t == id)
            .and_then(|(_, _, a)| a.clone());
        unit.dismiss(id);
        if let Some(a) = action {
            a();
        }
    };
    rsx! {
        div { class: if leaving { "unit-toast unit-leaving{toast.tone.class()}" } else { "unit-toast{toast.tone.class()}" },
            "aria-hidden": leaving.then_some("true"),
            onpointerdown: move |e: PointerEvent| {
                e.stop_propagation();
            },
            span { class: "unit-toast-message", "{toast.message}" }
            if let Some(a) = &toast.action {
                button { class: "unit-button unit-ghost", r#type: "button", onclick: act, "{a}" }
            }
            button { class: "unit-button unit-ghost unit-icon", r#type: "button",
                "aria-label": "Dismiss",
                onclick: move |e: MouseEvent| {
                    e.stop_propagation();
                    unit.dismiss(id);
                },
                Icon { d: paths::CLOSE, size: 16.0 }
            }
        }
    }
}

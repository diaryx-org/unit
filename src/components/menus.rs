//! Controls that open a menu: a button, a select, and an area with a context
//! menu — and chips, a row of choices that each toggle.
//!
//! A menu opens on the press, not the click, so it can be chosen from by
//! dragging to an item and letting go, as a Mac's can; a click that no press
//! began — Return on a browser's focused button — opens it too. Where it
//! opens is read from the pointer's event (where the element starts, in the
//! page); opened by a key, it opens where the pointer last found the
//! control.

use dioxus::html::{Key, NamedKey};
use dioxus::prelude::*;

use crate::components::button::{Variant, is_press};
use crate::components::choice::{Orientation, arrow_step};
use crate::components::hold::use_hold;
use crate::components::layout::Pane;
use crate::icon::{Icon, paths};
use crate::menu::{Entry, Item, Rect};
use crate::present::Presents;
use crate::unit::{Kind, Unit, use_focus, use_unit};

/// Where the element an event is on starts, in the page: the pointer less
/// its offset into the element.
pub fn left_top(e: &PointerEvent) -> (f64, f64) {
    let page = e.client_coordinates();
    let inside = e.element_coordinates();
    // A renderer that reports no offset gives the pointer itself.
    let ok = |v: f64| (0.0..4000.0).contains(&v);
    let x = if ok(inside.x) {
        page.x - inside.x
    } else {
        page.x
    };
    let y = if ok(inside.y) {
        page.y - inside.y
    } else {
        page.y
    };
    (x, y)
}

/// A control that opens a menu, and where.
#[derive(Clone, Copy)]
struct Opener {
    unit: Unit,
    /// Where the control starts, as the pointer last found it.
    at: CopyValue<Option<(f64, f64)>>,
    /// A press opened the menu, and the click that ends it opens nothing.
    pressed: CopyValue<bool>,
    /// The press under way is a finger's, which opens nothing until it
    /// lifts where it came down: its tap's click opens the menu.
    finger: CopyValue<bool>,
    /// The control's focus id, which the menu is read as opened by.
    owner: CopyValue<u64>,
    /// The control's element, and its box in the window as the renderer
    /// last gave it: what a menu opens under and pours out of.
    mounted: CopyValue<Option<std::rc::Rc<MountedData>>>,
    rect: CopyValue<Option<Rect>>,
    /// Where the pointer was last seen on the control, in the window.
    point: CopyValue<Option<(f64, f64)>>,
    /// The pane of glass or the bar the control sits in, if it is in one,
    /// and its box as the renderer last gave it.
    pane: CopyValue<Option<Pane>>,
    pane_rect: CopyValue<Option<Rect>>,
}

/// How far a menu stands off the control that opened it where both are
/// glass, in CSS pixels: two panes at rest do not touch.
pub const MENU_GAP: f64 = 8.0;

impl Opener {
    fn new(unit: Unit) -> Self {
        Self {
            unit,
            at: CopyValue::new(None),
            pressed: CopyValue::new(false),
            finger: CopyValue::new(false),
            owner: CopyValue::new(0),
            mounted: CopyValue::new(None),
            rect: CopyValue::new(None),
            point: CopyValue::new(None),
            pane: CopyValue::new(None),
            pane_rect: CopyValue::new(None),
        }
    }

    fn seen(&self, e: &PointerEvent) {
        self.at.clone().set(Some(left_top(e)));
        let p = e.client_coordinates();
        self.point.clone().set(Some((p.x, p.y)));
    }

    /// Ask the renderer where the control is, which it answers after this
    /// turn: when it is mounted, and as the pointer comes to it, so that it
    /// is known by the time a press opens the menu.
    fn measure(&self) {
        let Some(mounted) = self.mounted.peek().clone() else {
            return;
        };
        let mut rect = self.rect;
        spawn(async move {
            if let Ok(r) = mounted.get_client_rect().await
                && r.size.width > 0.0
                && r.size.height > 0.0
            {
                rect.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)));
            }
        });
        let Some(pane) = self.pane.peek().and_then(|p| p.element()) else {
            return;
        };
        let mut rect = self.pane_rect;
        spawn(async move {
            if let Ok(r) = pane.get_client_rect().await {
                rect.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)));
            }
        });
    }

    /// The pane the control at `control` sits in, where that is a bar or a
    /// pill round it: it holds the control, and is no more than twice its
    /// height. A button in a tall panel of glass is not in one: its menu
    /// opens under the button.
    fn pane_of(&self, control: Rect) -> Option<Rect> {
        let (x, y, w, h) = control;
        let (px, py, pw, ph) = (*self.pane_rect.peek())?;
        let holds =
            px <= x + 1.0 && py <= y + 1.0 && px + pw >= x + w - 1.0 && py + ph >= y + h - 1.0;
        (holds && ph <= 2.0 * h).then_some((px, py, pw, ph))
    }

    /// The control's box, where the renderer has given one that still
    /// holds: the pointer was last seen inside it. The page may have
    /// scrolled since it was asked for, and then the pointer was not.
    fn placed(&self) -> Option<Rect> {
        let (x, y, w, h) = (*self.rect.peek())?;
        match *self.point.peek() {
            Some((px, py)) => {
                let inside =
                    px >= x - 1.0 && px <= x + w + 1.0 && py >= y - 1.0 && py <= y + h + 1.0;
                inside.then_some((x, y, w, h))
            }
            None => Some((x, y, w, h)),
        }
    }

    /// Open `entries` under the control, `height` tall; with `first`, its
    /// first item highlighted, as a menu opened by a key is.
    fn open(
        &self,
        entries: Vec<Entry>,
        height: f64,
        top: Option<f64>,
        first: bool,
        pick: EventHandler<usize>,
    ) {
        // The control's own box, where the renderer has said where it is;
        // where the pointer found it to start, and a square of its height,
        // where it has not.
        let (x, y, w, h) = self.placed().unwrap_or_else(|| {
            let (x, y) = self.at.peek().unwrap_or_else(|| {
                let (w, h) = self.unit.layer.peek().viewport;
                ((w / 2.0 - 80.0).max(4.0), (h / 3.0).max(4.0))
            });
            (x, y, height, height)
        });
        // Where the theme's floats are glass the menu stands a gap off the
        // control, or off the pane it sits in, under it or over it.
        let (top, above) = match top {
            Some(top) => (top, h),
            None if self.unit.pours() => {
                let (_, cy, _, ch) = self.pane_of((x, y, w, h)).unwrap_or((x, y, w, h));
                (cy + ch + MENU_GAP, ch + 2.0 * MENU_GAP)
            }
            None => (y + h, h),
        };
        let owner = *self.owner.peek();
        // What the menu pours out of: the button, with a control's corners,
        // or the pane of glass that is its face, one that holds the button
        // and little else, with the pane's.
        let source = {
            let theme = self.unit.theme.peek();
            let metrics = theme.metrics(*self.unit.density.peek());
            let pill = self.pane.peek().is_some_and(|p| p.pill());
            match self.pane_of((x, y, w, h)) {
                Some(face) if self.unit.pours() && face.2 <= 2.0 * w && face.3 <= 2.0 * h => {
                    let round = if pill {
                        face.3 / 2.0
                    } else {
                        metrics.radius_large
                    };
                    (face, round.min(face.2.min(face.3) / 2.0))
                }
                _ => ((x, y, w, h), metrics.radius.min(w.min(h) / 2.0)),
            }
        };
        self.unit
            .open_menu_from(owner, Some(source), entries, (x, top), above, move |i| {
                pick.call(i)
            });
        if first {
            self.unit.hot_first();
        }
    }
}

/// A button that opens `entries` under itself; `onpick` is given the chosen
/// item's id. `top` is where the menu's top goes, in the page — the bottom
/// edge of the bar the button sits in, where the host knows it — and by
/// default the button's own bottom.
#[component]
pub fn MenuButton(
    entries: Vec<Entry>,
    onpick: EventHandler<usize>,
    #[props(default)] class: String,
    /// The button's height, in CSS pixels: how far below its top the menu
    /// opens, until the renderer has said where the button is; the menu
    /// then opens under the button's own bottom edge.
    #[props(default = 26.0)]
    height: f64,
    top: Option<f64>,
    label: Option<String>,
    /// An icon before the children, as [`crate::Button`]'s.
    icon: Option<&'static str>,
    #[props(default)] disabled: bool,
    /// Takes no keys, as [`crate::Button`]'s `refuses_keys`: the menu
    /// still opens on a press, and its keys are the menu's while it is open.
    #[props(default)]
    refuses_keys: bool,
    /// How it is drawn: Ghost in a toolbar, as [`crate::Button`]'s.
    #[props(default)]
    variant: Variant,
    children: Element,
) -> Element {
    let unit = use_unit();
    let opener = use_hook(|| Opener::new(unit));
    let pane = try_consume_context::<Pane>();
    opener.pane.clone().set(pane);
    let menu = entries.clone();
    let focus = use_focus(Kind::Button, move |key, _| {
        let open = is_press(key) || matches!(key, Key::Named(NamedKey::ArrowDown));
        if open && !disabled {
            opener.open(menu.clone(), height, top, true, onpick);
            return true;
        }
        false
    });
    opener.owner.clone().set(focus.id);
    // Whether its menu is open, as a memo: the layer changes with every
    // step of the pointer over an open menu, and a button whose menu did
    // not open or close is not drawn again for it.
    let id = focus.id;
    let expanded = use_memo(move || unit.layer.read().menu_owner() == Some(id));
    let expanded = expanded();
    let entries2 = entries.clone();
    rsx! {
        button {
            class: "unit-button unit-menu-button{variant.class()}{focus.class()} {class}",
            r#type: "button",
            disabled,
            "aria-haspopup": "menu",
            "aria-expanded": if expanded { "true" } else { "false" },
            "aria-label": label,
            tabindex: refuses_keys.then_some("-1"),
            onmounted: move |e: MountedEvent| {
                opener.mounted.clone().set(Some(e.data()));
                opener.measure();
            },
            onpointerenter: move |e: PointerEvent| {
                opener.seen(&e);
                opener.measure();
            },
            onpointermove: move |e: PointerEvent| opener.seen(&e),
            // Focus left where it was, as `Button`'s `refuses_keys` leaves it.
            onmousedown: move |e: MouseEvent| if refuses_keys { e.prevent_default() },
            onpointerdown: move |e: PointerEvent| {
                if refuses_keys {
                    focus.press_refused();
                } else {
                    focus.press();
                }
                if disabled {
                    return;
                }
                // Not cancelled: a browser focuses the button on the
                // `mousedown` a cancelled press never sends, and its keys
                // reach the page from there.
                opener.seen(&e);
                opener.measure();
                // A finger may be setting off to scroll what the control is
                // in, a toolbar say: the menu waits for its tap.
                let finger = e.pointer_type() == "touch";
                opener.finger.clone().set(finger);
                if finger {
                    return;
                }
                opener.pressed.clone().set(true);
                opener.open(entries.clone(), height, top, false, onpick);
            },
            onfocus: move |_| if !refuses_keys { focus.dom_focus() },
            onblur: move |_| focus.dom_blur(),
            onclick: move |e: MouseEvent| {
                e.stop_propagation();
                if refuses_keys {
                    // Blitz focuses what a click lands on as the click's
                    // default action.
                    e.prevent_default();
                }
                if std::mem::take(&mut *opener.pressed.clone().write()) || disabled {
                    return;
                }
                // Opened by a key, its first item is highlighted; by a tap,
                // none is.
                let key = !std::mem::take(&mut *opener.finger.clone().write());
                opener.open(entries2.clone(), height, top, key, onpick);
            },
            if let Some(d) = icon {
                Icon { d, ink: variant.ink(disabled) }
            }
            {children}
        }
    }
}

/// One of a list of options, as a select or chips show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub label: String,
    /// A style for its label: a font's chip in that font.
    pub style: Option<String>,
    /// A colour's dot before a chip's label, a CSS colour: the circle or
    /// the ink it names.
    pub dot: Option<String>,
    /// A few words after a chip's label, a count: how many it holds. Read
    /// after the label.
    pub badge: Option<String>,
}

impl Choice {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            style: None,
            dot: None,
            badge: None,
        }
    }

    pub fn dot(mut self, colour: impl Into<String>) -> Self {
        self.dot = Some(colour.into());
        self
    }

    pub fn badge(mut self, text: impl Into<String>) -> Self {
        self.badge = Some(text.into());
        self
    }

    pub fn styled(mut self, style: impl Into<String>) -> Self {
        self.style = Some(style.into());
        self
    }
}

impl<S: Into<String>> From<S> for Choice {
    fn from(s: S) -> Self {
        Choice::new(s)
    }
}

/// A select: the chosen option's label, and a menu of them all, ticked at
/// the chosen one. `onpick` is given the index chosen.
#[component]
pub fn Select(
    choices: Vec<Choice>,
    selected: Option<usize>,
    onpick: EventHandler<usize>,
    /// What it chooses, for assistive tech; the chosen label follows it.
    label: Option<String>,
    #[props(default = 24.0)] height: f64,
    #[props(default)] disabled: bool,
) -> Element {
    let shown = selected
        .and_then(|i| choices.get(i))
        .map_or(String::new(), |c| c.label.clone());
    let entries: Vec<Entry> = choices
        .iter()
        .enumerate()
        .map(|(i, c)| {
            Item::new(i, c.label.clone())
                .checked(selected == Some(i))
                .into()
        })
        .collect();
    let name = match &label {
        Some(l) => format!("{l}: {shown}"),
        None => shown.clone(),
    };
    rsx! {
        MenuButton { class: "unit-select", entries, onpick, height, label: name, disabled,
            span { class: "unit-select-label", "{shown}" }
            span { class: "unit-select-arrows", "aria-hidden": "true",
                Icon { d: paths::CHEVRON_DOWN, size: 14.0 }
            }
        }
    }
}

/// An area whose context menu is `entries`: opened by the secondary button,
/// a two-finger click, or a finger held on it ([`crate::LongPress`]'s
/// hold), at the pointer. `onopen` is called first, with where, so the page
/// can choose what the menu holds.
///
/// Where the page asks for the system's menus
/// ([`Presents::System`](crate::Presents)) it is the system's own, if the
/// host can show one.
#[component]
pub fn ContextMenu(
    entries: Vec<Entry>,
    onpick: EventHandler<usize>,
    onopen: Option<EventHandler<(f64, f64)>>,
    /// Who draws it, over what the page says: unit, for a menu whose colours
    /// or palette the system's has no place for.
    presents: Option<Presents>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let unit = use_unit();
    let menu = entries.clone();
    let open = move |(x, y): (f64, f64), entries: Vec<Entry>| {
        if let Some(o) = onopen {
            o.call((x, y));
        }
        unit.open_context_menu(entries, (x, y), presents, move |i| onpick.call(i));
    };
    let hold = use_hold(move |at| open(at, menu.clone()));
    rsx! {
        div { class: "unit-context {class}",
            oncontextmenu: move |e: MouseEvent| {
                e.prevent_default();
                e.stop_propagation();
                // The browser's own long press, after ours opened it.
                if hold.held() {
                    return;
                }
                let p = e.client_coordinates();
                open((p.x, p.y), entries.clone());
            },
            onpointerdown: move |e: PointerEvent| hold.down(&e),
            onpointermove: move |e: PointerEvent| hold.moved(&e),
            onpointerup: move |e: PointerEvent| hold.up(&e),
            onpointercancel: move |e: PointerEvent| hold.up(&e),
            onclick: move |e: MouseEvent| {
                if hold.take_held() {
                    e.stop_propagation();
                }
            },
            {children}
        }
    }
}

/// Chips: each option a pill that toggles, the ones `on` says lit; with
/// `single`, a choice of one of them, a radio group drawn as pills.
/// `onpick` is given the index pressed, or the arrows moved to.
#[component]
pub fn Chips(
    choices: Vec<Choice>,
    on: Vec<bool>,
    onpick: EventHandler<usize>,
    label: Option<String>,
    /// One of them chosen at a time: read as a radio group, one stop for Tab,
    /// the arrows, Home and End moving the choice, as a radio group's do.
    /// The page keeps `on` true for the one chosen alone.
    #[props(default)]
    single: bool,
) -> Element {
    let n = choices.len();
    let chosen = on.iter().position(|&o| o);
    let focus = use_focus(Kind::Widget, move |key, _| {
        if !single {
            return false;
        }
        match arrow_step(key, chosen, n, Orientation::Horizontal) {
            Some(i) => {
                if Some(i) != chosen {
                    onpick.call(i);
                }
                true
            }
            None => false,
        }
    });
    if single {
        return rsx! {
            div { class: "unit-chips{focus.class()}", role: "radiogroup", "aria-label": label,
                tabindex: "0",
                onpointerdown: move |_| focus.press(),
                onfocus: move |_| focus.dom_focus(),
                onblur: move |_| focus.dom_blur(),
                for (i, c) in choices.into_iter().enumerate() {
                    Chip { key: "{i}", choice: c, on: on.get(i).copied().unwrap_or(false), radio: true,
                           onpress: move |_| if chosen != Some(i) { onpick.call(i) } }
                }
            }
        };
    }
    rsx! {
        div { class: "unit-chips", role: "group", "aria-label": label,
            for (i, c) in choices.into_iter().enumerate() {
                Chip { key: "{i}", choice: c, on: on.get(i).copied().unwrap_or(false),
                       onpress: move |_| onpick.call(i) }
            }
        }
    }
}

#[component]
fn Chip(
    choice: Choice,
    on: bool,
    /// One of a single choice: a radio button, its group the stop for Tab
    /// and the keys.
    #[props(default)]
    radio: bool,
    onpress: EventHandler<()>,
) -> Element {
    let focus = use_focus(Kind::Button, move |key, _| {
        if is_press(key) {
            onpress.call(());
            return true;
        }
        false
    });
    let marked = if choice.dot.is_some() || choice.badge.is_some() {
        " unit-marked"
    } else {
        ""
    };
    let ring = focus.class();
    let pressed = on;
    let on = if on { " on" } else { "" };
    rsx! {
        button {
            class: "unit-chip{on}{marked}{ring}",
            r#type: "button",
            role: radio.then_some("radio"),
            "aria-pressed": (!radio).then_some(if pressed { "true" } else { "false" }),
            "aria-checked": radio.then_some(if pressed { "true" } else { "false" }),
            tabindex: radio.then_some("-1"),
            "aria-label": choice.badge.as_ref().map(|b| format!("{}, {b}", choice.label)),
            style: choice.style.clone().unwrap_or_default(),
            // The group has the keys, for its arrows; a chip has none.
            onpointerdown: move |_| if !radio { focus.press() },
            onfocus: move |_| if !radio { focus.dom_focus() },
            onblur: move |_| focus.dom_blur(),
            onclick: move |e: MouseEvent| {
                e.stop_propagation();
                onpress.call(());
            },
            if let Some(c) = &choice.dot {
                span { class: "unit-chip-dot", "aria-hidden": "true", style: "background: {c}" }
            }
            "{choice.label}"
            if let Some(b) = &choice.badge {
                span { class: "unit-chip-badge", "{b}" }
            }
        }
    }
}

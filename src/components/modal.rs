//! A modal with content of the page's own — a form, a settings pane — over
//! the page, centred or as a sheet from the bottom: on a phone, as its
//! sheets are, and in the middle of a wider window ([`Placement`]).
//!
//! It is drawn where the page puts it, not in the overlay, so its content
//! keeps its hooks and its place in the page's tree. It can be in the tree
//! from the first frame, shown and hidden, or put there only while it is
//! open (an app that mounts each sheet on demand): the gallery's tests lay
//! out both under Blitz. Escape closes the topmost one open, through the
//! page's keys.
//!
//! It keeps clear of the window's safe area and the soft keyboard, as the
//! host sets them ([`Unit::set_insets`](crate::Unit::set_insets),
//! [`Unit::set_keyboard`](crate::Unit::set_keyboard)): a sheet sits on the
//! keyboard's top edge while it is up. A sheet is dragged down by its
//! grabber or its title bar to close, as a phone's is: the pointer's moves
//! are followed wherever they go on the page, since the scrim under the
//! sheet covers it all.
//!
//! Its grabber and title bar stay at its top while what is under them
//! scrolls (`.unit-modal-scroll`), so Done and Cancel are always in reach.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::button::Variant;
use crate::theme::Density;
use crate::unit::{next_id, use_unit};
use crate::{Button, Icon, Ink, icon::paths};

/// Where a modal sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Placement {
    /// In the middle of the page.
    #[default]
    Center,
    /// A sheet where a sheet suits the window, and else in the middle: along
    /// the bottom, full width, on a window narrower than [`COMPACT`] (a
    /// phone held upright), and a card in the middle of a wider one or of a
    /// touch screen held sideways and shorter than [`SHORT`], where a sheet
    /// the whole width would be cut by the short screen ([`sheet_suits`]).
    Sheet,
    /// Along the bottom, full width, whatever the window: a sheet that does
    /// not adapt.
    BottomSheet,
}

pub use crate::window::{SHORT, WIDE as COMPACT};

/// Whether a [`Placement::Sheet`] sits along the bottom of a window
/// `viewport` (width, height) at `density`: below [`COMPACT`] wide, unless
/// a touch screen held sideways and shorter than [`SHORT`]. With no size
/// known (0 × 0, where the host has not set it), a finger's density gets the
/// sheet and a pointer's the card.
pub fn sheet_suits(viewport: (f64, f64), density: Density) -> bool {
    let (w, h) = viewport;
    let touch = density == Density::Touch;
    if w <= 0.0 || h <= 0.0 {
        return touch;
    }
    let sideways = touch && h < SHORT && w > h;
    w < COMPACT && !sideways
}

/// How far a sheet is dragged down before letting go closes it, in CSS
/// pixels.
pub const DISMISS: f64 = 90.0;

/// A modal over the page while `open`. `onclose` is called when it asks to
/// close — Escape, a press on the scrim, its close button or Cancel, a
/// sheet dragged down — and the page sets `open` false.
///
/// With `cancel` or `done` its title bar is a phone's: Cancel at the left,
/// the title in the middle, Done at the right, which calls `ondone`. With
/// neither, a close button at the right, unless `close_button` is false:
/// while something it started runs, and is not to be closed by a press.
///
/// [`Placement::Sheet`] is a sheet on a phone and a card in the middle of a
/// wider window, `width` wide, as the window's size and density say
/// ([`sheet_suits`]); [`Placement::BottomSheet`] is a sheet everywhere.
/// `max_height` is how much of the height it may take, as a fraction.
#[component]
pub fn Modal(
    open: bool,
    onclose: EventHandler<()>,
    title: String,
    #[props(default)] placement: Placement,
    /// Its width, in CSS pixels, where the page has room.
    #[props(default = 440.0)]
    width: f64,
    /// The label of a button at the title bar's left that closes it.
    cancel: Option<String>,
    /// The label of a button at the title bar's right that finishes.
    done: Option<String>,
    ondone: Option<EventHandler<()>>,
    /// Whether a sheet closes when dragged down.
    #[props(default = true)]
    draggable: bool,
    /// Whether its title bar has a close button, with no `cancel` or `done`.
    #[props(default = true)]
    close_button: bool,
    /// How much of the height it may take, as a fraction.
    #[props(default = 1.0)]
    max_height: f64,
    /// Buttons along its bottom.
    actions: Option<Element>,
    /// A class of the page's own on the layer it sits in, which covers the
    /// page: for the page's styles of what is inside it.
    #[props(default)]
    class: String,
    children: Element,
) -> Element {
    let unit = use_unit();
    let id = use_hook(next_id);
    // Escape closes the topmost modal open: each says so as it opens and
    // closes, and the last to open is first.
    let close: Rc<dyn Fn()> = Rc::new(move || onclose.call(()));
    unit.modal(id, open.then_some(close));
    use_drop(move || unit.modal(id, None));
    // Where a drag of the sheet began, and how far down it has come.
    let mut drag = use_signal(|| None::<(f64, f64)>);
    if !open && drag.peek().is_some() {
        drag.set(None);
    }

    // The page's size alone, as a memo: the layer changes with every step
    // of the pointer over a menu, and this is not drawn again for that.
    let viewport = use_memo(move || unit.layer.read().viewport)();
    let sheet = match placement {
        Placement::Center => false,
        Placement::Sheet => sheet_suits(viewport, *unit.density.peek()),
        Placement::BottomSheet => true,
    };
    let drags = sheet && draggable;
    let (safe, keyboard) = unit.edges();
    let display = if open { "flex" } else { "none" };
    let (place, panel) = if sheet {
        ("unit-modal-place unit-sheet-place", "unit-modal unit-sheet")
    } else {
        ("unit-modal-place", "unit-modal")
    };
    let tall = format!("max-height: {}%", max_height * 100.0);
    // The place keeps the panel off the status bar, and a sheet on the
    // keyboard's top edge; the padding under what a sheet scrolls keeps its
    // end off the home indicator, which the keyboard covers while it is up.
    let place_style = if sheet {
        format!(
            "display: {display}; padding: {}px 0px {keyboard}px 0px",
            safe.top + 16.0
        )
    } else {
        format!(
            "display: {display}; padding: {}px {}px {}px {}px",
            safe.top + 16.0,
            safe.right + 16.0,
            safe.bottom.max(keyboard) + 16.0,
            safe.left + 16.0
        )
    };
    let dy = drag().map_or(0.0, |(_, dy)| dy);
    let scroll_style = sheet.then(|| {
        let bottom = if keyboard > 0.0 { 0.0 } else { safe.bottom };
        format!("padding-bottom: {}px", bottom + 16.0)
    });
    let panel_style = if sheet {
        format!(
            "{tall}; width: 100%; padding-left: {}px; padding-right: {}px; transform: translateY({dy}px)",
            safe.left + 16.0,
            safe.right + 16.0
        )
    } else {
        format!("{tall}; width: {width}px")
    };
    let phone_bar = cancel.is_some() || done.is_some();
    let start = move |e: PointerEvent| {
        if drags {
            drag.clone().set(Some((e.client_coordinates().y, 0.0)));
        }
    };
    rsx! {
        div { class: "{place} {class}", style: "{place_style}",
            onpointerdown: move |e: PointerEvent| {
                e.stop_propagation();
                onclose.call(());
            },
            onpointermove: move |e: PointerEvent| {
                let began = *drag.peek();
                if let Some((y0, _)) = began {
                    let dy = (e.client_coordinates().y - y0).max(0.0);
                    drag.set(Some((y0, dy)));
                }
            },
            onpointerup: move |e: PointerEvent| {
                if let Some((_, dy)) = drag.take() {
                    e.stop_propagation();
                    if dy > DISMISS {
                        onclose.call(());
                    }
                }
            },
            onpointercancel: move |_| drag.set(None),
            // The page under the scrim stays where it is; the panel's own
            // content scrolls, and its wheel stops there.
            onwheel: move |e: WheelEvent| {
                e.prevent_default();
                e.stop_propagation();
            },
            div {
                class: "{panel}",
                onwheel: move |e: WheelEvent| e.stop_propagation(),
                style: "{panel_style}",
                role: "dialog",
                "aria-modal": "true",
                "aria-labelledby": "unit-{id}",
                onpointerdown: move |e: PointerEvent| {
                    e.stop_propagation();
                    unit.pressed_root();
                },
                if sheet {
                    div { class: "unit-sheet-grabber", "aria-hidden": "true",
                        onpointerdown: move |e: PointerEvent| {
                            e.stop_propagation();
                            unit.pressed_root();
                            start(e);
                        },
                        div { class: "unit-sheet-grabber-bar" }
                    }
                }
                div {
                    class: if phone_bar { "unit-modal-head unit-phone-bar" } else { "unit-modal-head" },
                    onpointerdown: move |e: PointerEvent| {
                        e.stop_propagation();
                        unit.pressed_root();
                        start(e);
                    },
                    if phone_bar {
                        div { class: "unit-modal-side",
                            if let Some(c) = cancel {
                                Button { variant: Variant::Ghost, onpress: move |_| onclose.call(()), "{c}" }
                            }
                        }
                        div { class: "unit-dialog-title", id: "unit-{id}", "{title}" }
                        div { class: "unit-modal-side unit-modal-end",
                            if let Some(d) = done {
                                Button { variant: Variant::Ghost, class: "unit-done",
                                         onpress: move |_| if let Some(f) = ondone { f.call(()) }, "{d}" }
                            }
                        }
                    } else {
                        div { class: "unit-dialog-title", id: "unit-{id}", "{title}" }
                        if close_button { button { class: "unit-button unit-ghost unit-icon", r#type: "button",
                            "aria-label": "Close",
                            onpointerdown: move |e: PointerEvent| e.stop_propagation(),
                            onclick: move |e: MouseEvent| {
                                e.stop_propagation();
                                onclose.call(());
                            },
                            Icon { d: paths::CLOSE, ink: Ink::Dim, size: 14.0 }
                        } }
                    }
                }
                div { class: "unit-modal-scroll", style: scroll_style,
                    div { class: "unit-modal-body", {children} }
                    if let Some(a) = actions {
                        div { class: "unit-dialog-buttons", {a} }
                    }
                }
            }
        }
    }
}

/// How one of an [`Alert`]'s buttons is drawn, and where it goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionStyle {
    #[default]
    Default,
    /// Leaves things as they are. It is first of two buttons and last of
    /// more, and Escape presses it.
    Cancel,
    /// Destroys something.
    Destructive,
}

/// One of an [`Alert`]'s buttons.
#[derive(Clone, Debug, PartialEq)]
pub struct AlertAction {
    pub label: String,
    pub style: ActionStyle,
    /// The one the alert most expects, drawn in the accent.
    pub preferred: bool,
    pub enabled: bool,
}

impl AlertAction {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            style: ActionStyle::Default,
            preferred: false,
            enabled: true,
        }
    }

    pub fn cancel(label: impl Into<String>) -> Self {
        Self {
            style: ActionStyle::Cancel,
            ..Self::new(label)
        }
    }

    pub fn destructive(label: impl Into<String>) -> Self {
        Self {
            style: ActionStyle::Destructive,
            ..Self::new(label)
        }
    }

    pub fn preferred(self) -> Self {
        Self {
            preferred: true,
            ..self
        }
    }

    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }
}

/// The order an alert's buttons are drawn in: as given, but Cancel first of
/// two and last of more.
fn arranged(actions: &[AlertAction]) -> Vec<usize> {
    let cancels = |i: &usize| actions[*i].style == ActionStyle::Cancel;
    let mut order: Vec<usize> = (0..actions.len()).collect();
    if actions.len() == 2 {
        order.sort_by_key(|i| !cancels(i));
    } else {
        order.sort_by_key(cancels);
    }
    order
}

/// A question over the page while `open`, or something it has to say, with
/// as many buttons as it has answers: `onaction` is given which of
/// `actions` was pressed, and the page sets `open` false. A press beside it
/// does nothing; Escape presses its Cancel, if it has one.
///
/// A question with one answer and Cancel, or one that asks for a line of
/// text, can be asked from anywhere with no element of its own:
/// [`Unit::open_dialog`](crate::Unit::open_dialog).
#[component]
pub fn Alert(
    open: bool,
    title: Option<String>,
    message: Option<String>,
    actions: Vec<AlertAction>,
    onaction: EventHandler<usize>,
) -> Element {
    let unit = use_unit();
    let id = use_hook(next_id);
    let cancel = actions
        .iter()
        .position(|a| a.style == ActionStyle::Cancel && a.enabled);
    let close: Rc<dyn Fn()> = Rc::new(move || {
        if let Some(i) = cancel {
            onaction.call(i);
        }
    });
    unit.modal(id, open.then_some(close));
    use_drop(move || unit.modal(id, None));
    let (safe, keyboard) = unit.edges();
    let style = format!(
        "display: {}; padding: {}px {}px {}px {}px",
        if open { "flex" } else { "none" },
        safe.top + 16.0,
        safe.right + 16.0,
        safe.bottom.max(keyboard) + 16.0,
        safe.left + 16.0
    );
    let stacked = if actions.len() > 2 {
        " unit-stacked"
    } else {
        ""
    };
    let alone = if title.is_none() { " unit-alone" } else { "" };
    let (named, told) = (title.is_some(), message.is_some());
    rsx! {
        div { class: "unit-modal-place", style,
            onpointerdown: move |e: PointerEvent| e.stop_propagation(),
            onwheel: move |e: WheelEvent| {
                e.prevent_default();
                e.stop_propagation();
            },
            div { class: "unit-dialog unit-alert", role: "alertdialog", "aria-modal": "true",
                "aria-labelledby": if named { "unit-{id}" } else { "unit-{id}-message" },
                "aria-describedby": (named && told).then(|| format!("unit-{id}-message")),
                if let Some(t) = title {
                    div { class: "unit-dialog-title", id: "unit-{id}", "{t}" }
                }
                if let Some(m) = message {
                    div { class: "unit-dialog-message{alone}", id: "unit-{id}-message", "{m}" }
                }
                div { class: "unit-dialog-buttons{stacked}",
                    for i in arranged(&actions) {
                        Button { key: "{i}",
                            variant: match (actions[i].style, actions[i].preferred) {
                                (ActionStyle::Destructive, _) => Variant::Danger,
                                (_, true) => Variant::Primary,
                                _ => Variant::Default,
                            },
                            disabled: !actions[i].enabled,
                            onpress: move |_| onaction.call(i),
                            "{actions[i].label}"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_is_first_of_two_buttons_and_last_of_three() {
        let (ok, no, gone) = (
            AlertAction::new("OK"),
            AlertAction::cancel("Cancel"),
            AlertAction::destructive("Delete"),
        );
        assert_eq!(arranged(&[ok.clone(), no.clone()]), [1, 0]);
        assert_eq!(arranged(&[gone, no, ok]), [0, 2, 1]);
    }

    #[test]
    fn a_sheet_suits_a_phone_held_upright_and_nothing_wider() {
        let touch = Density::Touch;
        let pointer = Density::Regular;
        assert!(sheet_suits((390.0, 844.0), touch), "a phone upright");
        assert!(!sheet_suits((844.0, 390.0), touch), "held sideways");
        assert!(
            !sheet_suits((600.0, 390.0), touch),
            "sideways, if narrow too"
        );
        assert!(!sheet_suits((1024.0, 1366.0), touch), "a tablet");
        assert!(!sheet_suits((1200.0, 800.0), pointer), "a desktop");
        assert!(sheet_suits((500.0, 800.0), pointer), "a narrow window");
        // With no size known, the density says.
        assert!(sheet_suits((0.0, 0.0), touch));
        assert!(!sheet_suits((0.0, 0.0), pointer));
    }
}

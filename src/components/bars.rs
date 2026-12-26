//! A phone's bars, and a desktop's sidebar tree: a navigation bar along the
//! top (back, a title, actions), a tab bar along the bottom (a few places,
//! each an icon and a word), and a tree of rows that open and close.
//!
//! The bars keep clear of the window's safe area as the host sets it
//! ([`Unit::set_insets`](crate::Unit::set_insets)): the navigation bar
//! below the status bar, the tab bar above the home indicator, each with its
//! ground drawn under them.

use dioxus::html::{Key, NamedKey};
use dioxus::prelude::*;

use crate::Button;
use crate::components::button::{Variant, is_press};
use crate::icon::{Icon, Ink, paths};
use crate::lens::{DragField, Fit, LensGlass, LensLabel, use_choosing};
use crate::unit::{Kind, use_focus};

/// A bar along the top: a back button at the left, labelled by where it
/// goes back to, and with `onforward` a forward button beside it, as a
/// desktop's history has; the title in the middle (a button with `ontitle`:
/// a rename, a picker), and `trailing` at the right — a page's own buttons.
#[component]
pub fn NavBar(
    title: String,
    back: Option<String>,
    onback: Option<EventHandler<()>>,
    /// Where the forward button goes, for its name: "Forward to Entries".
    forward: Option<String>,
    onforward: Option<EventHandler<()>>,
    ontitle: Option<EventHandler<()>>,
    leading: Option<Element>,
    trailing: Option<Element>,
    #[props(default)] class: String,
) -> Element {
    let safe = crate::components::frame::use_safe();
    // A menu one of its buttons opens stands clear of the bar.
    let pane = crate::components::layout::use_pane(true);
    rsx! {
        div { class: "unit-navbar {class}", role: "toolbar", "aria-label": "{title}",
            onmounted: move |e: MountedEvent| pane.mounted(e.data()),
            // The safe area above it is the style sheet's to place: inside a
            // bar that fills the edge, over one that floats.
            style: "--unit-safe-top: {safe.top}px; padding-left: {safe.left + 4.0}px; padding-right: {safe.right + 4.0}px",
            div { class: "unit-navbar-row",
                div { class: "unit-navbar-side",
                    if let Some(b) = back {
                        Button { variant: Variant::Ghost, class: "unit-back", icon: paths::CHEVRON_LEFT,
                                 label: "Back to {b}",
                                 onpress: move |_| if let Some(f) = onback { f.call(()) },
                                 // A box with nothing in it, then the
                                 // word: a line may break between them.
                                 span { class: "unit-back-label",
                                        span {}
                                        span { "{b}" } } }
                    }
                    if let Some(f) = onforward {
                        Button { variant: Variant::Ghost, class: "unit-icon", icon: paths::CHEVRON_RIGHT,
                                 label: match &forward { Some(to) => format!("Forward to {to}"), None => "Forward".to_string() },
                                 onpress: move |_| f.call(()) }
                    }
                    {leading}
                }
                if let Some(f) = ontitle {
                    Button { variant: Variant::Ghost, class: "unit-navbar-title", onpress: move |_| f.call(()),
                             span { "{title}" } }
                } else {
                    div { class: "unit-navbar-title", role: "heading", "aria-level": "1", "{title}" }
                }
                div { class: "unit-navbar-side unit-navbar-end", {trailing} }
            }
        }
    }
}

/// One place a [`TabBar`] goes to: an icon over a word.
#[derive(Clone, Debug, PartialEq)]
pub struct BarItem {
    pub label: String,
    /// A path for [`Icon`].
    pub icon: &'static str,
}

impl BarItem {
    pub fn new(label: impl Into<String>, icon: &'static str) -> Self {
        Self {
            label: label.into(),
            icon,
        }
    }
}

/// A bar along the bottom of a few places, the `selected` one lit; read as
/// tabs. `onchange` is given the place pressed. The arrows move along it
/// while it has the keys. `trailing` is a button of the page's own at its
/// end, apart from the places: a new entry's.
#[component]
pub fn TabBar(
    items: Vec<BarItem>,
    selected: usize,
    onchange: EventHandler<usize>,
    label: Option<String>,
    trailing: Option<Element>,
    #[props(default)] class: String,
) -> Element {
    let safe = crate::components::frame::use_safe();
    let n = items.len();
    let focus = use_focus(Kind::Widget, move |key, _| {
        let to = match key {
            Key::Named(NamedKey::ArrowRight) => (selected + 1).min(n.saturating_sub(1)),
            Key::Named(NamedKey::ArrowLeft) => selected.saturating_sub(1),
            _ => return false,
        };
        if to != selected {
            onchange.call(to);
        }
        true
    });
    let choosing = use_choosing(Fit {
        // Past its place's sides by 4 each, over its neighbours', and short of
        // the bar's edges by as much.
        inset: (-8.0, 8.0),
        radius: f64::INFINITY,
        by: (20.0, 18.0),
        anywhere: true,
    });
    let lens = choosing.lens;
    let shown = choosing.shown(Some(selected));
    // On glass the places not chosen are in the text's colour, as legible as
    // the page lets them be, and a bar is no longer than its places need.
    let unlit = if crate::unit::use_unit().theme.peek().shape.floats_glass() {
        Ink::Text
    } else {
        Ink::Dim
    };
    let hugs = if trailing.is_none() {
        " unit-tabbar-hugs"
    } else {
        ""
    };
    rsx! {
        div { class: "unit-tabbar{hugs} {class}",
            style: "--unit-tabs: {n}; --unit-safe-bottom: {safe.bottom}px; padding-left: {safe.left}px; padding-right: {safe.right}px",
          // The bar's pane is beside its tabs and not round them: glass over
          // glass sees what is in the same layer, and the lens is to see the
          // page through the bar.
          div { class: "unit-tabbar-pane", "aria-hidden": "true" }
          div { class: "unit-tabbar-tabs{focus.class()}", role: "tablist", "aria-label": label,
            tabindex: "0",
            onmounted: move |e: MountedEvent| choosing.row.root(e),
            onpointerdown: move |e: PointerEvent| {
                focus.press();
                choosing.down(&e, n, Some(selected));
            },
            onpointermove: move |e: PointerEvent| {
                choosing.moved(&e, Some(selected), |i| onchange.call(i));
            },
            onpointerup: move |_| choosing.up(Some(selected), |i| onchange.call(i)),
            onpointercancel: move |_| choosing.cancel(Some(selected)),
            onpointerleave: move |_| choosing.cancel(Some(selected)),
            onfocus: move |_| focus.dom_focus(),
            onblur: move |_| focus.dom_blur(),
            // No face for the lens to settle into: a tab at rest has none, and
            // one that came in as the lens went would vanish with it.
            for (i, item) in items.into_iter().enumerate() {
                div { key: "{i}",
                    class: match shown == Some(i) {
                        // The lens has the colour while it is up.
                        true if lens.lit() => "unit-tabbar-item on unit-tabbar-left",
                        true => "unit-tabbar-item on",
                        false => "unit-tabbar-item",
                    },
                    role: "tab",
                    "aria-selected": if i == selected { "true" } else { "false" },
                    "aria-label": "{item.label}",
                    onmounted: move |e: MountedEvent| choosing.row.mounted(i, e),
                    onclick: move |e: MouseEvent| {
                        e.stop_propagation();
                        if choosing.clicked(i, Some(selected)) {
                            onchange.call(i);
                        }
                    },
                    // While the lens is up it is what lights a place.
                    LensLabel { lens, at: choosing.place(i), grow: 0.16, class: "unit-tabbar-face",
                        copy: rsx! {
                            Icon { d: item.icon, ink: Ink::Accent, size: 24.0 }
                            span { class: "unit-tabbar-label unit-tabbar-lit", "{item.label}" }
                        },
                        Icon { d: item.icon, ink: if shown == Some(i) && !lens.lit() { Ink::Accent } else { unlit }, size: 24.0 }
                        span { class: if lens.lit() { "unit-tabbar-label unit-tabbar-unlit" } else { "unit-tabbar-label" }, "{item.label}" }
                    }
                }
            }
            LensGlass { lens }
            DragField { on: choosing.dragging() }
          }
            if let Some(t) = trailing {
                div { class: "unit-tabbar-trailing", {t} }
            }
        }
    }
}

/// A tree of rows: a sidebar's folders. Its rows are [`TreeRow`]s.
#[component]
pub fn Tree(label: Option<String>, #[props(default)] class: String, children: Element) -> Element {
    rsx! {
        div { class: "unit-tree {class}", role: "tree", "aria-label": label, {children} }
    }
}

/// One row of a [`Tree`], `depth` levels in. With `expanded` it has rows
/// under it, shown or not, and an arrow that opens and closes it
/// (`ontoggle`, given the new state); the page draws the rows under it when
/// it is open, after it. `onpress` is pressing the row itself.
///
/// `leading` is drawn before the label in place of an icon (a colour mark),
/// `detail` after it, dim (a count). `onmenu` is the row's menu: a
/// right-click, or the Menu key or Shift-F10 once the row has the keys.
#[component]
pub fn TreeRow(
    label: String,
    #[props(default)] depth: usize,
    expanded: Option<bool>,
    #[props(default)] selected: bool,
    icon: Option<&'static str>,
    leading: Option<Element>,
    detail: Option<String>,
    onpress: EventHandler<()>,
    ontoggle: Option<EventHandler<bool>>,
    onmenu: Option<EventHandler<()>>,
) -> Element {
    let toggle = move |to: bool| {
        if let Some(t) = ontoggle {
            t.call(to);
        }
    };
    let focus = use_focus(Kind::Widget, move |key, mods| match key {
        _ if is_press(key) => {
            onpress.call(());
            true
        }
        Key::Named(NamedKey::ContextMenu) | Key::Named(NamedKey::F10)
            if onmenu.is_some() && (*key == Key::Named(NamedKey::ContextMenu) || mods.shift()) =>
        {
            if let Some(m) = onmenu {
                m.call(());
            }
            true
        }
        Key::Named(NamedKey::ArrowRight) if expanded == Some(false) => {
            toggle(true);
            true
        }
        Key::Named(NamedKey::ArrowLeft) if expanded == Some(true) => {
            toggle(false);
            true
        }
        _ => false,
    });
    let indent = 6.0 + depth as f64 * 16.0;
    let class = format!(
        "unit-tree-row{}{}",
        if selected { " on" } else { "" },
        focus.class()
    );
    rsx! {
        div { class, role: "treeitem", tabindex: "0",
            style: "padding-left: {indent}px",
            "aria-level": "{depth + 1}",
            "aria-expanded": expanded.map(|e| e.to_string()),
            "aria-selected": if selected { "true" } else { "false" },
            "aria-label": "{label}",
            onpointerdown: move |_| focus.press(),
            onfocus: move |_| focus.dom_focus(),
            onblur: move |_| focus.dom_blur(),
            onclick: move |e: MouseEvent| {
                e.stop_propagation();
                onpress.call(());
            },
            oncontextmenu: move |e: MouseEvent| {
                if let Some(m) = onmenu {
                    e.prevent_default();
                    e.stop_propagation();
                    m.call(());
                }
            },
            match expanded {
                Some(open) => rsx! {
                    span { class: "unit-tree-arrow", "aria-hidden": "true",
                        onclick: move |e: MouseEvent| {
                            e.stop_propagation();
                            toggle(!open);
                        },
                        Icon { d: if open { paths::CHEVRON_DOWN } else { paths::CHEVRON_RIGHT },
                               ink: if selected { Ink::AccentText } else { Ink::Dim }, size: 12.0 }
                    }
                },
                None => rsx! { span { class: "unit-tree-arrow" } },
            }
            if let Some(lead) = leading {
                span { class: "unit-tree-lead", "aria-hidden": "true", {lead} }
            } else if let Some(d) = icon {
                Icon { d, ink: if selected { Ink::AccentText } else { Ink::Accent }, size: 16.0 }
            }
            span { class: "unit-tree-label", "{label}" }
            if let Some(d) = detail {
                span { class: "unit-tree-detail", "{d}" }
            }
        }
    }
}

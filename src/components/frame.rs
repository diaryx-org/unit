//! A window's frame: a sidebar beside the page where there is room for one
//! and a dock along the bottom where there is not, bars over the page, and
//! the safe area and the keyboard kept clear of. An app says what goes in
//! each place; where the places are, and which are shown, is unit's.
//!
//! ```text
//! rsx! {
//!     UnitRoot {
//!         Frame {
//!             sidebar: rsx! { Sidebar { Tree { … } } },
//!             dock: rsx! { Dock { DockItem { label: "Shelf", icon: SHELF, onpress: … } } },
//!             top: rsx! { NavBar { title: "Shelf" } },
//!             Section { … }
//!         }
//!     }
//! }
//! ```
//!
//! The sidebar and the dock are two elements and not one list drawn two
//! ways: a sidebar has room for a tree and a month, and a dock for five
//! buttons. What they share is the frame.
//!
//! The page runs under the bars to the window's edges, so that where they
//! are glass there is something to see through them, and its content keeps
//! clear of them by [`use_room`]: the frame's own scrolling box does, and a
//! page that draws itself (an editor; `scrolls: false`) reads it.
//!
//! Under a pointer the bars are part of the window whatever the theme: flat,
//! edge to edge, ruled off from the page. Under a finger they are the
//! theme's, which where it is glass float.

use dioxus::prelude::*;

use crate::components::button::Pressable;
use crate::icon::{Icon, Ink, paths};
use crate::theme::{Density, Theme};
use crate::unit::{Insets, Unit, use_unit};
use crate::{Button, Variant};

/// How wide a [`Frame`]'s sidebar is unless told, in CSS pixels.
pub const SIDEBAR: f64 = 264.0;
/// How tall a [`Frame`]'s top bar is unless told, less its margins.
pub const BAR: f64 = 44.0;
/// How tall a [`Dock`] is, less its margins.
pub const DOCK: f64 = 54.0;

/// Where the frame puts things.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Placed {
    /// The safe area at the page's own edges: none at the left beside a
    /// sidebar, which has it.
    safe: Insets,
    /// What the bars and the safe area cover of the page.
    room: Insets,
}

#[derive(Clone, Copy)]
struct Place(Signal<Placed>);

/// How far the page's content keeps from each edge of the page to be clear
/// of the bars over it, the safe area and the keyboard, in CSS pixels. In a
/// [`Frame`], of its page (what is right of the sidebar); outside one, of
/// the window.
pub fn use_room() -> Insets {
    let unit = use_unit();
    match try_use_context::<Place>() {
        Some(place) => place.0.read().room,
        None => {
            let w = unit.window();
            Insets {
                bottom: w.bottom(),
                ..w.safe
            }
        }
    }
}

/// The safe area at the edges of what a bar is in: the frame's page, or the
/// window.
pub(crate) fn use_safe() -> Insets {
    let unit = use_unit();
    match try_use_context::<Place>() {
        Some(place) => place.0.read().safe,
        None => unit.edges().0,
    }
}

impl Theme {
    /// Whether a [`Frame`]'s bars float over the page, as panes of glass a
    /// margin in from its edges.
    fn bars_float(&self, density: Density) -> bool {
        density == Density::Touch && self.shape.bar_inset > 0.0
    }

    /// How much of the page a [`Frame`]'s bar `height` tall covers, its
    /// margins and rule and all ([`DOCK`], [`BAR`]), the safe area not
    /// counted: for an app that reckons its page's room above the frame.
    /// Under one, it is [`use_room`].
    pub fn bar_covers(&self, density: Density, height: f64) -> f64 {
        if self.bars_float(density) {
            height + 2.0 * self.shape.bar_inset
        } else {
            height + 1.0
        }
    }
}

impl Unit {
    fn bars_float(&self) -> bool {
        self.theme.peek().bars_float(*self.density.peek())
    }

    fn bar_covers(&self, height: f64) -> f64 {
        self.theme.peek().bar_covers(*self.density.peek(), height)
    }
}

/// A window's frame (the module's docs). It fills the element it is in,
/// [`UnitRoot`](crate::UnitRoot) or a box of the app's.
#[component]
pub fn Frame(
    /// What stands beside the page in a window with room for it: a
    /// [`Sidebar`].
    sidebar: Option<Element>,
    /// How wide the sidebar is, in CSS pixels.
    #[props(default = SIDEBAR)]
    sidebar_width: f64,
    /// The sidebar put away, as the person asked with a [`SidebarButton`].
    #[props(default)]
    folded: bool,
    /// What stands along the bottom of a window with no room for the
    /// sidebar, or of any window in an app that has none: a [`Dock`] or a
    /// [`TabBar`](crate::TabBar). It goes while the keyboard is up.
    dock: Option<Element>,
    /// How tall the dock is: [`DOCK`]'s height unless given.
    #[props(default = DOCK)]
    dock_height: f64,
    /// The bar along the page's top: a [`NavBar`](crate::NavBar) or a
    /// [`Toolbar`].
    top: Option<Element>,
    /// How tall the top bar is.
    #[props(default = BAR)]
    top_height: f64,
    /// A bar along the page's foot, over the dock, and over the keyboard
    /// while it is up: an editor's short [`Toolbar`].
    foot: Option<Element>,
    #[props(default = BAR)] foot_height: f64,
    /// Whether the page is a box that scrolls, its content clear of the
    /// bars. A page that scrolls or draws itself passes `false` and reads
    /// [`use_room`].
    #[props(default = true)]
    scrolls: bool,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let unit = use_unit();
    let window = unit.window();
    let mut place = use_context_provider(|| Place(Signal::new(Placed::default()))).0;

    let has_sidebar = sidebar.is_some();
    let wide = window.is_wide();
    let side = has_sidebar && wide && !folded;
    let docked = dock.is_some() && !(has_sidebar && wide) && window.keyboard == 0.0;
    let safe = Insets {
        left: if side { 0.0 } else { window.safe.left },
        ..window.safe
    };
    let over = |shown: bool, height: f64| if shown { unit.bar_covers(height) } else { 0.0 };
    let dock_covers = over(docked, dock_height);
    let foot_at = window.bottom() + dock_covers;
    let placed = Placed {
        safe,
        room: Insets {
            top: safe.top + over(top.is_some(), top_height),
            bottom: foot_at + over(foot.is_some(), foot_height),
            ..safe
        },
    };
    // Written as it is drawn, so that what is under it is drawn once, right.
    if *place.peek() != placed {
        place.set(placed);
    }
    let Insets {
        top: t,
        right: r,
        bottom: b,
        left: l,
    } = placed.room;
    let mut classes = String::from("unit-frame");
    if !unit.bars_float() {
        classes.push_str(" unit-frame-flat");
    }
    if window.sideways() {
        classes.push_str(" unit-frame-sideways");
    }
    let start = if side {
        sidebar_width + window.safe.left
    } else {
        0.0
    };
    rsx! {
        div { class: "{classes} {class}",
            div { class: "unit-frame-page", style: "left: {start}px",
                if scrolls {
                    div { class: "unit-frame-scroll",
                        style: "padding: {t}px {r}px {b}px {l}px",
                        {children}
                    }
                } else {
                    {children}
                }
                // After the page: glass shows what is painted before it.
                if let Some(top) = top {
                    div { class: "unit-frame-top", {top} }
                }
                if let Some(foot) = foot {
                    div { class: "unit-frame-foot", style: "bottom: {foot_at}px", {foot} }
                }
                if docked {
                    div { class: "unit-frame-dock", {dock} }
                }
            }
            // After the page and over it: an editor may draw past its box.
            if side {
                div { class: "unit-frame-side", style: "width: {start}px", {sidebar} }
            }
        }
    }
}

/// What a [`Frame`] shows beside the page: a `header` that stays, content
/// that scrolls, and a `footer` that stays. It keeps clear of the window's
/// safe area.
#[component]
pub fn Sidebar(
    label: Option<String>,
    header: Option<Element>,
    footer: Option<Element>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let safe = use_unit().window().safe;
    rsx! {
        nav { class: "unit-sidebar {class}", "aria-label": label.unwrap_or_else(|| "Sidebar".to_string()),
            style: "padding: {safe.top}px 0 {safe.bottom}px {safe.left}px",
            if let Some(h) = header {
                div { class: "unit-sidebar-head", {h} }
            }
            div { class: "unit-sidebar-list", {children} }
            if let Some(f) = footer {
                div { class: "unit-sidebar-foot", {f} }
            }
        }
    }
}

/// The button that puts a [`Frame`]'s sidebar away and brings it back:
/// `onfold` is given what `folded` becomes. Nothing in a window with no room
/// for a sidebar.
#[component]
pub fn SidebarButton(
    folded: bool,
    onfold: EventHandler<bool>,
    /// The keys that do the same, for its tooltip: "⌘\\".
    shortcut: Option<String>,
) -> Element {
    let unit = use_unit();
    if !unit.window().is_wide() {
        return rsx! {};
    }
    let label = if folded {
        "Show Sidebar"
    } else {
        "Hide Sidebar"
    };
    let title = match shortcut {
        Some(keys) => format!("{label} ({keys})"),
        None => label.to_string(),
    };
    rsx! {
        Button { variant: Variant::Ghost, class: "unit-icon", icon: paths::SIDEBAR, label,
            title, onpress: move |_| onfold.call(!folded) }
    }
}

/// A few buttons along the bottom, each a [`DockItem`], and with `trailing`
/// one apart from them at the end: a [`DockButton`], for what the app makes.
/// Buttons and not tabs: some go somewhere and some open something. Places
/// alone, one of them always the one shown, are a [`TabBar`](crate::TabBar).
#[component]
pub fn Dock(
    label: Option<String>,
    trailing: Option<Element>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let safe = use_safe();
    // A menu one of its buttons opens stands clear of the whole dock.
    let pane = crate::components::layout::use_pane(true);
    rsx! {
        div { class: "unit-dock {class}", role: "toolbar", "aria-label": label,
            style: "--unit-safe-bottom: {safe.bottom}px; padding-left: {safe.left}px; padding-right: {safe.right}px",
            div { class: "unit-dock-items",
                onmounted: move |e: MountedEvent| pane.mounted(e.data()),
                {children}
            }
            {trailing}
        }
    }
}

/// A button of a [`Dock`]'s: an `icon`, or what the app draws in its place.
#[component]
pub fn DockItem(
    /// What assistive tech reads.
    label: String,
    icon: Option<&'static str>,
    /// Drawn in the accent: the place shown, or what it opened is open.
    #[props(default)]
    on: bool,
    /// Whether what it opens is open, for one that opens something.
    expanded: Option<bool>,
    /// It opens a menu.
    #[props(default)]
    menu: bool,
    /// How much of the dock it takes, against the others' 1.
    #[props(default = 1.0)]
    share: f64,
    onpress: EventHandler<()>,
    children: Element,
) -> Element {
    let expanded = expanded.map(|e| e.to_string());
    rsx! {
        Pressable { class: if on { "unit-dock-item on" } else { "unit-dock-item" },
            style: "flex-grow: {share}",
            "aria-label": label, "aria-expanded": expanded,
            "aria-haspopup": menu.then_some("menu"),
            onpress: move |_| onpress.call(()),
            if let Some(d) = icon {
                Icon { d, size: 24.0, ink: if on { Ink::Accent } else { Ink::Text } }
            }
            {children}
        }
    }
}

/// The button at a [`Dock`]'s end, round and in the accent.
#[component]
pub fn DockButton(
    label: String,
    icon: &'static str,
    expanded: Option<bool>,
    onpress: EventHandler<()>,
) -> Element {
    let expanded = expanded.map(|e| e.to_string());
    rsx! {
        Pressable { class: "unit-dock-button", "aria-label": label, "aria-expanded": expanded,
            onpress: move |_| onpress.call(()),
            Icon { d: icon, size: 24.0, ink: Ink::AccentText }
        }
    }
}

/// A row of tools: a desktop's along the top of the page, or a phone's over
/// the keyboard ([`Frame`]'s `top` and `foot`). Its tools are `Button`s,
/// `ToggleButton`s and `MenuButton`s, drawn here with no face but the
/// hover's and the pressed one's; `end` holds those kept at its far end. One
/// with more tools than room slides sideways under a finger, and clips its
/// `children` and not its ends under a pointer.
#[component]
pub fn Toolbar(
    label: Option<String>,
    /// Tools that are never clipped, before the others.
    start: Option<Element>,
    end: Option<Element>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let safe = use_safe();
    let pane = crate::components::layout::use_pane(true);
    rsx! {
        div { class: "unit-toolbar {class}", role: "toolbar", "aria-label": label,
            style: "--unit-safe-top: {safe.top}px; padding-left: {safe.left}px; padding-right: {safe.right}px",
            onmounted: move |e: MountedEvent| pane.mounted(e.data()),
            // The keys stay with what the tools act on.
            onmousedown: move |e: MouseEvent| e.prevent_default(),
            div { class: "unit-toolbar-row",
                {start}
                div { class: "unit-toolbar-tools", {children} }
                if let Some(end) = end {
                    div { class: "unit-toolbar-end", {end} }
                }
            }
        }
    }
}

/// A gap between a [`Toolbar`]'s groups of tools.
#[component]
pub fn ToolGap() -> Element {
    rsx! { div { class: "unit-toolbar-gap", "aria-hidden": "true" } }
}

//! Layout, text and feedback: what places controls and says things, and
//! takes no keys.

use dioxus::prelude::*;

use crate::icon::{Icon, Ink, paths};
use crate::layer::Tone;
use crate::{Button, Variant};

/// Which way a stack runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis {
    #[default]
    Vertical,
    Horizontal,
}

/// Where a stack's children sit across it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Stretch,
    Start,
    Center,
    End,
}

impl Align {
    fn css(self) -> &'static str {
        match self {
            Align::Stretch => "stretch",
            Align::Start => "flex-start",
            Align::Center => "center",
            Align::End => "flex-end",
        }
    }
}

/// Children one after another, the theme's gap apart.
#[component]
pub fn Stack(
    #[props(default)] axis: Axis,
    #[props(default)] align: Align,
    /// The gap, in CSS pixels; the theme's unless given.
    gap: Option<f64>,
    /// Whether a row wraps onto further lines where it runs out of room.
    #[props(default)]
    wrap: bool,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let dir = match axis {
        Axis::Vertical => "column",
        Axis::Horizontal => "row",
    };
    let gap = gap.map_or("var(--unit-gap)".to_string(), |g| format!("{g}px"));
    let wrap = if wrap { "wrap" } else { "nowrap" };
    let align = align.css();
    rsx! {
        div {
            class: "unit-stack {class}",
            style: "flex-direction: {dir}; align-items: {align}; gap: {gap}; flex-wrap: {wrap}",
            {children}
        }
    }
}

/// Room that takes up whatever a stack has left, pushing what follows to
/// the far end.
#[component]
pub fn Spacer() -> Element {
    rsx! { div { class: "unit-spacer" } }
}

/// A raised surface round related content.
#[component]
pub fn Card(title: Option<String>, #[props(default)] class: String, children: Element) -> Element {
    rsx! {
        section { class: "unit-card {class}",
            if let Some(t) = title {
                h3 { class: "unit-card-title", "{t}" }
            }
            {children}
        }
    }
}

/// A pane of glass over the page: a bar, a dock, a panel that floats on
/// what scrolls under it. The page shows through, frosted by the theme's
/// [`glass_filter`](crate::Shape::glass_filter) and tinted by its
/// [`glass`](crate::Palette::glass), so what is on the pane stays legible;
/// on Blitz it is iOS 26's glass, its rim bending the page as a bevel would
/// ([`glass_lens`](crate::Shape::glass_lens)). A `pill` is round at its
/// ends. A `clear` one hardly frosts what is under it: for a button over a
/// picture, and not for words over words. One that `lights` is lit, and swells a little, while a finger or
/// the pointer's button is down on it: a pane that is one button. In a
/// theme with no glass, and in a terminal, it is a surface.
///
/// The pane only draws: where it floats is the page's, by `class` or
/// `style`. It shows what is painted before it, so it goes after the
/// content it floats over, positioned above it.
#[component]
pub fn Glass(
    #[props(default)] pill: bool,
    #[props(default)] lights: bool,
    #[props(default)] clear: bool,
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    let pane = use_pane(pill);
    let clear = if clear { " unit-glass-clear" } else { "" };
    let pill = if pill { " unit-glass-pill" } else { "" };
    let lights = if lights { " unit-glass-lights" } else { "" };
    rsx! {
        div { class: "unit-glass{pill}{clear}{lights} {class}", style: "{style}",
            onmounted: move |e: MountedEvent| pane.mounted(e.data()),
            {children}
        }
    }
}

/// The pane a control sits in, a [`Glass`] or a bar, for what the control
/// opens to stand clear of: a menu opens under the pane's edge, not the
/// button's, so that two panes of glass do not touch.
#[derive(Clone, Copy)]
pub(crate) struct Pane {
    element: CopyValue<Option<std::rc::Rc<MountedData>>>,
    /// Whether it is round at its ends.
    pill: CopyValue<bool>,
}

impl Pane {
    pub(crate) fn mounted(&self, element: std::rc::Rc<MountedData>) {
        self.element.clone().set(Some(element));
    }

    /// Whether the pane is round at its ends.
    pub(crate) fn pill(&self) -> bool {
        *self.pill.peek()
    }

    /// The pane's element, to ask the renderer where it is.
    pub(crate) fn element(&self) -> Option<std::rc::Rc<MountedData>> {
        self.element.peek().clone()
    }
}

/// This component is a pane: what is under it finds it ([`Pane`]).
pub(crate) fn use_pane(pill: bool) -> Pane {
    let pane = use_context_provider(|| Pane {
        element: CopyValue::new(None),
        pill: CopyValue::new(pill),
    });
    if pane.pill() != pill {
        pane.pill.clone().set(pill);
    }
    pane
}

/// Panes of [`Glass`] that flow into one another: its children, each a
/// `Glass`, are one body of glass where Blitz draws them. Two that come
/// within the theme's [`glass_meld`](crate::Shape::glass_meld) of each
/// other join, a neck growing between them as between two drops, so a pane
/// that slides toward another, or grows out from under it, pours into it
/// and parts from it again. The body is frosted, tinted and shadowed as its
/// first pane is styled, and a pane draws no edge of its own.
///
/// In a browser, a theme with no glass and a terminal, each pane is drawn
/// as it would be alone.
///
/// The group only gathers its panes: it is a positioned box, and where
/// each pane sits in it is the page's. A pane moved by a `transform`
/// melds where it is drawn. No more than sixteen panes are joined.
#[component]
pub fn GlassGroup(
    #[props(default)] class: String,
    #[props(default)] style: String,
    children: Element,
) -> Element {
    rsx! {
        div { class: "unit-glass-group {class}", style: "{style}", {children} }
    }
}

/// A rule between things.
#[component]
pub fn Divider() -> Element {
    rsx! { div { class: "unit-divider", role: "separator" } }
}

/// A row of a form: a label on the left, its control on the right, and a
/// note under both — a settings pane's row.
#[component]
pub fn Field(label: String, note: Option<String>, children: Element) -> Element {
    rsx! {
        div { class: "unit-form-row",
            div { class: "unit-form-label", "{label}" }
            div { class: "unit-form-control",
                {children}
                if let Some(n) = note {
                    div { class: "unit-note", "{n}" }
                }
            }
        }
    }
}

/// A heading, `level` 1 to 6.
#[component]
pub fn Heading(#[props(default = 2)] level: u8, children: Element) -> Element {
    match level.clamp(1, 6) {
        1 => rsx! { h1 { class: "unit-heading", {children} } },
        2 => rsx! { h2 { class: "unit-heading", {children} } },
        3 => rsx! { h3 { class: "unit-heading", {children} } },
        4 => rsx! { h4 { class: "unit-heading", {children} } },
        5 => rsx! { h5 { class: "unit-heading", {children} } },
        _ => rsx! { h6 { class: "unit-heading", {children} } },
    }
}

/// Text, plain or secondary.
#[component]
pub fn Text(#[props(default)] dim: bool, children: Element) -> Element {
    rsx! {
        p { class: if dim { "unit-text dim" } else { "unit-text" }, {children} }
    }
}

/// A small label in a tone: a count, a state.
#[component]
pub fn Badge(#[props(default)] tone: Tone, children: Element) -> Element {
    rsx! { span { class: "unit-badge{tone.class()}", {children} } }
}

/// How far something has got, from 0 to 1.
#[component]
pub fn Progress(value: f64, label: Option<String>) -> Element {
    let v = value.clamp(0.0, 1.0);
    let pct = (v * 100.0).round();
    rsx! {
        div {
            class: "unit-progress",
            role: "progressbar",
            "aria-label": label,
            "aria-valuenow": "{pct}",
            "aria-valuemin": "0",
            "aria-valuemax": "100",
            div { class: "unit-progress-fill", style: "width: {pct}%" }
        }
    }
}

/// A message in the page, in a tone: a warning over a form, a tip. With
/// `action`, a button beside it does `onaction`; with `ondismiss`, a close
/// button takes it away.
#[component]
pub fn Callout(
    #[props(default)] tone: Tone,
    title: Option<String>,
    action: Option<String>,
    onaction: Option<EventHandler<()>>,
    ondismiss: Option<EventHandler<()>>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let role = match tone {
        Tone::Danger | Tone::Warning => "alert",
        _ => "note",
    };
    rsx! {
        div { class: "unit-callout{tone.class()} {class}", role,
            div { class: "unit-callout-body",
                if let Some(t) = title {
                    div { class: "unit-callout-title", "{t}" }
                }
                {children}
            }
            if let Some(a) = action {
                Button { variant: Variant::Ghost, onpress: move |_| if let Some(f) = onaction { f.call(()) }, "{a}" }
            }
            if let Some(d) = ondismiss {
                Button { variant: Variant::Ghost, class: "unit-icon", label: "Dismiss",
                         icon: paths::CLOSE, onpress: move |_| d.call(()) }
            }
        }
    }
}

/// What a page shows where a list would be and there is nothing in it: a
/// folder with no files, a search that found nothing. A large dim icon, a
/// title, what to do about it, and a button that does it. Read as a status,
/// so assistive tech says so when a search empties the list.
#[component]
pub fn EmptyState(
    title: String,
    /// A path for [`Icon`], drawn large over the title.
    icon: Option<&'static str>,
    action: Option<String>,
    onaction: Option<EventHandler<()>>,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    rsx! {
        div { class: "unit-empty {class}", role: "status",
            if let Some(d) = icon {
                Icon { d, ink: Ink::Dim, size: 40.0 }
            }
            div { class: "unit-empty-title", "{title}" }
            div { class: "unit-empty-message", {children} }
            if let Some(a) = action {
                Button { onpress: move |_| if let Some(f) = onaction { f.call(()) }, "{a}" }
            }
        }
    }
}

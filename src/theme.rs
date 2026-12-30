//! The theme: every colour, radius, edge, shadow and size a component uses
//! is a CSS custom property, and a [`Theme`] is the values of those
//! properties — a palette for the light appearance, one for the dark, the
//! sizes of each density, and a [`Shape`]: how thick an edge is, how round a
//! pill, how deep a shadow. [`Theme::css`]
//! writes them out, under the root's `data-appearance` and `data-density`,
//! so a page forces an appearance or a touch density with an attribute and
//! nothing is written twice by hand.
//!
//! The names follow one scheme, `--unit-<what>`, and the component styles
//! (`style.rs`) use nothing else, so a host restyles everything from here.
//!
//! unit ships four of its own: [`Theme::default`]; [`Theme::soft`], rounder
//! and quieter, its faces drawn by fill rather than edge, on Diaryx's warm
//! neutrals; [`Theme::sharp`], square, ruled and flat; and [`Theme::glass`].
//! Three more are drawn after a platform's own controls (`platform.rs`):
//! [`Theme::macos`], [`Theme::ios`] and [`Theme::adwaita`]. [`Theme::all`]
//! lists them by name, for a page that offers a choice.

use std::fmt::Write;

/// The colours of one appearance.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    /// The page behind everything.
    pub bg: &'static str,
    /// A raised surface: a menu, a dialog, a card.
    pub surface: &'static str,
    /// A control's own face: a button, a field, a track.
    pub control: &'static str,
    /// A control's face under the pointer.
    pub control_hover: &'static str,
    /// The face of what is typed in or ticked: a field, a code's cells, a
    /// checkbox, a radio's ring. A control's own face unless a theme sets
    /// buttons apart by fill and fields by an edge on a lighter face.
    pub field: &'static str,
    /// A groove a control sits in: a segmented control's, a switch's when
    /// off, a slider's rail, a progress bar's.
    pub track: &'static str,
    /// What stands up from a groove: the chosen segment.
    pub raised: &'static str,
    pub text: &'static str,
    /// Secondary text, and anything that cannot be chosen.
    pub dim: &'static str,
    /// A control's edge, and a raised surface's.
    pub border: &'static str,
    /// A rule between rows or sections, lighter than an edge.
    pub separator: &'static str,
    /// What is chosen, on, or the default: and its text.
    pub accent: &'static str,
    pub accent_text: &'static str,
    /// A destructive action.
    pub danger: &'static str,
    pub success: &'static str,
    pub warning: &'static str,
    /// The ring round the control the keys go to.
    pub focus: &'static str,
    /// Behind a modal dialog.
    pub scrim: &'static str,
    /// Selected text in a field.
    pub selection: &'static str,
    /// A shadow under what floats.
    pub shadow: &'static str,
    /// The faint shadow that lifts a control or a card off what it is on.
    pub shadow_soft: &'static str,
    /// The tint of a pane of glass ([`Glass`](crate::Glass)), over what
    /// shows through it: translucent enough to see the page move under
    /// it, frosted enough to read what is on it. A theme with no glass
    /// gives its surface.
    pub glass: &'static str,
    /// The line round a pane of glass: a hairline in the light on its rim,
    /// or the rule round it in a theme with no glass.
    pub glass_edge: &'static str,
    /// A pane of glass under a finger or the pointer's button: lit.
    pub glass_lit: &'static str,
    /// Glass that holds a page of its own to be read: a menu, a dialog, a
    /// sheet. Thicker than [`glass`](Palette::glass), which a bar's few
    /// glyphs can be read through, so that words on it are not lost among
    /// the words under it.
    pub glass_thick: &'static str,
    /// A switch's groove when it is on, where a system gives it a colour of
    /// its own (a phone's is green); `None` for the accent.
    pub switch_on: Option<&'static str>,
    /// A menu's highlighted row, where a system lights it with a fill of its
    /// own rather than the accent: its face, and the text on it. A
    /// destructive row keeps its red text on the same face. `None` for the
    /// accent and its text, and red under a destructive row.
    pub menu_hot: Option<(&'static str, &'static str)>,
    /// `danger`, `success` and `warning` as what a button or a badge is
    /// filled with, under `accent_text`; `None` is those colours themselves.
    /// For a palette whose own are pale, to be read as words on the dark.
    pub faces: Option<[&'static str; 3]>,
}

impl Palette {
    pub const LIGHT: Palette = Palette {
        bg: "#f5f5f7",
        surface: "#ffffff",
        control: "#ffffff",
        control_hover: "#f2f2f4",
        field: "#ffffff",
        track: "#e6e6ea",
        raised: "#ffffff",
        text: "#1d1d1f",
        dim: "#6e6e73",
        border: "#d4d4d8",
        separator: "#e8e8ec",
        accent: "#2f6fde",
        accent_text: "#ffffff",
        danger: "#d93a30",
        success: "#1b843b",
        warning: "#a86400",
        focus: "#3f7fe6",
        scrim: "rgba(0, 0, 0, 0.25)",
        selection: "#cfe0fb",
        shadow: "rgba(0, 0, 0, 0.16)",
        shadow_soft: "rgba(0, 0, 0, 0.07)",
        glass: "rgba(255, 255, 255, 0.4)",
        glass_edge: "rgba(255, 255, 255, 0.6)",
        glass_lit: "rgba(255, 255, 255, 0.85)",
        glass_thick: "rgba(255, 255, 255, 0.72)",
        switch_on: None,
        menu_hot: None,
        faces: None,
    };

    /// [`Theme::glass`]'s by day: unit's own, with the inks that are read on
    /// glass (the accent, a destructive action's red, secondary text) a
    /// little deeper, since glass is never quite as light as the surface it
    /// stands in for.
    pub const GLASS_LIGHT: Palette = Palette {
        accent: "#255fd0",
        danger: "#c92f26",
        dim: "#636368",
        glass_thick: "rgba(255, 255, 255, 0.78)",
        ..Palette::LIGHT
    };

    /// Its glass is thin: a dark tint over a dark page hides what a light
    /// tint as heavy over a light page shows, so it is about two thirds of
    /// the light glass's weight, and its edge a little brighter to tell the
    /// pane from the page.
    pub const DARK: Palette = Palette {
        bg: "#1c1c1e",
        surface: "#2a2a2c",
        control: "#3a3a3c",
        control_hover: "#444446",
        field: "#3a3a3c",
        track: "#3a3a3c",
        raised: "#636366",
        text: "#ececee",
        dim: "#98989d",
        border: "#454548",
        separator: "#38383b",
        accent: "#3b7ff0",
        accent_text: "#ffffff",
        danger: "#ff5f57",
        success: "#30d158",
        warning: "#ffb340",
        focus: "#5b97ff",
        scrim: "rgba(0, 0, 0, 0.45)",
        selection: "#2b4a7a",
        shadow: "rgba(0, 0, 0, 0.5)",
        shadow_soft: "rgba(0, 0, 0, 0.3)",
        glass: "rgba(44, 44, 48, 0.32)",
        glass_edge: "rgba(255, 255, 255, 0.18)",
        glass_lit: "rgba(255, 255, 255, 0.32)",
        glass_thick: "rgba(44, 44, 48, 0.52)",
        switch_on: None,
        menu_hot: None,
        faces: None,
    };

    /// [`Theme::soft`]'s light: Diaryx's warm paper and ink, its blue.
    pub const SOFT_LIGHT: Palette = Palette {
        bg: "#f4f3ef",
        surface: "#fcfcfb",
        control: "#e9e8e3",
        control_hover: "#e0dfd9",
        field: "#fcfcfb",
        track: "#e4e3dd",
        raised: "#fcfcfb",
        text: "#1a1a19",
        dim: "#63615b",
        // A field's and a checkbox's edge: 3:1 on the paper, as WCAG asks
        // of what shows where a control is. Rules are the separator's.
        border: "#8e8b84",
        separator: "#e6e4de",
        accent: "#2163c0",
        accent_text: "#ffffff",
        danger: "#c2301c",
        success: "#2a7444",
        warning: "#94600f",
        focus: "#2163c0",
        scrim: "rgba(26, 26, 25, 0.22)",
        selection: "#d3e3f7",
        shadow: "rgba(40, 36, 28, 0.16)",
        shadow_soft: "rgba(40, 36, 28, 0.06)",
        glass: "rgba(255, 252, 246, 0.4)",
        glass_edge: "rgba(255, 255, 255, 0.6)",
        glass_lit: "rgba(255, 255, 255, 0.85)",
        glass_thick: "rgba(255, 252, 246, 0.72)",
        switch_on: None,
        menu_hot: None,
        faces: None,
    };

    /// [`Theme::soft`]'s dark: warm greys, never black, and a light blue
    /// with dark text on it, which reads both as a fill and as a link on
    /// the dark ground (no one blue does both with white text).
    pub const SOFT_DARK: Palette = Palette {
        bg: "#161615",
        surface: "#211f1e",
        control: "#2e2c2a",
        control_hover: "#383633",
        field: "#1b1a19",
        track: "#2e2c2a",
        raised: "#4a4744",
        text: "#efeee9",
        dim: "#a19f97",
        border: "#76736c",
        separator: "#2f2d2b",
        accent: "#6fa6ee",
        accent_text: "#0c1a2e",
        danger: "#f0604a",
        success: "#4cc475",
        warning: "#e7a83e",
        focus: "#6fa6ee",
        scrim: "rgba(0, 0, 0, 0.5)",
        selection: "#28456b",
        shadow: "rgba(0, 0, 0, 0.55)",
        shadow_soft: "rgba(0, 0, 0, 0.25)",
        glass: "rgba(48, 45, 42, 0.32)",
        glass_edge: "rgba(255, 255, 255, 0.18)",
        glass_lit: "rgba(255, 255, 255, 0.32)",
        glass_thick: "rgba(48, 45, 42, 0.52)",
        switch_on: None,
        menu_hot: None,
        faces: None,
    };

    /// [`Theme::sharp`]'s light: white, black ink, and rules in between.
    pub const SHARP_LIGHT: Palette = Palette {
        bg: "#ffffff",
        surface: "#ffffff",
        control: "#ffffff",
        control_hover: "#f0f0f0",
        field: "#ffffff",
        track: "#e8e8e8",
        raised: "#ffffff",
        text: "#111111",
        dim: "#5f5f5f",
        border: "#111111",
        separator: "#d0d0d0",
        accent: "#111111",
        accent_text: "#ffffff",
        danger: "#c4161c",
        success: "#1d7a35",
        warning: "#9a5b00",
        focus: "#0050d0",
        scrim: "rgba(255, 255, 255, 0.6)",
        selection: "#dddddd",
        shadow: "rgba(0, 0, 0, 0)",
        shadow_soft: "rgba(0, 0, 0, 0)",
        glass: "#ffffff",
        glass_edge: "#111111",
        glass_lit: "#f0f0f0",
        glass_thick: "#ffffff",
        switch_on: None,
        menu_hot: None,
        faces: None,
    };

    /// [`Theme::sharp`]'s dark: the light turned over.
    pub const SHARP_DARK: Palette = Palette {
        bg: "#0a0a0a",
        surface: "#0a0a0a",
        control: "#0a0a0a",
        control_hover: "#1e1e1e",
        field: "#0a0a0a",
        track: "#262626",
        raised: "#0a0a0a",
        text: "#f2f2f2",
        dim: "#a3a3a3",
        border: "#f2f2f2",
        separator: "#3a3a3a",
        accent: "#f2f2f2",
        accent_text: "#0a0a0a",
        danger: "#ff5a52",
        success: "#3ccf6a",
        warning: "#ffb340",
        focus: "#6ea2ff",
        scrim: "rgba(0, 0, 0, 0.6)",
        selection: "#3a3a3a",
        shadow: "rgba(0, 0, 0, 0)",
        shadow_soft: "rgba(0, 0, 0, 0)",
        glass: "#0a0a0a",
        glass_edge: "#f2f2f2",
        glass_lit: "#1e1e1e",
        glass_thick: "#0a0a0a",
        switch_on: None,
        menu_hot: None,
        faces: None,
    };

    /// This palette with the system's accent, focus ring and selection.
    pub(crate) fn with(mut self, system: SystemColours) -> Palette {
        self.accent = system.accent;
        self.focus = system.focus;
        self.selection = system.selection;
        self
    }

    fn entries(&self) -> [(&'static str, &'static str); 33] {
        let (hot, hot_text) = self.menu_hot.unwrap_or((self.accent, self.accent_text));
        let [danger_face, success_face, warning_face] =
            self.faces
                .unwrap_or([self.danger, self.success, self.warning]);
        let (hot_danger, hot_danger_text) = match self.menu_hot {
            Some((face, _)) => (face, self.danger),
            None => (danger_face, self.accent_text),
        };
        [
            ("bg", self.bg),
            ("surface", self.surface),
            ("control", self.control),
            ("control-hover", self.control_hover),
            ("field", self.field),
            ("track", self.track),
            ("raised", self.raised),
            ("text", self.text),
            ("dim", self.dim),
            ("border", self.border),
            ("separator", self.separator),
            ("accent", self.accent),
            ("accent-text", self.accent_text),
            ("danger", self.danger),
            ("danger-face", danger_face),
            ("success-face", success_face),
            ("warning-face", warning_face),
            ("success", self.success),
            ("warning", self.warning),
            ("focus", self.focus),
            ("scrim", self.scrim),
            ("selection", self.selection),
            ("shadow", self.shadow),
            ("shadow-soft", self.shadow_soft),
            ("glass", self.glass),
            ("glass-edge", self.glass_edge),
            ("glass-lit", self.glass_lit),
            ("glass-thick", self.glass_thick),
            ("switch-on", self.switch_on.unwrap_or(self.accent)),
            ("menu-hot", hot),
            ("menu-hot-text", hot_text),
            ("menu-hot-danger", hot_danger),
            ("menu-hot-danger-text", hot_danger_text),
        ]
    }
}

/// Where a page's accent comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    /// The theme's.
    #[default]
    Theme,
    /// The system's, where unit can read one: on a Mac with the `apple`
    /// feature, the accent and highlight colours chosen in System Settings,
    /// followed when they change. The theme's anywhere else.
    System,
}

/// The colours a system chooses for one appearance, over the theme's: what
/// [`Accent::System`] puts in each palette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SystemColours {
    pub accent: &'static str,
    pub focus: &'static str,
    pub selection: &'static str,
}

/// The sizes of one density.
#[derive(Clone, Debug, PartialEq)]
pub struct Metrics {
    /// A control's height: a button, a field, a menu's row.
    pub control: f64,
    /// The text's size.
    pub font_size: f64,
    /// The gap between controls in a row or a stack.
    pub gap: f64,
    /// A control's corners.
    pub radius: f64,
    /// A raised surface's corners: a card, a group of rows, a pane of glass.
    pub radius_large: f64,
    /// The corners of what floats over the page: a menu, a dialog, a sheet,
    /// a toast. A raised surface's unless a theme rounds its floats more.
    pub radius_float: f64,
    /// The corners of what sits inside a control or a surface: a menu's
    /// highlighted row, a segment's face, a checkbox.
    pub radius_small: f64,
    /// A switch.
    pub switch: SwitchSize,
    /// A slider's thumb.
    pub thumb: ThumbSize,
}

/// A slider's thumb, in CSS pixels, round at its ends; and how far in from
/// the slider's own ends its middle stops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThumbSize {
    pub width: f64,
    pub height: f64,
    pub inset: f64,
}

impl ThumbSize {
    pub const fn new(width: f64, height: f64, inset: f64) -> ThumbSize {
        ThumbSize {
            width,
            height,
            inset,
        }
    }
}

/// A switch's size, in CSS pixels: its groove, and how wide its knob is. The
/// knob stands [`SwitchSize::INSET`] in from the groove all round, so its
/// height is the groove's less twice that; as wide as it is high it is a
/// circle, and wider, a pill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchSize {
    pub width: f64,
    pub height: f64,
    pub knob: f64,
}

impl SwitchSize {
    /// The groove's padding round the knob (`.unit-switch-track`).
    pub const INSET: f64 = 2.0;

    pub const fn new(width: f64, height: f64, knob: f64) -> SwitchSize {
        SwitchSize {
            width,
            height,
            knob,
        }
    }
}

impl Metrics {
    /// For a pointer: the Mac's sizes.
    pub const REGULAR: Metrics = Metrics {
        control: 24.0,
        font_size: 13.0,
        gap: 8.0,
        radius: 6.0,
        radius_large: 10.0,
        radius_float: 10.0,
        radius_small: 4.0,
        switch: SwitchSize::new(32.0, 18.0, 14.0),
        thumb: ThumbSize::new(16.0, 16.0, 8.0),
    };

    /// For a finger: 44-point targets, as Apple's guidelines ask.
    pub const TOUCH: Metrics = Metrics {
        control: 44.0,
        font_size: 17.0,
        gap: 12.0,
        radius: 10.0,
        radius_large: 14.0,
        radius_float: 14.0,
        radius_small: 8.0,
        switch: SwitchSize::new(51.0, 31.0, 27.0),
        thumb: ThumbSize::new(28.0, 28.0, 8.0),
    };

    /// For a terminal's cells ([`Density::Cell`]): a control a row high,
    /// text a monospace face's 16px, a gap of about one cell's width, and
    /// square corners.
    pub const CELL: Metrics = Metrics {
        control: 24.0,
        font_size: 16.0,
        gap: 10.0,
        radius: 0.0,
        radius_large: 0.0,
        radius_float: 0.0,
        radius_small: 0.0,
        switch: SwitchSize::new(32.0, 18.0, 14.0),
        thumb: ThumbSize::new(16.0, 16.0, 8.0),
    };

    /// These sizes with other corners: what a theme of another shape
    /// changes and nothing else, as [`Theme::soft`] and [`Theme::sharp`] do.
    pub const fn rounded(mut self, radius: f64, large: f64, small: f64) -> Metrics {
        self.radius = radius;
        self.radius_large = large;
        self.radius_float = large;
        self.radius_small = small;
        self
    }

    /// These sizes with what floats rounder, or squarer, than a card.
    pub const fn floating(mut self, radius: f64) -> Metrics {
        self.radius_float = radius;
        self
    }

    /// These sizes with a switch of another size.
    pub const fn switching(mut self, switch: SwitchSize) -> Metrics {
        self.switch = switch;
        self
    }

    /// These sizes with a slider's thumb of another size.
    pub const fn sliding(mut self, thumb: ThumbSize) -> Metrics {
        self.thumb = thumb;
        self
    }

    fn entries(&self) -> [(&'static str, f64); 15] {
        [
            ("control-height", self.control),
            ("font-size", self.font_size),
            ("gap", self.gap),
            ("radius", self.radius),
            ("radius-large", self.radius_large),
            ("radius-float", self.radius_float),
            ("radius-small", self.radius_small),
            ("switch-width", self.switch.width),
            ("switch-height", self.switch.height),
            ("switch-knob", self.switch.knob),
            (
                "switch-knob-height",
                self.switch.height - 2.0 * SwitchSize::INSET,
            ),
            // How far the knob slides: the groove less its padding and the
            // knob.
            (
                "switch-travel",
                self.switch.width - 2.0 * SwitchSize::INSET - self.switch.knob,
            ),
            ("thumb-width", self.thumb.width),
            ("thumb-height", self.thumb.height),
            ("thumb-inset", self.thumb.inset),
        ]
    }
}

/// What a theme's pieces are shaped like, at every density: the edges they
/// are drawn with, how round a pill is, how far what floats stands off the
/// page, and how a menu's rows sit in it. The corners are [`Metrics`]',
/// since they grow with a finger's sizes.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    /// A control's edge, in pixels: a button's, a chip's, a list's. 0
    /// draws a face by its fill alone.
    pub edge: f64,
    /// The edge of what is typed in or ticked: a field, a code's cells, a
    /// checkbox, a radio's ring. Its edge is what shows where it is, so a
    /// theme keeps it where it draws buttons by fill alone.
    pub field_edge: f64,
    /// A raised surface's edge: a card's, a group of rows', a table's.
    pub surface_edge: f64,
    /// The edge of what floats over the page: a menu, a dialog, a toast.
    pub float_edge: f64,
    /// The corners of a pill, in pixels: a chip, a badge, a switch, a
    /// radio's ring. Half its height or more is round.
    pub pill: f64,
    /// The shadow under a control, as CSS; `none` for none. It may name the
    /// palette's shadows: `var(--unit-shadow-soft)`.
    pub control_shadow: &'static str,
    /// The shadow under a card and a group of rows.
    pub surface_shadow: &'static str,
    /// The shadow under a menu, a dialog, a toast: what floats.
    pub float_shadow: &'static str,
    /// The shadow under the chosen segment and a switch's knob: what stands
    /// up from a groove.
    pub raised_shadow: &'static str,
    /// How far a menu's rows stand in from its sides, so a highlighted row
    /// is a rounded bar within it (5) or the menu's whole width (0).
    pub menu_inset: f64,
    /// The focus ring's width.
    pub focus_ring: f64,
    /// The weight of a heading, a card's title and a dialog's.
    pub heading_weight: u16,
    /// What a pane of glass ([`Glass`](crate::Glass)) does to the page
    /// under it, as CSS's `backdrop-filter`: a blur that frosts it and a
    /// little more colour. `none` for a theme with no glass.
    pub glass_filter: &'static str,
    /// What a pane of glass is made of where the renderer draws glass
    /// itself (Blitz on vello-gpu, by `--blitz-glass`): one of its
    /// materials, `regular` or `clear`, iOS 26's as
    /// [UiUi](https://github.com/ktiays/UiUi) records them, and by day or
    /// by night as `var(--unit-glass-scheme)` says. The material is the
    /// whole of the pane there: its frost, tint, shadow and the light at
    /// its rim, in place of the face, the edge and the shadow the theme
    /// gives it, which are what a browser draws. Or, over those, only a
    /// bend at the rim: how far it displaces what is under it, how wide its
    /// bevel is, how bright the light on it and how far its colours part.
    /// `none` for neither.
    pub glass_lens: &'static str,
    /// How near two panes of one [`GlassGroup`](crate::GlassGroup) flow
    /// into each other, where the renderer draws that (Blitz, by
    /// `--blitz-glass-group`): a length, or `none` for panes that stay
    /// apart.
    pub glass_meld: &'static str,
    /// The face of what floats over the page (a menu, a dialog, a sheet, a
    /// toast): the theme's surface, `var(--unit-surface)`, or its thick
    /// glass, `var(--unit-glass-thick)`.
    pub float: &'static str,
    /// The line round what floats, where the theme edges it.
    pub float_line: &'static str,
    /// What a float does to the page under it, as CSS's `backdrop-filter`:
    /// `none`, or a frost heavier than a bar's.
    pub float_filter: &'static str,
    /// How a float and a bar bend the page at their rim, where the renderer
    /// draws that: `none`, or the glass's, `var(--unit-glass-lens)`.
    pub float_lens: &'static str,
    /// A bar's face: the theme's surface, or its glass, `var(--unit-glass)`.
    pub bar: &'static str,
    /// What a bar does to the page under it: `none`, or the glass's,
    /// `var(--unit-glass-filter)`.
    pub bar_filter: &'static str,
    /// How far a bar (a navigation bar, a tab bar) stands in from the edges
    /// of what it is in, in pixels: 0 for a bar that runs edge to edge.
    pub bar_inset: f64,
    /// The rule between a bar and the page, in pixels: 0 for a bar that
    /// floats over it.
    pub bar_edge: f64,
    /// A bar's corners, as CSS: `0px` for one that runs edge to edge.
    pub bar_radius: &'static str,
    /// The shadow under a bar: `none` for one that is ruled off.
    pub bar_shadow: &'static str,
}

impl Shape {
    /// unit's own: hairline edges on every control, round pills, and soft
    /// shadows under what floats.
    pub const DEFAULT: Shape = Shape {
        edge: 1.0,
        field_edge: 1.0,
        surface_edge: 1.0,
        float_edge: 1.0,
        pill: 999.0,
        control_shadow: "0 1px 2px var(--unit-shadow-soft)",
        surface_shadow: "0 1px 3px var(--unit-shadow-soft)",
        float_shadow: "0 8px 24px var(--unit-shadow)",
        raised_shadow: "0 1px 3px var(--unit-shadow)",
        menu_inset: 5.0,
        focus_ring: 2.0,
        heading_weight: 700,
        glass_filter: "blur(16px) contrast(0.75) brightness(1.15) saturate(2)",
        glass_lens: "regular var(--unit-glass-scheme)",
        glass_meld: "8px",
        float: "var(--unit-surface)",
        float_line: "var(--unit-border)",
        float_filter: "none",
        float_lens: "none",
        bar: "var(--unit-surface)",
        bar_filter: "none",
        bar_inset: 0.0,
        bar_edge: 1.0,
        bar_radius: "0px",
        bar_shadow: "none",
    };

    /// [`Theme::soft`]'s: buttons and chips drawn by fill, not edge, but
    /// fields and checkboxes still edged; surfaces lifted by
    /// a shadow rather than ruled; a wide, soft shadow under what floats.
    pub const SOFT: Shape = Shape {
        edge: 0.0,
        field_edge: 1.0,
        surface_edge: 0.0,
        float_edge: 0.0,
        pill: 999.0,
        control_shadow: "none",
        surface_shadow: "0 1px 2px var(--unit-shadow-soft), 0 0 0 1px var(--unit-shadow-soft)",
        float_shadow: "0 0 0 1px var(--unit-shadow-soft), 0 12px 32px var(--unit-shadow)",
        raised_shadow: "0 1px 2px var(--unit-shadow), 0 0 0 1px var(--unit-shadow-soft)",
        menu_inset: 6.0,
        focus_ring: 3.0,
        heading_weight: 600,
        glass_filter: "blur(16px) contrast(0.75) brightness(1.15) saturate(2.1)",
        glass_lens: "regular var(--unit-glass-scheme)",
        glass_meld: "10px",
        float: "var(--unit-surface)",
        float_line: "var(--unit-border)",
        float_filter: "none",
        float_lens: "none",
        bar: "var(--unit-surface)",
        bar_filter: "none",
        bar_inset: 0.0,
        bar_edge: 1.0,
        bar_radius: "0px",
        bar_shadow: "none",
    };

    /// [`Theme::sharp`]'s: square, ruled edges everywhere, and nothing that
    /// casts a shadow.
    pub const SHARP: Shape = Shape {
        edge: 1.0,
        field_edge: 1.0,
        surface_edge: 1.0,
        float_edge: 1.0,
        pill: 0.0,
        control_shadow: "none",
        surface_shadow: "none",
        float_shadow: "4px 4px 0 var(--unit-separator)",
        raised_shadow: "none",
        menu_inset: 0.0,
        focus_ring: 2.0,
        heading_weight: 800,
        glass_filter: "none",
        glass_lens: "none",
        glass_meld: "none",
        float: "var(--unit-surface)",
        float_line: "var(--unit-border)",
        float_filter: "none",
        float_lens: "none",
        bar: "var(--unit-surface)",
        bar_filter: "none",
        bar_inset: 0.0,
        bar_edge: 1.0,
        bar_radius: "0px",
        bar_shadow: "none",
    };

    /// This shape with what floats, and its bars, made of the theme's glass:
    /// menus, dialogs, sheets and toasts frosted panes the page shows
    /// through, and a bar a pane that floats over the page, in from its
    /// edges and round at its ends, rather than a strip ruled off from it.
    /// Where the theme has no glass ([`Shape::SHARP`], a terminal's cells)
    /// they are surfaces still.
    pub const fn glassy(self) -> Shape {
        Shape {
            float: "var(--unit-glass-thick)",
            float_line: "var(--unit-glass-line)",
            float_filter: "blur(16px) saturate(2)",
            float_lens: "var(--unit-glass-lens)",
            bar: "var(--unit-glass)",
            bar_filter: "var(--unit-glass-filter)",
            bar_inset: 8.0,
            bar_edge: 0.0,
            bar_radius: "var(--unit-pill)",
            bar_shadow: "var(--unit-float-shadow)",
            ..self
        }
    }

    /// Whether what floats is glass: a float frosts the page under it, and
    /// the theme has glass to make it of. A menu of glass pours out of the
    /// control that opened it (`layer.rs`).
    pub fn floats_glass(&self) -> bool {
        self.float_filter != "none" && self.glass_filter != "none"
    }

    fn entries(&self) -> [(&'static str, String); 35] {
        // Clear glass, for a pane over a picture: the theme's own, with the
        // least frost there is. A theme with no glass has none of either.
        let clear = |clear: &str, own: &str| {
            let glass = self.glass_filter != "none";
            if glass { clear } else { own }.to_string()
        };
        // The light on glass's rim, which a browser draws; and a shadow that
        // draws nothing, where there is no glass to light.
        let rim = |glass: bool, rim: &str| if glass { rim } else { "0 0 transparent" }.to_string();
        let px = |v: f64| format!("{v}px");
        [
            ("edge", px(self.edge)),
            ("field-edge", px(self.field_edge)),
            ("surface-edge", px(self.surface_edge)),
            ("float-edge", px(self.float_edge)),
            ("pill", px(self.pill)),
            ("control-shadow", self.control_shadow.to_string()),
            ("surface-shadow", self.surface_shadow.to_string()),
            ("float-shadow", self.float_shadow.to_string()),
            ("raised-shadow", self.raised_shadow.to_string()),
            ("menu-inset", px(self.menu_inset)),
            ("focus-ring", px(self.focus_ring)),
            ("heading-weight", self.heading_weight.to_string()),
            ("glass-filter", self.glass_filter.to_string()),
            ("glass-lens", self.glass_lens.to_string()),
            // A pane lit is a material tinted all the way; glass that only
            // bends has its lit face for that.
            (
                "glass-lens-lit",
                if ["regular", "clear"]
                    .iter()
                    .any(|m| self.glass_lens.starts_with(m))
                {
                    format!("{} 1", self.glass_lens)
                } else {
                    self.glass_lens.to_string()
                },
            ),
            ("glass-meld", self.glass_meld.to_string()),
            // Glass has a rim in place of a ruled line, which keeps its
            // place in the layout.
            ("glass-line", clear("transparent", "var(--unit-glass-edge)")),
            (
                "glass-rim",
                rim(self.glass_filter != "none", "var(--unit-glass-light)"),
            ),
            (
                "float-rim",
                rim(self.floats_glass(), "var(--unit-glass-light)"),
            ),
            (
                "bar-rim",
                rim(self.floats_glass(), "var(--unit-glass-light)"),
            ),
            (
                "glass-clear",
                clear("rgba(255, 255, 255, 0.12)", "var(--unit-glass)"),
            ),
            (
                "glass-clear-filter",
                clear("blur(2px) saturate(1.3)", self.glass_filter),
            ),
            (
                "glass-clear-lens",
                self.glass_lens.replacen("regular", "clear", 1),
            ),
            ("float", self.float.to_string()),
            ("float-line", self.float_line.to_string()),
            ("float-filter", self.float_filter.to_string()),
            ("float-lens", self.float_lens.to_string()),
            // A bar's own, so that a frame can draw one flat (`Frame`).
            ("bar-lens", self.float_lens.to_string()),
            ("bar", self.bar.to_string()),
            ("bar-filter", self.bar_filter.to_string()),
            ("bar-inset", px(self.bar_inset)),
            // 1 for a bar that fills the screen's edge, and so pads itself
            // by the safe area there; 0 for one that floats, and stands
            // clear of it instead.
            (
                "bar-fills",
                if self.bar_inset > 0.0 { "0" } else { "1" }.to_string(),
            ),
            ("bar-edge", px(self.bar_edge)),
            ("bar-radius", self.bar_radius.to_string()),
            ("bar-shadow", self.bar_shadow.to_string()),
        ]
    }
}

impl Default for Shape {
    fn default() -> Self {
        Shape::DEFAULT
    }
}

/// How a theme's pieces move: how long a change takes, and along what
/// curve. Durations are in milliseconds. A page that asks for less motion
/// ([`MotionSetting::Reduced`], or the system's `prefers-reduced-motion`),
/// and a terminal's cells, take none of it: every duration is 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Motion {
    /// A small change in place: a hover, a press, a switch's knob, a
    /// checkbox filling.
    pub quick: f64,
    /// What appears: a menu, a dialog, a sheet, a toast.
    pub enter: f64,
    /// What goes: quicker than what comes, as a system's menus are.
    pub exit: f64,
    /// The curve of a change and of what appears, as CSS: a
    /// `cubic-bezier()`, or a spring drawn as `linear()`.
    pub ease: &'static str,
    /// The curve of what goes.
    pub ease_exit: &'static str,
    /// How large what appears starts, and what goes ends: 1 fades alone.
    pub grow: f64,
    /// How large a menu starts, and ends, at the corner it opens from:
    /// [`grow`](Motion::grow)'s size, or far smaller for one that pours out
    /// of the control that opened it. 1 for a menu that opens where it is,
    /// and never pours, though it be glass: a desktop's.
    pub pour: f64,
    /// How far, in pixels, what rises from the bottom (a sheet, a toast)
    /// starts below where it ends.
    pub rise: f64,
    /// What travels across the screen: a photo flying out of the spot it
    /// was shown in to fill the window, and back into it as it closes.
    /// Longer than what appears in place, as it goes further.
    pub travel: f64,
}

impl Motion {
    /// unit's own: quick, and settling without a bounce.
    pub const DEFAULT: Motion = Motion {
        quick: 120.0,
        enter: 160.0,
        exit: 120.0,
        ease: "cubic-bezier(0.2, 0, 0, 1)",
        ease_exit: "cubic-bezier(0.4, 0, 1, 1)",
        grow: 0.97,
        pour: 0.97,
        rise: 12.0,
        travel: 300.0,
    };

    /// [`Theme::soft`]'s: a little longer, on a spring that passes its mark
    /// and comes back, as a phone's sheets do.
    pub const SOFT: Motion = Motion {
        quick: 160.0,
        enter: 320.0,
        exit: 160.0,
        ease: "linear(0, 0.13 3.6%, 0.44 9.2%, 0.73 15.4%, 0.92 22%, 1.02 29.3%, 1.045 35.8%, 1.04 42.7%, 1.016 53.5%, 0.999 67%, 1)",
        ease_exit: "cubic-bezier(0.4, 0, 1, 1)",
        grow: 0.94,
        pour: 0.94,
        rise: 24.0,
        travel: 400.0,
    };

    /// [`Theme::glass`]'s: what appears comes on a spring measured from a
    /// phone's own glass menus, frame by frame: at its size in a third of
    /// its time, a twenty-fifth past it at half, and the rest of it
    /// settling. A menu pours out from under a third of its size.
    pub const GLASS: Motion = Motion {
        quick: 120.0,
        enter: 456.0,
        exit: 180.0,
        ease: "linear(0, 0.17 5.4%, 0.24 9%, 0.37 12.6%, 0.5 16.3%, 0.67 20%, 0.77 23.5%, 0.88 29%, 0.96 32.6%, 0.99 36%, 1.015 42%, 1.032 49%, 1.038 54%, 1.028 63.5%, 1.015 74%, 1.004 85%, 1)",
        ease_exit: "cubic-bezier(0.4, 0, 1, 1)",
        grow: 0.92,
        pour: 0.3,
        rise: 24.0,
        travel: 400.0,
    };

    /// [`Theme::sharp`]'s: short, straight, and a fade with no growing.
    pub const SHARP: Motion = Motion {
        quick: 80.0,
        enter: 100.0,
        exit: 80.0,
        ease: "linear",
        ease_exit: "linear",
        grow: 1.0,
        pour: 1.0,
        rise: 0.0,
        travel: 160.0,
    };

    fn entries(&self) -> [(&'static str, String); 5] {
        let ms = |v: f64| format!("{v}ms");
        [
            ("motion-quick", ms(self.quick)),
            ("motion-enter", ms(self.enter)),
            ("motion-exit", ms(self.exit)),
            ("ease", self.ease.to_string()),
            ("ease-exit", self.ease_exit.to_string()),
        ]
    }

    /// The keyframes what appears and what goes are drawn by, with this
    /// motion's growing and rising written into them.
    fn keyframes(&self) -> String {
        let (g, r, p) = (self.grow, self.rise, self.pour);
        format!(
            "@keyframes unit-enter {{ from {{ opacity: 0; transform: scale({g}); }} to {{ opacity: 1; transform: scale(1); }} }}\n\
             @keyframes unit-rise {{ from {{ opacity: 0; transform: translateY({r}px); }} to {{ opacity: 1; transform: translateY(0px); }} }}\n\
             @keyframes unit-fade {{ from {{ opacity: 0; }} to {{ opacity: 1; }} }}\n\
             @keyframes unit-dim {{ from {{ background-color: transparent; }} to {{ background-color: var(--unit-scrim); }} }}\n\
             @keyframes unit-leave {{ from {{ opacity: 1; transform: scale(1); }} to {{ opacity: 0; transform: scale({g}); }} }}\n\
             @keyframes unit-pour {{ from {{ opacity: 0; transform: scale({p}); }} to {{ opacity: 1; transform: scale(1); }} }}\n\
             @keyframes unit-draw-back {{ from {{ opacity: 1; transform: scale(1); }} to {{ opacity: 0; transform: scale({p}); }} }}\n\
             @keyframes unit-sink {{ from {{ opacity: 1; transform: translateY(0px); }} to {{ opacity: 0; transform: translateY({r}px); }} }}\n"
        )
    }
}

impl Default for Motion {
    fn default() -> Self {
        Motion::DEFAULT
    }
}

/// Whether a page moves: as the system asks (`prefers-reduced-motion`,
/// where the renderer reads it), always, or as little as it can. A host
/// that knows the system's setting where a renderer does not (Blitz, on a
/// phone) says it with [`MotionSetting::Full`] or
/// [`MotionSetting::Reduced`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionSetting {
    #[default]
    System,
    Full,
    Reduced,
}

impl MotionSetting {
    /// The root's `data-motion`.
    pub fn attr(self) -> &'static str {
        match self {
            MotionSetting::System => "system",
            MotionSetting::Full => "full",
            MotionSetting::Reduced => "reduced",
        }
    }
}

/// Which appearance a page shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    /// The system's, through `prefers-color-scheme`.
    #[default]
    System,
    Light,
    Dark,
}

impl Appearance {
    /// The root's `data-appearance`.
    pub fn attr(self) -> &'static str {
        match self {
            Appearance::System => "system",
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        }
    }
}

/// How large controls are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    /// For a pointer.
    #[default]
    Regular,
    /// For a finger.
    Touch,
    /// For a terminal's character cells: a renderer that paints the page
    /// into a grid (leaf's terminal host) rather than pixels. Every row a
    /// menu or a dialog has is one cell high — [`Metrics::CELL`]'s control,
    /// 24px — with no rounded corners or shadows, which cells cannot draw.
    /// The host gives the theme its monospace [`Theme::font`], whose advance
    /// is its cell.
    Cell,
}

impl Density {
    /// What suits the device the page is on: [`Density::Touch`] where what
    /// points at it is a finger, [`Density::Regular`] where it is a mouse or
    /// a trackpad. In a browser (a page the browser draws, or one Blitz draws
    /// in a canvas) that is the device's own answer, its `pointer: coarse`;
    /// in a window it is the platform, a phone's and a tablet's being touch,
    /// or the environment's `UNIT_DENSITY` (touch, regular).
    /// It is what [`UnitRoot`](crate::UnitRoot) draws at unless told, and
    /// never [`Density::Cell`], which only a host that draws cells asks for.
    pub fn detected() -> Density {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            let global = js_sys::global();
            let coarse = js_sys::Reflect::get(&global, &"matchMedia".into())
                .ok()
                .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
                .and_then(|f| f.call1(&global, &"(pointer: coarse)".into()).ok())
                .and_then(|query| js_sys::Reflect::get(&query, &"matches".into()).ok())
                .and_then(|matches| matches.as_bool())
                .unwrap_or(false);
            if coarse {
                Density::Touch
            } else {
                Density::Regular
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            use crate::window::Platform;
            match std::env::var("UNIT_DENSITY").as_deref() {
                Ok("touch") => Density::Touch,
                Ok("regular") => Density::Regular,
                _ if matches!(Platform::detected(), Platform::Ios | Platform::Android) => {
                    Density::Touch
                }
                _ => Density::Regular,
            }
        }
    }

    /// The root's `data-density`.
    pub fn attr(self) -> &'static str {
        match self {
            Density::Regular => "regular",
            Density::Touch => "touch",
            Density::Cell => "cell",
        }
    }
}

/// Everything a page's components are drawn with.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// What a page that offers a choice of themes calls it.
    pub name: &'static str,
    pub light: Palette,
    pub dark: Palette,
    pub regular: Metrics,
    pub touch: Metrics,
    pub cell: Metrics,
    /// The font stack.
    pub font: &'static str,
    /// The headings' font stack: a heading, a card's and a dialog's title.
    /// The text's unless a page sets its own, a serif over a sans text.
    pub heading_font: &'static str,
    /// The edges, pills and shadows.
    pub shape: Shape,
    /// How long things take to change, and along what curve.
    pub motion: Motion,
}

/// The system's text face, on each platform.
pub const SYSTEM_FONT: &str = "system-ui, -apple-system, \"Segoe UI\", Roboto, sans-serif";

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: "Unit",
            light: Palette::LIGHT,
            dark: Palette::DARK,
            regular: Metrics::REGULAR,
            touch: Metrics::TOUCH,
            cell: Metrics::CELL,
            font: SYSTEM_FONT,
            heading_font: SYSTEM_FONT,
            shape: Shape::DEFAULT,
            motion: Motion::DEFAULT,
        }
    }
}

impl Theme {
    /// Soft: what Diaryx is drawn in. Diaryx's warm paper and ink and its
    /// blue; rounder corners; faces told apart by fill rather than edge;
    /// groups of rows and cards lifted by a shadow rather than ruled, and
    /// what floats on a wide, soft one. A finger's sizes and a terminal's
    /// cells are unit's own, but rounder for a finger.
    pub fn soft() -> Theme {
        Theme {
            name: "Soft",
            light: Palette::SOFT_LIGHT,
            dark: Palette::SOFT_DARK,
            regular: Metrics::REGULAR.rounded(8.0, 12.0, 6.0),
            touch: Metrics::TOUCH.rounded(12.0, 18.0, 10.0),
            shape: Shape::SOFT,
            motion: Motion::SOFT,
            ..Theme::default()
        }
    }

    /// Glass: unit's own colours and sizes, rounder, with what floats and
    /// the bars made of glass ([`Shape::glassy`]) and appearing on a spring
    /// ([`Motion::GLASS`]). What the page itself is made of, its cards, rows
    /// and fields, is as solid as in unit's own.
    pub fn glass() -> Theme {
        Theme {
            name: "Glass",
            light: Palette::GLASS_LIGHT,
            regular: Metrics::REGULAR.rounded(8.0, 14.0, 6.0),
            touch: Metrics::TOUCH.rounded(12.0, 22.0, 10.0),
            motion: Motion::GLASS,
            ..Theme::default()
        }
        .with_glass()
    }

    /// This theme with what floats, and its bars, made of its glass
    /// ([`Shape::glassy`]): Soft with glass is `Theme::soft().with_glass()`.
    pub fn with_glass(self) -> Theme {
        Theme {
            shape: self.shape.clone().glassy(),
            ..self
        }
    }

    /// Sharp: square corners, every edge ruled in ink, and no shadow but a
    /// flat offset under what floats.
    pub fn sharp() -> Theme {
        Theme {
            name: "Sharp",
            light: Palette::SHARP_LIGHT,
            dark: Palette::SHARP_DARK,
            regular: Metrics::REGULAR.rounded(0.0, 0.0, 0.0),
            touch: Metrics::TOUCH.rounded(0.0, 0.0, 0.0),
            shape: Shape::SHARP,
            motion: Motion::SHARP,
            ..Theme::default()
        }
    }

    /// How long `density` and `setting` let a change take, in milliseconds,
    /// for what Rust times rather than CSS: 0 where nothing moves. The
    /// system's own setting is not known here, and is taken as motion.
    pub fn exit_ms(&self, density: Density, setting: MotionSetting) -> f64 {
        self.timed(self.motion.exit, density, setting)
    }

    /// What appears takes, as [`Theme::exit_ms`] says what goes does.
    pub fn enter_ms(&self, density: Density, setting: MotionSetting) -> f64 {
        self.timed(self.motion.enter, density, setting)
    }

    /// What travels across the screen takes ([`Motion::travel`]), as
    /// [`Theme::exit_ms`] says what goes does.
    pub fn travel_ms(&self, density: Density, setting: MotionSetting) -> f64 {
        self.timed(self.motion.travel, density, setting)
    }

    fn timed(&self, ms: f64, density: Density, setting: MotionSetting) -> f64 {
        if setting == MotionSetting::Reduced || density == Density::Cell {
            0.0
        } else {
            ms
        }
    }

    /// Every theme unit ships, its own first: for a page that offers them.
    pub fn all() -> Vec<Theme> {
        vec![
            Theme::default(),
            Theme::soft(),
            Theme::sharp(),
            Theme::glass(),
            Theme::macos(),
            Theme::ios(),
            Theme::adwaita(),
        ]
    }

    /// The sizes of `density`.
    pub fn metrics(&self, density: Density) -> &Metrics {
        match density {
            Density::Regular => &self.regular,
            Density::Touch => &self.touch,
            Density::Cell => &self.cell,
        }
    }

    /// The custom properties, for the root (`.unit-root`): the light palette
    /// unless the system or the root asks for the dark, and the regular
    /// sizes unless the root asks for touch.
    pub fn css(&self) -> String {
        let mut s = String::new();
        // The palette, and which it is for glass that Blitz draws.
        let palette = |s: &mut String, p: &Palette, scheme: &str| {
            for (name, value) in p.entries() {
                let _ = writeln!(s, "  --unit-{name}: {value};");
            }
            let _ = writeln!(s, "  --unit-glass-scheme: {scheme};");
            // The grey a button on glass is filled with: iOS's.
            let fill = if scheme == "dark" { 0.24 } else { 0.12 };
            let _ = writeln!(s, "  --unit-glass-fill: rgba(118, 118, 128, {fill});");
            // The light on its rim where a browser draws it, as near as
            // shadows come to Blitz's: from the top left, its reflection
            // opposite, a sheen inside them, and a dark hairline round it
            // all that shows glass on a page as pale as its light.
            let (lit, back, sheen, line) = if scheme == "dark" {
                (0.42, 0.26, 0.06, 0.4)
            } else {
                (0.95, 0.75, 0.3, 0.14)
            };
            let _ = writeln!(
                s,
                "  --unit-glass-light: inset 1px 1px 1px -0.5px rgba(255, 255, 255, {lit}), \
                 inset -1px -1px 1px -0.5px rgba(255, 255, 255, {back}), \
                 inset 0 0 0 0.5px var(--unit-glass-edge), \
                 inset 0 0 10px rgba(255, 255, 255, {sheen}), \
                 0 0 0 0.5px rgba(0, 0, 0, {line});"
            );
        };
        let metrics = |s: &mut String, m: &Metrics| {
            for (name, value) in m.entries() {
                let _ = writeln!(s, "  --unit-{name}: {value}px;");
            }
        };
        s.push_str(".unit-root {\n");
        let _ = writeln!(s, "  --unit-font: {};", self.font);
        let _ = writeln!(s, "  --unit-heading-font: {};", self.heading_font);
        // The safe area over a navigation bar and under a tab bar: none, until
        // a bar names its own.
        s.push_str("  --unit-safe-top: 0px;\n  --unit-safe-bottom: 0px;\n");
        // How many places a tab bar has, which each says for itself.
        s.push_str("  --unit-tabs: 1;\n");
        // Where a menu that pours starts from: nowhere but its own place,
        // until a level names the box it opened out of (`layer.rs`).
        s.push_str("  --unit-pour-x: 0px;\n  --unit-pour-y: 0px;\n");
        s.push_str("  --unit-pour-sx: 1;\n  --unit-pour-sy: 1;\n");
        s.push_str("  --unit-pour-rx: 0px;\n  --unit-pour-ry: 0px;\n");
        for (name, value) in self.shape.entries() {
            let _ = writeln!(s, "  --unit-{name}: {value};");
        }
        for (name, value) in self.motion.entries() {
            let _ = writeln!(s, "  --unit-{name}: {value};");
        }
        palette(&mut s, &self.light, "light");
        metrics(&mut s, &self.regular);
        s.push_str("}\n");
        s.push_str(
            "@media (prefers-color-scheme: dark) {\n.unit-root[data-appearance=\"system\"] {\n",
        );
        palette(&mut s, &self.dark, "dark");
        s.push_str("}\n}\n");
        s.push_str(".unit-root[data-appearance=\"dark\"] {\n");
        palette(&mut s, &self.dark, "dark");
        s.push_str("}\n");
        s.push_str(".unit-root[data-density=\"touch\"] {\n");
        metrics(&mut s, &self.touch);
        s.push_str("}\n");
        s.push_str(".unit-root[data-density=\"cell\"] {\n");
        metrics(&mut s, &self.cell);
        // Cells draw no curve and no shadow, whatever the theme's shape.
        s.push_str("  --unit-pill: 0px;\n");
        for shadow in ["control", "surface", "float", "raised"] {
            let _ = writeln!(s, "  --unit-{shadow}-shadow: none;");
        }
        // Nor anything seen through: a pane of glass is a surface there.
        s.push_str("  --unit-glass: var(--unit-surface);\n");
        s.push_str("  --unit-glass-edge: var(--unit-border);\n");
        s.push_str("  --unit-glass-lit: var(--unit-control-hover);\n");
        s.push_str("  --unit-glass-filter: none;\n  --unit-glass-lens: none;\n  --unit-glass-lens-lit: none;\n");
        s.push_str("  --unit-glass-clear: var(--unit-surface);\n");
        s.push_str("  --unit-glass-clear-filter: none;\n  --unit-glass-clear-lens: none;\n");
        s.push_str("  --unit-glass-meld: none;\n");
        s.push_str("  --unit-glass-line: var(--unit-glass-edge);\n");
        for rim in ["glass", "float", "bar"] {
            let _ = writeln!(s, "  --unit-{rim}-rim: 0 0 transparent;");
        }
        // And a bar runs edge to edge, ruled off.
        s.push_str("  --unit-bar-inset: 0px;\n  --unit-bar-edge: 1px;\n  --unit-bar-fills: 1;\n");
        s.push_str("  --unit-glass-thick: var(--unit-surface);\n");
        s.push_str("  --unit-float-filter: none;\n  --unit-bar-filter: none;\n");
        s.push_str("}\n");
        // Less motion, and a terminal's cells: nothing takes any time.
        let still = "  --unit-motion-quick: 0ms;\n  --unit-motion-enter: 0ms;\n  --unit-motion-exit: 0ms;\n";
        let _ = write!(
            s,
            ".unit-root[data-motion=\"reduced\"], .unit-root[data-density=\"cell\"] {{\n{still}}}\n\
             @media (prefers-reduced-motion: reduce) {{\n.unit-root[data-motion=\"system\"] {{\n{still}}}\n}}\n"
        );
        s.push_str(&self.motion.keyframes());
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every property the component styles use is one the theme sets.
    #[test]
    fn every_property_the_styles_use_is_set() {
        let theme = Theme::default().css();
        for used in crate::style::CSS.split("var(").skip(1) {
            let name = &used[..used.find([')', ',']).unwrap()];
            assert!(theme.contains(&format!("{name}:")), "{name} is not set");
        }
    }

    /// A colour and a size never share a name: the root writes both in one
    /// block, so the later would replace the earlier, and every control
    /// would lose its face or its height.
    #[test]
    fn no_colour_and_size_share_a_name() {
        let palette = Palette::LIGHT.entries().map(|(name, _)| name);
        for (name, _) in Metrics::REGULAR.entries() {
            assert!(!palette.contains(&name), "--unit-{name} is both");
        }
    }

    #[test]
    fn dark_is_set_for_the_system_and_when_forced() {
        let css = Theme::default().css();
        assert_eq!(css.matches("--unit-accent: #3b7ff0").count(), 2, "{css}");
        assert!(css.contains("[data-density=\"touch\"]"));
    }

    /// Every theme unit ships sets every property, and is told apart by
    /// its name.
    #[test]
    fn every_shipped_theme_is_whole_and_named() {
        let all = Theme::all();
        let names: Vec<_> = all.iter().map(|t| t.name).collect();
        assert_eq!(
            names,
            ["Unit", "Soft", "Sharp", "Glass", "macOS", "iOS", "Adwaita"]
        );
        let reference = Theme::default().css();
        let declared = |css: &str| -> Vec<String> {
            css.lines()
                .filter_map(|l| l.trim().strip_prefix("--unit-"))
                .map(|l| l[..l.find(':').unwrap()].to_string())
                .collect()
        };
        for theme in &all {
            assert_eq!(
                declared(&theme.css()),
                declared(&reference),
                "{}",
                theme.name
            );
        }
    }

    /// A theme's shape reaches the page: Sharp is square and casts no
    /// shadow, Soft draws its controls without an edge.
    #[test]
    fn a_theme_changes_shapes_as_well_as_colours() {
        let sharp = Theme::sharp().css();
        assert!(sharp.contains("--unit-pill: 0px;"), "{sharp}");
        assert!(sharp.contains("--unit-radius-large: 0px;"), "{sharp}");
        assert!(sharp.contains("--unit-control-shadow: none;"), "{sharp}");
        let soft = Theme::soft().css();
        assert!(soft.contains("--unit-edge: 0px;"), "{soft}");
        assert!(soft.contains("--unit-radius-large: 12px;"), "{soft}");
        assert!(soft.contains("--unit-accent: #2163c0;"), "{soft}");
        // Cells round nothing, in any theme.
        let cell = &soft[soft.find("[data-density=\"cell\"]").unwrap()..];
        assert!(cell.contains("--unit-pill: 0px;") && cell.contains("--unit-float-shadow: none;"));
    }

    /// Each theme moves in its own way, and none moves where less motion is
    /// asked for or in a terminal's cells.
    #[test]
    fn a_theme_says_how_it_moves_and_stillness_wins() {
        let soft = Theme::soft().css();
        assert!(soft.contains("--unit-motion-enter: 320ms;"), "{soft}");
        assert!(soft.contains("--unit-ease: linear(0,"), "{soft}");
        assert!(soft.contains("transform: scale(0.94)"), "{soft}");
        let sharp = Theme::sharp().css();
        assert!(sharp.contains("--unit-ease: linear;"), "{sharp}");
        let still = &soft[soft.find("[data-motion=\"reduced\"]").unwrap()..];
        assert!(
            still.starts_with("[data-motion=\"reduced\"], .unit-root[data-density=\"cell\"] {")
        );
        assert!(still.contains("--unit-motion-enter: 0ms;"));
        assert!(soft.contains("@media (prefers-reduced-motion: reduce)"));
        let t = Theme::soft();
        assert_eq!(t.exit_ms(Density::Regular, MotionSetting::System), 160.0);
        assert_eq!(t.exit_ms(Density::Touch, MotionSetting::Reduced), 0.0);
        assert_eq!(t.exit_ms(Density::Cell, MotionSetting::Full), 0.0);
        assert_eq!(t.travel_ms(Density::Touch, MotionSetting::Full), 400.0);
        assert_eq!(t.travel_ms(Density::Touch, MotionSetting::Reduced), 0.0);
        assert_eq!(t.enter_ms(Density::Cell, MotionSetting::Full), 0.0);
    }

    #[test]
    fn headings_take_their_own_font() {
        let theme = Theme {
            heading_font: "Georgia, serif",
            ..Theme::default()
        };
        let css = theme.css();
        assert!(
            css.contains("--unit-heading-font: Georgia, serif;"),
            "{css}"
        );
        assert!(
            css.contains(&format!("--unit-font: {SYSTEM_FONT};")),
            "{css}"
        );
    }
}

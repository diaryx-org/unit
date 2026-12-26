//! What a platform's own apps look like: a theme drawn after each one's
//! controls, and the [`Look`] that suits the machine the page is on.
//!
//! [`Theme::ios`], [`Theme::macos`] and [`Theme::adwaita`] are themes as
//! unit's others are: values for the same components, drawn by the same
//! renderer, on any platform. They are resemblances and not the platform's
//! controls. A menu that *is* the platform's is another matter, and another
//! setting: [`Presents`].
//!
//! # Where the values come from
//!
//! - **iOS**: the system colours, the switch, the corners of a menu and its
//!   spring are iOS 26's as [UiUi](https://github.com/ktiays/UiUi) (MIT)
//!   records them.
//! - **Adwaita**: libadwaita's stylesheet (its `_colors.scss`,
//!   `_common.scss`, and its buttons, switch and popovers).
//! - **macOS**: the system colours are iOS's, which it shares. Its sizes and
//!   corners are drawn by eye after macOS 26 and measured from nothing.
//!
//! A theme fails no check of the audit's that unit's own passes
//! (`gallery/tests/audit.rs`), and by day the platforms' default blues do:
//! white on them is under 4.5:1. By day the accent is a darker one: GNOME's
//! own `blue_4`, and for Apple's a shade deeper than its blue for Increase
//! Contrast. A few of the reds and the greys of dim text are deeper than the
//! platform's for the same reason.

use crate::present::Presents;
use crate::theme::{Accent, Metrics, Motion, Palette, Shape, SwitchSize, Theme, ThumbSize};
use crate::window::Platform;

/// Everything a page takes from the platform it is on: a theme drawn after
/// the platform's controls, the accent the user chose, and the platform's
/// own menus. [`UnitRoot`](crate::UnitRoot) draws it unless given a theme; its
/// three settings can be taken one at a time:
///
/// ```ignore
/// let look = use_hook(Look::platform);
/// rsx! {
///     UnitRoot { theme: look.theme, accent: look.accent, presents: look.presents, /* … */ }
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub theme: Theme,
    pub accent: Accent,
    pub presents: Presents,
}

impl Look {
    /// The look of the machine the page is on ([`Platform::detected`]), a
    /// browser's machine included: macOS's, iOS's, or on Linux GNOME's.
    /// Anywhere else, where unit has no theme drawn after the platform, it is
    /// [`Theme::default`]. It is what [`UnitRoot`](crate::UnitRoot) draws
    /// unless given a theme.
    ///
    /// The accent and the menus are asked of the system, and are the theme's
    /// and unit's own where it gives none: the accent wants the `apple`
    /// feature, and the menus a presenter
    /// ([`Unit::set_presenter`](crate::Unit::set_presenter)).
    pub fn platform() -> Look {
        Look::of(Platform::detected())
    }

    /// The look of `platform`, on whatever machine this is.
    pub fn of(platform: Platform) -> Look {
        let theme = match platform {
            Platform::Mac => Theme::macos(),
            Platform::Ios => Theme::ios(),
            Platform::Linux => Theme::adwaita(),
            Platform::Android | Platform::Windows | Platform::Other => Theme::default(),
        };
        Look {
            theme,
            accent: Accent::System,
            presents: Presents::System,
        }
    }
}

impl Palette {
    /// [`Theme::ios`]'s light: a grouped page, white groups on it, and
    /// controls in the system's translucent fills.
    pub const IOS_LIGHT: Palette = Palette {
        bg: "#f2f2f7",
        surface: "#ffffff",
        control: "rgba(118, 118, 128, 0.12)",
        control_hover: "rgba(118, 118, 128, 0.2)",
        field: "#ffffff",
        track: "rgba(118, 118, 128, 0.12)",
        raised: "#ffffff",
        text: "#000000",
        dim: "#5b5b5f",
        border: "#8e8e93",
        separator: "rgba(60, 60, 67, 0.12)",
        accent: "#1a62dc",
        accent_text: "#ffffff",
        danger: "#dc1129",
        success: "#008932",
        warning: "#c55300",
        focus: "#1a62dc",
        scrim: "rgba(0, 0, 0, 0.2)",
        selection: "#d2e2fd",
        shadow: "rgba(0, 0, 0, 0.14)",
        shadow_soft: "rgba(0, 0, 0, 0.05)",
        glass: "rgba(255, 255, 255, 0.4)",
        glass_edge: "rgba(255, 255, 255, 0.6)",
        glass_lit: "rgba(255, 255, 255, 0.85)",
        glass_thick: "rgba(255, 255, 255, 0.78)",
        switch_on: Some("#34c759"),
        menu_hot: Some(("rgba(118, 118, 128, 0.12)", "#000000")),
        faces: None,
    };

    /// [`Theme::ios`]'s dark: black, and greys that rise from it.
    pub const IOS_DARK: Palette = Palette {
        bg: "#000000",
        surface: "#1c1c1e",
        control: "rgba(118, 118, 128, 0.24)",
        control_hover: "rgba(118, 118, 128, 0.36)",
        field: "#1c1c1e",
        track: "rgba(118, 118, 128, 0.24)",
        raised: "#636366",
        text: "#ffffff",
        dim: "#aeaeb2",
        border: "#636366",
        separator: "rgba(84, 84, 88, 0.5)",
        accent: "#0091ff",
        accent_text: "#ffffff",
        danger: "#ff6165",
        success: "#30d158",
        warning: "#ff9230",
        focus: "#0091ff",
        scrim: "rgba(0, 0, 0, 0.48)",
        selection: "#0a3a66",
        shadow: "rgba(0, 0, 0, 0.5)",
        shadow_soft: "rgba(0, 0, 0, 0.3)",
        glass: "rgba(44, 44, 48, 0.32)",
        glass_edge: "rgba(255, 255, 255, 0.18)",
        glass_lit: "rgba(255, 255, 255, 0.32)",
        glass_thick: "rgba(36, 36, 38, 0.6)",
        switch_on: Some("#30d158"),
        menu_hot: Some(("rgba(118, 118, 128, 0.24)", "#ffffff")),
        faces: Some(["#dc1129", "#008932", "#c55300"]),
    };

    /// [`Theme::macos`]'s light: a white window, and grey faces with no edge.
    pub const MACOS_LIGHT: Palette = Palette {
        bg: "#ffffff",
        surface: "#ffffff",
        control: "#ebebed",
        control_hover: "#e1e1e4",
        track: "#e6e6e9",
        text: "#262626",
        dim: "#606064",
        border: "#c6c6ca",
        separator: "#e5e5e7",
        glass_thick: "rgba(255, 255, 255, 0.82)",
        switch_on: None,
        menu_hot: None,
        ..Palette::IOS_LIGHT
    };

    /// [`Theme::macos`]'s dark.
    pub const MACOS_DARK: Palette = Palette {
        bg: "#1e1e1e",
        surface: "#292929",
        control: "#3a3a3c",
        control_hover: "#464649",
        field: "#2c2c2e",
        track: "#3a3a3c",
        text: "#e6e6e6",
        dim: "#a5a5aa",
        separator: "#38383a",
        glass_thick: "rgba(40, 40, 42, 0.68)",
        switch_on: None,
        menu_hot: None,
        ..Palette::IOS_DARK
    };

    /// [`Theme::adwaita`]'s light. libadwaita writes most of its greys as
    /// the text's colour let through; here they are what that comes to.
    pub const ADWAITA_LIGHT: Palette = Palette {
        bg: "#fafafb",
        surface: "#ffffff",
        control: "#e6e6e8",
        control_hover: "#dcdcde",
        field: "#ffffff",
        track: "#dcdcde",
        raised: "#ffffff",
        text: "#333338",
        dim: "#5c5c61",
        border: "#c0c0c3",
        separator: "#e1e1e2",
        accent: "#1c71d8",
        accent_text: "#ffffff",
        // The colours it gives words, which its fills are lighter than.
        danger: "#c30000",
        success: "#007c3d",
        warning: "#905400",
        focus: "#1c71d8",
        scrim: "rgba(0, 0, 6, 0.25)",
        selection: "#cde0f7",
        shadow: "rgba(0, 0, 0, 0.09)",
        shadow_soft: "rgba(0, 0, 6, 0.05)",
        glass: "#ffffff",
        glass_edge: "#e1e1e2",
        glass_lit: "#ebebed",
        glass_thick: "#ffffff",
        switch_on: None,
        menu_hot: Some(("#ebebec", "#333338")),
        faces: None,
    };

    /// [`Theme::adwaita`]'s dark.
    pub const ADWAITA_DARK: Palette = Palette {
        bg: "#222226",
        surface: "#343437",
        control: "#48484b",
        control_hover: "#535356",
        field: "#2e2e32",
        track: "#48484b",
        raised: "#6a6a6d",
        text: "#ffffff",
        dim: "#b8b8ba",
        border: "#6a6a6d",
        separator: "#48484b",
        accent: "#3584e4",
        accent_text: "#ffffff",
        danger: "#ff877b",
        success: "#64eca5",
        warning: "#ffc13f",
        focus: "#81d0ff",
        scrim: "rgba(0, 0, 6, 0.5)",
        selection: "#2b4c75",
        shadow: "rgba(0, 0, 0, 0.3)",
        shadow_soft: "rgba(0, 0, 6, 0.2)",
        glass: "#343437",
        glass_edge: "#48484b",
        glass_lit: "#535356",
        glass_thick: "#343437",
        switch_on: None,
        menu_hot: Some(("#4e4e52", "#ffffff")),
        faces: Some(["#c01c28", "#007c3d", "#905400"]),
    };
}

impl Theme {
    /// iOS 26: capsules, wide green switches, white groups on grey, and what
    /// floats made of glass, a menu pouring out of its button on the
    /// system's own spring. At a finger's sizes the controls are a phone's;
    /// at a pointer's they are those drawn smaller.
    pub fn ios() -> Theme {
        Theme {
            name: "iOS",
            light: Palette::IOS_LIGHT,
            dark: Palette::IOS_DARK,
            regular: Metrics::REGULAR
                .rounded(12.0, 16.0, 10.0)
                .floating(18.0)
                .switching(SwitchSize::new(40.0, 18.0, 23.0))
                .sliding(ThumbSize::new(25.0, 16.0, 12.0)),
            touch: Metrics::TOUCH
                .rounded(22.0, 26.0, 20.0)
                .floating(32.0)
                .switching(SwitchSize::new(63.0, 28.0, 37.0))
                .sliding(ThumbSize::new(37.0, 24.0, 18.0)),
            shape: Shape {
                edge: 0.0,
                surface_edge: 0.0,
                control_shadow: "none",
                surface_shadow: "none",
                menu_inset: 10.0,
                heading_weight: 600,
                ..Shape::DEFAULT
            }
            .glassy(),
            motion: Motion {
                // A menu's spring, of response 0.32 s and damping 0.8, and
                // the time it takes to settle.
                enter: 396.0,
                ease: "linear(0, 0.024 3%, 0.085 6%, 0.168 9%, 0.262 12%, 0.394 16%, 0.519 20%, 0.657 25%, 0.77 30%, 0.87 36%, 0.937 42%, 0.988 50%, 1.009 58%, 1.015 68%, 1.011 80%, 1)",
                ..Motion::GLASS
            },
            ..Theme::default()
        }
    }

    /// macOS 26: a pointer's sizes, faces by fill, the accent under a menu's
    /// lit row, and what floats made of glass that opens where it is and
    /// fades as it goes: a Mac's menus do not pour.
    pub fn macos() -> Theme {
        Theme {
            name: "macOS",
            light: Palette::MACOS_LIGHT,
            dark: Palette::MACOS_DARK,
            regular: Metrics::REGULAR
                .rounded(7.0, 12.0, 5.0)
                .floating(13.0)
                .switching(SwitchSize::new(36.0, 18.0, 20.0)),
            touch: Metrics::TOUCH
                .rounded(14.0, 20.0, 12.0)
                .floating(24.0)
                .switching(SwitchSize::new(63.0, 28.0, 37.0)),
            shape: Shape {
                edge: 0.0,
                control_shadow: "none",
                surface_shadow: "none",
                focus_ring: 3.0,
                heading_weight: 600,
                ..Shape::DEFAULT
            }
            .glassy(),
            motion: Motion {
                enter: 120.0,
                exit: 160.0,
                grow: 1.0,
                pour: 1.0,
                ..Motion::DEFAULT
            },
            ..Theme::default()
        }
    }

    /// GNOME's Adwaita, as libadwaita draws it: tall controls faced by fill,
    /// white cards on an off-white window, popovers on a soft shadow with a
    /// grey row under the pointer, and nothing made of glass.
    pub fn adwaita() -> Theme {
        const FONT: &str = "\"Adwaita Sans\", Cantarell, system-ui, sans-serif";
        const SWITCH: SwitchSize = SwitchSize::new(46.0, 26.0, 22.0);
        Theme {
            name: "Adwaita",
            light: Palette::ADWAITA_LIGHT,
            dark: Palette::ADWAITA_DARK,
            regular: Metrics {
                control: 34.0,
                // 11pt.
                font_size: 14.7,
                ..Metrics::REGULAR
            }
            .rounded(9.0, 12.0, 6.0)
            .floating(15.0)
            .switching(SWITCH),
            touch: Metrics::TOUCH
                .rounded(9.0, 12.0, 9.0)
                .floating(15.0)
                .switching(SWITCH),
            font: FONT,
            heading_font: FONT,
            shape: Shape {
                edge: 0.0,
                surface_edge: 0.0,
                float_edge: 0.0,
                control_shadow: "none",
                surface_shadow: "0 0 0 1px var(--unit-shadow-soft), 0 1px 3px 1px var(--unit-shadow-soft), 0 2px 6px 2px var(--unit-shadow-soft)",
                float_shadow: "0 0 0 1px var(--unit-shadow-soft), 0 1px 5px 1px var(--unit-shadow), 0 2px 14px 3px var(--unit-shadow-soft)",
                raised_shadow: "0 2px 4px var(--unit-shadow)",
                menu_inset: 6.0,
                glass_filter: "none",
                glass_lens: "none",
                glass_meld: "none",
                ..Shape::DEFAULT
            },
            motion: Motion {
                quick: 200.0,
                enter: 200.0,
                exit: 150.0,
                ease: "cubic-bezier(0.25, 0.46, 0.45, 0.94)",
                ..Motion::DEFAULT
            },
            ..Theme::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Mac's menus are glass and open in place; a phone's pour.
    #[test]
    fn a_macs_menus_are_glass_that_does_not_pour() {
        let (mac, phone) = (Theme::macos(), Theme::ios());
        assert!(mac.shape.floats_glass() && phone.shape.floats_glass());
        assert_eq!(mac.motion.pour, 1.0);
        assert!(phone.motion.pour < 1.0);
        assert!(!Theme::adwaita().shape.floats_glass());
    }

    /// A platform's own switch, lit row and corners reach the page, and a
    /// theme that names none has the accent's.
    #[test]
    fn a_platforms_own_pieces_reach_the_page() {
        let css = Theme::ios().css();
        for set in [
            "--unit-switch-on: #34c759;",
            "--unit-menu-hot-text: #000000;",
            "--unit-menu-hot-danger-text: #dc1129;",
            "--unit-radius-float: 32px;",
            "--unit-switch-width: 63px;",
            // Between the insets, less the knob.
            "--unit-switch-travel: 22px;",
        ] {
            assert!(css.contains(set), "{set}\n{css}");
        }
        let own = Theme::default().css();
        let accent = Theme::default().light.accent;
        assert!(own.contains(&format!("--unit-switch-on: {accent};")));
        assert!(own.contains(&format!("--unit-menu-hot: {accent};")));
    }

    #[test]
    fn the_platforms_look_asks_the_system_for_the_rest() {
        let look = Look::platform();
        assert_eq!(look.accent, Accent::System);
        assert_eq!(look.presents, Presents::System);
        #[cfg(target_os = "linux")]
        assert_eq!(look.theme, Theme::adwaita());
    }
}

//! The window a page is in, and the machine it is on: three questions, asked
//! apart, since one device answers them in any mix (an iPad is iOS, touched,
//! and as wide as a desktop's window).
//!
//! | Question | Answered by | Decides |
//! |---|---|---|
//! | Whose machine is it? | [`Platform::detected`] | the [`Look`](crate::Look): theme, glass, menus |
//! | What points at it? | [`Density::detected`] | how large controls are |
//! | How much room is there? | [`Window::layout`] | a sidebar or a dock ([`Frame`](crate::Frame)) |
//!
//! A host tells unit the window's facts ([`Unit::set_viewport`],
//! [`Unit::set_insets`], [`Unit::set_keyboard`], [`Unit::set_system_dark`],
//! [`Unit::set_system_still`]); `unit-native`'s `Host` is one that tells it
//! all of them. A page reads them back with [`Unit::window`].
//!
//! On a desktop the environment can stand in for a device, so that any app
//! on unit can be looked at as a phone draws it: `UNIT_PLATFORM=ios`,
//! `UNIT_DENSITY=touch`, and with `unit-native`'s host
//! `UNIT_SAFE=59,0,34,0` and `UNIT_KEYBOARD=336`.

use dioxus::prelude::*;

use crate::theme::{Appearance, Density};
use crate::unit::{Insets, Unit};

/// The system a page is shown on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Mac,
    /// An iPhone's or an iPad's.
    Ios,
    Linux,
    Android,
    Windows,
    /// None unit knows.
    Other,
}

impl Platform {
    /// The platform a native build is for.
    #[cfg(not(target_arch = "wasm32"))]
    const BUILT: Platform = if cfg!(target_os = "macos") {
        Platform::Mac
    } else if cfg!(target_os = "ios") {
        Platform::Ios
    } else if cfg!(target_os = "linux") {
        Platform::Linux
    } else if cfg!(target_os = "android") {
        Platform::Android
    } else if cfg!(target_os = "windows") {
        Platform::Windows
    } else {
        Platform::Other
    };

    /// The machine the page is shown on. In a browser that is the browser's
    /// own machine, by what it says of itself; anywhere else, what the page
    /// was built for, or `UNIT_PLATFORM` (mac, ios, linux, android, windows).
    ///
    /// A page rendered on a server is on the server's machine and not its
    /// reader's: give such a page's root a theme.
    pub fn detected() -> Platform {
        #[cfg(target_arch = "wasm32")]
        {
            let global = js_sys::global();
            let get = |of: &wasm_bindgen::JsValue, name: &str| {
                js_sys::Reflect::get(of, &name.into()).unwrap_or(wasm_bindgen::JsValue::UNDEFINED)
            };
            let navigator = get(&global, "navigator");
            let agent = get(&navigator, "userAgent").as_string().unwrap_or_default();
            let fingers = get(&navigator, "maxTouchPoints").as_f64().unwrap_or(0.0);
            Platform::of_browser(&agent, fingers)
        }
        #[cfg(not(target_arch = "wasm32"))]
        std::env::var("UNIT_PLATFORM")
            .ok()
            .and_then(|name| Platform::named(&name))
            .unwrap_or(Platform::BUILT)
    }

    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    fn named(name: &str) -> Option<Platform> {
        Some(match name {
            "mac" | "macos" => Platform::Mac,
            "ios" => Platform::Ios,
            "linux" => Platform::Linux,
            "android" => Platform::Android,
            "windows" => Platform::Windows,
            _ => return None,
        })
    }

    /// The machine a browser's user agent names. An iPad's says it is a
    /// Mac's, and no Mac has a screen that takes `fingers`.
    #[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
    fn of_browser(agent: &str, fingers: f64) -> Platform {
        let has = |name: &str| agent.contains(name);
        if has("iPhone") || has("iPad") || has("iPod") || (has("Macintosh") && fingers > 1.0) {
            Platform::Ios
        } else if has("Macintosh") {
            Platform::Mac
        } else if has("Android") {
            Platform::Android
        } else if has("Windows") {
            Platform::Windows
        } else if has("Linux") || has("X11") {
            Platform::Linux
        } else {
            Platform::Other
        }
    }
}

/// How a window is laid out, by its size and never by its platform.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// One column, what goes elsewhere in a dock along the bottom.
    #[default]
    Narrow,
    /// Room for a sidebar beside the page.
    Wide,
}

/// The width from which a window has room for a sidebar, and below which a
/// [`Placement::Sheet`](crate::Placement::Sheet) sits along its bottom, in
/// CSS pixels.
pub const WIDE: f64 = 720.0;

/// The height below which a touch screen wider than it is tall is a phone
/// held sideways, in CSS pixels. An iPhone's safe area is at most 420 tall
/// that way; the shortest iPad is 744.
pub const SHORT: f64 = 500.0;

/// The window as its host last told it ([`Unit::window`]), in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Window {
    /// The whole window, safe area and all; 0 × 0 where no host has said.
    pub width: f64,
    pub height: f64,
    /// The edges the page's content keeps clear of.
    pub safe: Insets,
    /// How far the soft keyboard covers the window from its bottom, the
    /// safe area under it included; 0 while it is down.
    pub keyboard: f64,
    /// Whether what points at it is a finger.
    pub touch: bool,
}

impl Window {
    /// The width inside the safe area.
    pub fn inner_width(&self) -> f64 {
        (self.width - self.safe.left - self.safe.right).max(0.0)
    }

    /// The height inside the safe area, the keyboard not counted: a phone
    /// does not turn as its keyboard comes up.
    pub fn inner_height(&self) -> f64 {
        (self.height - self.safe.top - self.safe.bottom).max(0.0)
    }

    /// A phone held sideways: wide enough for a sidebar and too short for
    /// one.
    pub fn sideways(&self) -> bool {
        self.touch && self.inner_height() < SHORT && self.inner_width() > self.inner_height()
    }

    /// Whether there is room for a sidebar. A window whose size no host has
    /// told is a phone's under a finger and a desktop's under a pointer.
    pub fn layout(&self) -> Layout {
        let wide = if self.width <= 0.0 || self.height <= 0.0 {
            !self.touch
        } else {
            self.inner_width() >= WIDE && !self.sideways()
        };
        if wide { Layout::Wide } else { Layout::Narrow }
    }

    pub fn is_wide(&self) -> bool {
        self.layout() == Layout::Wide
    }

    /// How far content keeps from the window's bottom: the safe area, or
    /// the keyboard while it is up.
    pub fn bottom(&self) -> f64 {
        self.safe.bottom.max(self.keyboard)
    }
}

/// What the system says of itself that the renderer does not pass on:
/// `None` where nobody knows, and the renderer's own answer stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct System {
    pub dark: Option<bool>,
    pub still: Option<bool>,
}

impl Unit {
    /// The window the page is in. A component that reads it is drawn again
    /// when it changes, and not when a menu opens.
    pub fn window(&self) -> Window {
        let (width, height) = *self.size.read();
        let (safe, keyboard) = *self.edges.read();
        Window {
            width,
            height,
            safe,
            keyboard,
            touch: *self.density.peek() == Density::Touch,
        }
    }

    /// Whether the system draws dark, where the host can say and the
    /// renderer cannot: UIKit is not asked by winit, so on a phone a page
    /// left to `prefers-color-scheme` is always light. `None` leaves it to
    /// the renderer. It holds where the page's appearance is the system's.
    pub fn set_system_dark(&self, dark: Option<bool>) {
        let mut s = self.system;
        if s.peek().dark != dark {
            s.write().dark = dark;
        }
    }

    /// Whether the system asks for less motion, likewise: a browser knows,
    /// and Blitz does not. It holds where the page's motion is the system's.
    pub fn set_system_still(&self, still: Option<bool>) {
        let mut s = self.system;
        if s.peek().still != still {
            s.write().still = still;
        }
    }

    /// Whether the page is drawn dark, for what a page colours from Rust:
    /// its appearance, or the system's where that is what it follows. Light
    /// where nobody has said.
    pub fn dark(&self) -> bool {
        match *self.appearance.read() {
            Appearance::Light => false,
            Appearance::Dark => true,
            Appearance::System => self.system.read().dark.unwrap_or(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(width: f64, height: f64, touch: bool) -> Window {
        Window {
            width,
            height,
            touch,
            ..Window::default()
        }
    }

    #[test]
    fn a_browser_says_whose_machine_it_is_on() {
        let mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15";
        assert_eq!(Platform::of_browser(mac, 0.0), Platform::Mac);
        assert_eq!(Platform::of_browser(mac, 5.0), Platform::Ios, "an iPad");
        for (agent, is) in [
            ("(iPhone; CPU iPhone OS 26_0 like Mac OS X)", Platform::Ios),
            ("(Linux; Android 16; Pixel 9)", Platform::Android),
            ("(X11; Linux aarch64)", Platform::Linux),
            ("(Windows NT 10.0; Win64; x64)", Platform::Windows),
            ("", Platform::Other),
        ] {
            assert_eq!(Platform::of_browser(agent, 1.0), is, "{agent}");
        }
    }

    #[test]
    fn room_for_a_sidebar_is_the_windows_and_not_the_platforms() {
        assert!(!window(393.0, 852.0, true).is_wide(), "a phone");
        let sideways = Window {
            safe: Insets {
                top: 0.0,
                right: 59.0,
                bottom: 21.0,
                left: 59.0,
            },
            ..window(852.0, 393.0, true)
        };
        assert!(sideways.sideways() && !sideways.is_wide(), "held sideways");
        assert!(window(744.0, 1133.0, true).is_wide(), "an iPad mini");
        assert!(window(1200.0, 400.0, false).is_wide(), "a short window");
        assert!(!window(500.0, 900.0, false).is_wide(), "a narrow one");
        // No size told.
        assert!(window(0.0, 0.0, false).is_wide());
        assert!(!window(0.0, 0.0, true).is_wide());
    }

    #[test]
    fn a_keyboard_does_not_turn_a_tablet_into_a_phone() {
        let w = Window {
            keyboard: 400.0,
            ..window(1133.0, 744.0, true)
        };
        assert!(w.is_wide());
        assert_eq!(w.bottom(), 400.0);
    }
}

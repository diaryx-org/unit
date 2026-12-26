//! What the window a page of [unit](mod@unit)'s components is in gives it:
//! the window's facts, told to unit as they change ([`Host`]), and the
//! system's own menus.
//!
//! ```ignore
//! rsx! { UnitRoot { unit_native::Host {} /* the page */ } }
//! ```
//!
//! # The system's menus
//!
//! unit draws its menus itself unless the page asks for the system's
//! ([`unit::Presents::System`]), and then asks its host for them. This is
//! what a host gives it: a [`Presenter`] for the window the page is in.
//!
//! ```ignore
//! let unit = use_unit();
//! let window = dioxus_native::use_window();
//! use_hook(|| unit.set_presenter(unit_native::presenter(&*window)));
//! ```
//!
//! | | |
//! |---|---|
//! | macOS | an `NSMenu`, popped up at the pointer |
//! | iOS 17.4 and later | a `UIMenu`, a button's pull-down menu, opened at the finger |
//! | anything else | none: [`presenter`] is `None`, and unit draws the menu |
//!
//! # What the system's menu leaves out
//!
//! It shows labels, ticks, submenus, separators, headings, what is disabled,
//! and an icon of [`unit::icon::paths`] as the SF Symbol that means the same;
//! a page's own path has no symbol, and none is shown. A dot of colour is
//! not shown. A Mac's shows shortcuts and has no red for what destroys; an
//! iPhone's has the red and no shortcuts. A palette is a row of small items
//! on an iPhone, and rows of the menu on a Mac. A menu that needs what is
//! left out stays unit's: `ContextMenu { presents: Presents::Unit, … }`.

use std::rc::Rc;

use raw_window_handle::HasWindowHandle;
use unit::Presenter;

#[cfg(target_arch = "wasm32")]
mod browser;
mod host;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "macos")]
mod macos;
// What only one of the two uses is unused on the other, and on neither.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod translate;
#[cfg(target_os = "ios")]
mod uikit;

pub use host::{
    Host, Measured, Supply, Watch, equip, keyboard_top, measure, sleep, supply, use_measured, watch,
};

/// What shows the system's menus over `window`, for
/// [`Unit::set_presenter`](unit::Unit::set_presenter): `None` where this
/// crate has nothing for the platform, off the main thread, or where the
/// window has no view yet.
pub fn presenter(window: &(impl HasWindowHandle + ?Sized)) -> Option<Rc<dyn Presenter>> {
    let handle = window.window_handle().ok()?.as_raw();
    #[cfg(target_os = "macos")]
    return macos::Menus::over(handle).map(|m| Rc::new(m) as Rc<dyn Presenter>);
    #[cfg(target_os = "ios")]
    return ios::Menus::over(handle).map(|m| Rc::new(m) as Rc<dyn Presenter>);
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _ = handle;
        None
    }
}

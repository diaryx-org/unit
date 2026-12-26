//! unit — components for Dioxus that work the same on the web and on
//! dioxus-native (Blitz), on a desktop and on a phone, and that assistive
//! tech reads on each.
//!
//! Buttons, toggles, checkboxes, switches, radio groups, segmented
//! controls, sliders, text fields, one-time codes, selects, menus with
//! submenus, context menus, chips, tabs, list boxes, disclosures, rows in
//! groups, a phone's navigation stack and its navigation and tab bars, a tree, dialogs, action
//! sheets, modals and sheets, toasts, a long press, icons, and the layout
//! and text round them; and for browsing files and photos, a grid of tiles
//! and a table of rows that choose as a desktop's file browser does, a
//! path of folders, a search, a page for nothing found, and a photo
//! viewer — in a theme of CSS custom properties, light and
//! dark, at a pointer's density or a finger's.
//!
//! # Why it is built the way it is
//!
//! A component library for a browser leans on things Blitz does not have,
//! and unit leans on none of them:
//!
//! | A browser's library | Under Blitz | Here |
//! |---|---|---|
//! | closes a menu on Escape and on a press outside through `document::eval`, a JavaScript listener | `eval` is a no-op: a menu never closes | a backdrop under an open menu takes the press outside; keys reach the page's own handler first ([`Unit::key`]) |
//! | moves DOM focus with `MountedData::set_focus` from a task | Blitz polls tasks while it holds its document borrowed: a panic | the page keeps its own focus ([`use_focus`]), set by a press and by the renderer's Tab |
//! | presses a focused button on Return and Space | Blitz does not | the page does, where the renderer does not ([`Kind::Button`]) |
//! | acts on mouse events | a finger sends pointer and touch events, no mouse events | pointer events and `click`, which every renderer sends for every pointer |
//! | makes a menu when it opens, inside its button | Blitz lays out an absolutely positioned element on the first paint and not when a later frame inserts it | one overlay at the page's root, mounted from the first frame |
//! | measures an element to place a popup or read a slider | measuring needs the DOM, borrowed by Blitz | geometry computed from known sizes ([`menu::Sizes`]); a slider's track divided into stops |
//!
//! None of that breaks a browser: a backdrop, a page-kept focus and pointer
//! events behave the same on the web.
//!
//! **Accessibility** is ARIA on real elements: `<button>` where it can be,
//! `role` and `aria-checked`, `aria-selected`, `aria-expanded`,
//! `aria-valuenow`, `aria-modal`, labels by `aria-label` and
//! `aria-labelledby`. A browser reads them as it reads any page; Blitz
//! builds an AccessKit tree from the same attributes, which VoiceOver,
//! TalkBack and UI automation read.
//!
//! # Using it
//!
//! ```ignore
//! use unit::prelude::*;
//!
//! fn App() -> Element {
//!     let mut on = use_signal(|| false);
//!     rsx! {
//!         UnitRoot {
//!             Switch { on: on(), onchange: move |v| on.set(v), "Wrap lines" }
//!             Button { variant: Variant::Primary, onpress: move |_| {}, "Save" }
//!         }
//!     }
//! }
//! ```
//!
//! On the web and under dioxus-native's `launch`, that is all. A host that
//! reads keys itself — an editor taking them from winit — passes
//! `keys: Keys::Host` and calls [`Unit::key`] and [`Unit::text`] before it
//! uses a key, and gives keys to the renderer while [`Unit::typing`].

pub mod actions;
pub mod components;
pub mod dialog;
pub mod icon;
pub mod layer;
mod lens;
#[cfg(all(feature = "apple", target_os = "macos"))]
mod macos;
pub mod menu;
mod platform;
pub mod present;
pub mod scroll;
pub mod selection;
mod style;
pub mod theme;
mod unit;
pub mod window;
pub mod zoom;

pub use actions::{ActionSheet, SheetAction};
pub use components::bars::{BarItem, NavBar, TabBar, Tree, TreeRow};
pub use components::button::{Button, Pressable, ToggleButton, Variant};
pub use components::choice::{
    Checkbox, Orientation, RadioGroup, Segmented, Stepper, Swatch, SwatchAction, Swatches, Switch,
};
pub use components::code_field::CodeField;
pub use components::collection::{Column, Sort, Table, TableRow, Tile, TileGrid};
pub use components::file_button::FileButton;
pub use components::frame::{
    BAR, DOCK, Dock, DockButton, DockItem, Frame, SIDEBAR, Sidebar, SidebarButton, ToolGap,
    Toolbar, use_room,
};
pub use components::hold::{Hold, LongPress, use_hold};
pub use components::layout::{
    Align, Axis, Badge, Callout, Card, Divider, EmptyState, Field, Glass, GlassGroup, Heading,
    Progress, Spacer, Stack, Text,
};
pub use components::list::{Accessory, Row, Section};
pub use components::menus::{Chips, Choice, ContextMenu, MENU_GAP, MenuButton, Select, left_top};
pub use components::modal::{ActionStyle, Alert, AlertAction, Modal, Placement};
pub use components::nav_stack::{NavStack, Place, use_front};
pub use components::navigation::{Breadcrumbs, Disclosure, ListBox, Tabs};
pub use components::scrollbar::ScrollBar;
pub use components::slider::Slider;
pub use components::text_field::{InputKind, SearchField, TextArea, TextField};
pub use components::viewer::{Photo, PhotoViewer};
pub use dialog::{Answer, Dialog};
pub use icon::{Icon, Ink};
pub use layer::{Toast, Tone};
pub use menu::{Entry, Item};
pub use platform::Look;
pub use present::{Presenter, Presents, Reply, SystemMenu};
pub use selection::{Pick, Selection};
pub use style::CSS;
pub use theme::{
    Accent, Appearance, Density, Metrics, Motion, MotionSetting, Palette, Shape, SwitchSize, Theme,
    ThumbSize,
};
pub use unit::{
    Clipboard, Focus, Insets, Keys, Kind, Unit, UnitRoot, next_id, use_focus, use_unit,
    use_unit_provider,
};
pub use window::{Layout, Platform, Window};
pub use zoom::Spot;

/// Everything a page uses, at once.
pub mod prelude {
    pub use crate::{
        Accent, Accessory, ActionSheet, ActionStyle, Alert, AlertAction, Align, Answer, Appearance,
        Axis, Badge, BarItem, Breadcrumbs, Button, Callout, Card, Checkbox, Chips, Choice,
        CodeField, Column, ContextMenu, Density, Dialog, Disclosure, Divider, Dock, DockButton,
        DockItem, EmptyState, Entry, Field, FileButton, Frame, Glass, GlassGroup, Heading, Icon,
        Ink, InputKind, Item, Keys, ListBox, LongPress, Look, MenuButton, Modal, MotionSetting,
        NavBar, NavStack, Orientation, Photo, PhotoViewer, Pick, Place, Placement, Presents,
        Pressable, Progress, RadioGroup, Row, ScrollBar, SearchField, Section, Segmented, Select,
        Selection, SheetAction, Sidebar, SidebarButton, Slider, Sort, Spacer, Spot, Stack, Stepper,
        Swatch, SwatchAction, Swatches, Switch, TabBar, Table, TableRow, Tabs, Text, TextArea,
        TextField, Theme, Tile, TileGrid, Toast, ToggleButton, Tone, ToolGap, Toolbar, Tree,
        TreeRow, Unit, UnitRoot, Variant, use_front, use_room, use_unit,
    };
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
    use dioxus::prelude::*;

    use crate::prelude::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn a_page_renders_its_overlay_with_nothing_open() {
        fn Page() -> Element {
            rsx! {
                UnitRoot {
                    MenuButton { entries: vec![Item::new(1, "Bold").into()], onpick: |_| {}, "Format" }
                }
            }
        }
        let html = render(Page);
        assert!(
            html.contains("unit-layer") && html.contains("unit-backdrop"),
            "{html}"
        );
        // Every menu level is in the tree from the first frame, hidden.
        assert_eq!(
            html.matches("class=\"unit-menu\"").count(),
            crate::layer::LEVELS,
            "{html}"
        );
        assert!(html.contains("aria-haspopup=\"menu\""), "{html}");
        assert!(html.contains("aria-expanded=\"false\""), "{html}");
        // The theme is in the page.
        assert!(html.contains("--unit-accent"), "{html}");
    }

    #[test]
    fn every_control_says_what_it_is_and_its_state() {
        fn Page() -> Element {
            rsx! {
                UnitRoot {
                    Button { onpress: |_| {}, "Save" }
                    ToggleButton { pressed: true, onchange: |_| {}, "B" }
                    Checkbox { checked: true, onchange: |_| {}, "Spelling" }
                    Switch { on: false, onchange: |_| {}, "Wrap" }
                    RadioGroup { options: vec!["A".into(), "B".into()], selected: Some(1), onchange: |_| {} }
                    Segmented { options: vec!["Day".into(), "Week".into()], selected: Some(0), onchange: |_| {} }
                    Slider { value: 0.25, onchange: |_| {}, label: "Volume" }
                    Tabs { tabs: vec!["One".into(), "Two".into()], selected: 1, onchange: |_| {}, "two" }
                    ListBox { items: vec!["x".into(), "y".into()], selected: Some(0), onchange: |_| {} }
                    Progress { value: 0.5 }
                    TextField { value: "hi", oninput: |_| {}, label: "Name" }
                    CodeField { value: "12", oninput: |_| {}, invalid: true }
                }
            }
        }
        let html = render(Page);
        for needle in [
            "<button type=\"button\" class=\"unit-button ",
            "aria-pressed=\"true\"",
            "role=\"checkbox\"",
            "role=\"switch\"",
            "role=\"radiogroup\"",
            "role=\"radio\"",
            "role=\"slider\"",
            "aria-valuenow=\"0.25\"",
            "aria-valuemax=\"1\"",
            "role=\"tablist\"",
            "role=\"tab\"",
            "role=\"tabpanel\"",
            "role=\"listbox\"",
            "role=\"option\"",
            "aria-selected=\"true\"",
            "role=\"progressbar\"",
            "aria-valuenow=\"50\"",
            "aria-label=\"Name\"",
            "role=\"dialog\"",
            "aria-modal=\"true\"",
            // A one-time code: one field, offered the code by the system,
            // with a keyboard of digits on a phone.
            "autocomplete=\"one-time-code\"",
            "inputmode=\"numeric\"",
            "maxlength=\"6\"",
            "aria-label=\"Code\"",
            "aria-invalid=\"true\"",
            "class=\"unit-code-cells\" aria-hidden=\"true\"",
        ] {
            assert!(html.contains(needle), "{needle} missing in {html}");
        }
        assert_eq!(html.matches("aria-checked=\"true\"").count(), 3, "{html}");
    }

    #[test]
    fn a_field_carries_what_a_form_and_a_password_manager_read() {
        fn Page() -> Element {
            rsx! {
                UnitRoot {
                    TextField {
                        value: "",
                        oninput: |_| {},
                        kind: InputKind::Password,
                        name: "password",
                        autocomplete: "current-password",
                        required: true,
                        minlength: 8,
                        maxlength: 64,
                    }
                    TextField { value: "", oninput: |_| {}, label: "Note" }
                }
            }
        }
        let html = render(Page);
        for needle in [
            "name=\"password\"",
            "autocomplete=\"current-password\"",
            "aria-required=\"true\"",
            "minlength=\"8\"",
            "maxlength=\"64\"",
        ] {
            assert!(html.contains(needle), "{needle} missing in {html}");
        }
        // A field without them has none of them.
        assert_eq!(html.matches("autocomplete=").count(), 1, "{html}");
        assert_eq!(html.matches("aria-required").count(), 1, "{html}");
    }

    #[test]
    fn a_password_field_can_be_revealed_by_its_eye() {
        fn Page() -> Element {
            rsx! {
                UnitRoot {
                    TextField { value: "", oninput: |_| {}, label: "Password",
                                kind: InputKind::Password, revealable: true }
                    TextField { value: "", oninput: |_| {}, label: "Other", revealable: true }
                }
            }
        }
        let html = render(Page);
        assert!(html.contains("type=\"password\""), "{html}");
        assert_eq!(
            html.matches("aria-label=\"Show password\"").count(),
            1,
            "{html}"
        );
        assert!(html.contains("aria-pressed=\"false\""), "{html}");
    }

    #[test]
    fn a_file_button_is_a_file_input_over_a_buttons_face() {
        fn Page() -> Element {
            rsx! {
                UnitRoot {
                    FileButton { label: "Open Database…", accept: ".kdbx", onchoose: |_| {} }
                    FileButton { label: "Choose a Folder", directory: true, multiple: true,
                                 disabled: true, onchoose: |_| {} }
                }
            }
        }
        let html = render(Page);
        for needle in [
            "type=\"file\"",
            "accept=\".kdbx\"",
            "aria-label=\"Open Database…\"",
            "webkitdirectory=\"true\"",
            "class=\"unit-file-input\"",
        ] {
            assert!(html.contains(needle), "{needle} missing in {html}");
        }
        // Each face drawn as a button, not one: out of Tab's and assistive
        // tech's way.
        assert_eq!(
            html.matches("<span aria-hidden=\"true\" class=\"unit-button")
                .count(),
            2,
            "{html}"
        );
        assert!(html.contains("unit-face-disabled"), "{html}");
        assert_eq!(html.matches("webkitdirectory").count(), 1, "{html}");
    }

    #[test]
    fn a_page_can_leave_the_stylesheet_to_a_file_of_its_own() {
        fn Page() -> Element {
            rsx! { UnitRoot { stylesheet: false, "x" } }
        }
        let html = render(Page);
        assert!(!html.contains("<style"), "{html}");
        assert!(!html.contains("--unit-accent"), "{html}");
        assert!(Unit::stylesheet(&Theme::default()).contains("--unit-accent"));
    }

    #[test]
    fn a_forced_appearance_and_density_are_attributes_of_the_root() {
        fn Page() -> Element {
            rsx! { UnitRoot { appearance: Appearance::Dark, density: Density::Touch, "x" } }
        }
        let html = render(Page);
        assert!(html.contains("data-appearance=\"dark\""), "{html}");
        assert!(html.contains("data-density=\"touch\""), "{html}");
    }

    #[test]
    fn an_icon_is_stroked_in_the_text_colour_or_its_ink() {
        fn Page() -> Element {
            rsx! {
                UnitRoot { theme: Theme::default(), appearance: Appearance::Dark,
                    Icon { d: crate::icon::paths::PLUS }
                    Icon { d: crate::icon::paths::TRASH, ink: Ink::Danger }
                    Icon { d: crate::icon::paths::BOOKMARK, ink: Ink::Accent, filled: true }
                }
            }
        }
        let html = render(Page);
        assert_eq!(html.matches("stroke=\"currentColor\"").count(), 3, "{html}");
        // Only the filled one is filled.
        assert_eq!(html.matches("fill=\"currentColor\"").count(), 1, "{html}");
        assert!(
            html.contains("class=\"unit-svg unit-ink-danger\""),
            "{html}"
        );
        assert!(html.contains("aria-hidden=\"true\""), "{html}");
        // What a page draws in Rust has the appearance's colours.
        fn Probe() -> Element {
            rsx! { UnitRoot { theme: Theme::default(), appearance: Appearance::Dark, Read {} } }
        }
        #[component]
        fn Read() -> Element {
            let u = use_unit();
            rsx! { "{u.ink(Ink::Danger)}" }
        }
        let html = render(Probe);
        assert!(html.contains(crate::Palette::DARK.danger), "{html}");
    }

    /// The system's accent goes in the stylesheet and in what a page draws
    /// in Rust, where unit reads one; the theme's stays anywhere else.
    #[test]
    fn a_system_accent_is_the_system_s_where_there_is_one() {
        fn Page() -> Element {
            rsx! { UnitRoot { theme: Theme::default(), accent: Accent::System, appearance: Appearance::Light, Read {} } }
        }
        #[component]
        fn Read() -> Element {
            let u = use_unit();
            rsx! { "ink {u.ink(Ink::Accent)}" }
        }
        let html = render(Page);
        #[cfg(all(feature = "apple", target_os = "macos"))]
        let (accent, dark) = {
            let (light, dark) = crate::macos::read().unwrap();
            (light.accent, dark.accent)
        };
        #[cfg(not(all(feature = "apple", target_os = "macos")))]
        let (accent, dark) = (crate::Palette::LIGHT.accent, crate::Palette::DARK.accent);
        assert!(
            html.contains(&format!("--unit-accent: {accent};")),
            "{html}"
        );
        assert!(html.contains(&format!("--unit-accent: {dark};")), "{html}");
        assert!(html.contains(&format!("ink {accent}")), "{html}");
    }

    #[test]
    fn a_control_taken_out_of_the_page_gives_up_the_keys() {
        use std::cell::{Cell, RefCell};
        thread_local! {
            static UNIT: RefCell<Option<Unit>> = const { RefCell::new(None) };
            static SHOW: RefCell<Option<Signal<bool>>> = const { RefCell::new(None) };
            static PRESSED: Cell<u32> = const { Cell::new(0) };
        }
        fn Page() -> Element {
            let show = use_signal(|| true);
            rsx! {
                UnitRoot { keys: Keys::Host,
                    Grab { show }
                    if show() { Pressed {} }
                }
            }
        }
        #[component]
        fn Grab(show: Signal<bool>) -> Element {
            let u = use_unit();
            UNIT.with(|c| *c.borrow_mut() = Some(u));
            SHOW.with(|c| *c.borrow_mut() = Some(show));
            rsx! {}
        }
        #[component]
        fn Pressed() -> Element {
            let f = crate::use_focus(crate::Kind::Button, |_, _| {
                PRESSED.with(|p| p.set(p.get() + 1));
                true
            });
            use_hook(move || f.press());
            rsx! {}
        }
        let mut dom = VirtualDom::new(Page);
        dom.rebuild_in_place();
        let unit = UNIT.with(|c| c.borrow().unwrap());
        let enter = dioxus::html::Key::Named(dioxus::html::NamedKey::Enter);
        dom.in_runtime(|| {
            assert!(unit.focused().is_some(), "the control has the keys");
            assert!(unit.key(&enter, Default::default()));
        });
        assert_eq!(PRESSED.with(Cell::get), 1);
        let mut show = SHOW.with(|c| c.borrow().unwrap());
        dom.in_runtime(|| show.set(false));
        dom.render_immediate(&mut dioxus::dioxus_vdom::NoOpMutations);
        dom.in_runtime(|| {
            assert_eq!(unit.focused(), None, "gone, and the keys with it");
            assert!(!unit.key(&enter, Default::default()));
        });
        assert_eq!(PRESSED.with(Cell::get), 1);
    }

    /// A pressable of the page's own is a button Tab reaches, with the
    /// page's attributes on it, a role of the page's in place of its own,
    /// and the ring while it has the keys; Return presses it.
    #[test]
    fn a_pressable_is_a_button_tab_reaches() {
        use std::cell::{Cell, RefCell};
        thread_local! {
            static UNIT: RefCell<Option<Unit>> = const { RefCell::new(None) };
            static PRESSED: Cell<u32> = const { Cell::new(0) };
        }
        fn Page() -> Element {
            rsx! {
                UnitRoot { keys: Keys::Host,
                    Grab {}
                    Pressable { class: "row", "aria-label": "Shelf", style: "color: red",
                        onpress: |_| PRESSED.with(|p| p.set(p.get() + 1)), "Shelf" }
                    Pressable { inline: true, role: "tab", class: "chip", onpress: |_| {}, "Tab" }
                    Pressable { disabled: true, class: "off", onpress: |_| {}, "Off" }
                }
            }
        }
        #[component]
        fn Grab() -> Element {
            let u = use_unit();
            UNIT.with(|c| *c.borrow_mut() = Some(u));
            rsx! {}
        }
        let mut dom = VirtualDom::new(Page);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let el = |class: &str| {
            let at = html.find(&format!("class=\"{class}\"")).expect(class);
            let start = html[..at].rfind('<').unwrap();
            html[start..start + html[start..].find('>').unwrap()].to_string()
        };
        let row = el("row");
        assert!(row.starts_with("<div"), "{row}");
        for a in [
            "role=\"button\"",
            "tabindex=\"0\"",
            "aria-label=\"Shelf\"",
            "color: red",
        ] {
            assert!(row.contains(a), "{a}: {row}");
        }
        let tab = el("chip");
        assert!(tab.starts_with("<span"), "{tab}");
        assert!(
            tab.contains("role=\"tab\"") && !tab.contains("role=\"button\""),
            "{tab}"
        );
        let off = el("off");
        assert!(
            off.contains("tabindex=\"-1\"") && off.contains("aria-disabled=\"true\""),
            "{off}"
        );
        assert!(
            !row.contains("data-unit-focused"),
            "no ring without the keys: {row}"
        );
    }
}

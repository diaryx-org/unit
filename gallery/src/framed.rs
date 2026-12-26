//! An app in unit's [`Frame`], as one is written: a sidebar where there is
//! room and a dock where there is not, a bar along the top, a list under
//! them, and in the platform's look, since it asks for none.
//!
//! `cargo run -p unit-gallery --example framed` shows it in a window, and
//! `UNIT_PLATFORM=ios UNIT_DENSITY=touch UNIT_SAFE=59,0,34,0` as a phone does.

use dioxus::prelude::*;
use unit::icon::paths;
use unit::prelude::*;

#[component]
pub fn Framed(
    /// The window as a test tells it: its size, safe area and keyboard. With
    /// none it is the window's own.
    told: Option<unit::Window>,
    #[props(default = Density::detected())] density: Density,
    theme: Option<Theme>,
    /// The app draws its own page, and has a short toolbar at its foot.
    #[props(default)]
    editor: bool,
) -> Element {
    // Named or not as the test asks; an app that asks for nothing has the
    // platform's.
    let theme = theme.unwrap_or_else(|| Look::platform().theme);
    rsx! {
        UnitRoot { theme, density,
            Tell { told }
            App { editor }
        }
    }
}

#[component]
fn Tell(told: Option<unit::Window>) -> Element {
    let unit = use_unit();
    if let Some(w) = told {
        unit.set_viewport(w.width, w.height);
        unit.set_insets(w.safe);
        unit.set_keyboard(w.keyboard);
        return rsx! {};
    }
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    return rsx! { unit_native::Host {} };
    #[cfg(not(all(feature = "native", not(target_arch = "wasm32"))))]
    rsx! {}
}

const PLACES: [(&str, &str); 3] = [
    ("Shelf", paths::LIBRARY),
    ("Bookmarks", paths::BOOKMARK),
    ("Search", paths::SEARCH),
];

#[component]
fn App(editor: bool) -> Element {
    let mut at = use_signal(|| 0usize);
    let mut folded = use_signal(|| false);
    let mut bold = use_signal(|| false);
    let title = PLACES[at()].0;
    rsx! {
        Frame {
            folded: folded(),
            scrolls: !editor,
            sidebar: rsx! {
                Sidebar { label: "Library",
                    header: rsx! { SidebarButton { folded: false, onfold: move |f| folded.set(f) } },
                    footer: rsx! { Text { dim: true, "3 places" } },
                    for (i, (name, icon)) in PLACES.into_iter().enumerate() {
                        Row { key: "{i}", title: name, icon, "aria-current": (at() == i).then_some("page"),
                              onpress: move |_| at.set(i) }
                    }
                }
            },
            dock: rsx! {
                Dock { label: "Places",
                    trailing: rsx! { DockButton { label: "Add", icon: paths::PLUS, onpress: |_| {} } },
                    for (i, (name, icon)) in PLACES.into_iter().enumerate() {
                        DockItem { key: "{i}", label: name, icon, on: at() == i, onpress: move |_| at.set(i) }
                    }
                }
            },
            top: rsx! {
                NavBar { title,
                    leading: folded().then(|| rsx! { SidebarButton { folded: true, onfold: move |f| folded.set(f) } }) }
            },
            foot: editor.then(|| rsx! {
                Toolbar { label: "Formatting",
                    end: rsx! { Button { icon: paths::MORE, class: "unit-icon", label: "More", onpress: |_| {} } },
                    ToggleButton { label: "Bold", refuses_keys: true, pressed: bold(), onchange: move |b| bold.set(b), "B" }
                    ToolGap {}
                    for name in ["Style", "Format", "Lists", "Insert", "Table", "Link", "Image"] {
                        Button { key: "{name}", refuses_keys: true, onpress: |_| {}, "{name}" }
                    }
                }
            }),
            if editor {
                Own {}
            } else {
                Section {
                    for i in 0..30 {
                        Row { key: "{i}", title: "Entry {i}", subtitle: "In {title}", onpress: |_| {} }
                    }
                }
            }
        }
    }
}

/// A page that draws itself, clear of the bars by the room it reads.
#[component]
fn Own() -> Element {
    let r = use_room();
    rsx! {
        div { class: "framed-own",
            style: "position: absolute; left: {r.left}px; top: {r.top}px; right: {r.right}px; bottom: {r.bottom}px",
            "The page"
        }
    }
}

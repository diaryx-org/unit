//! The kit: a list of components and a page for each, drawn as an iPhone
//! draws them, after the gallery of [UiUi](https://github.com/ktiays/UiUi)
//! (uikit.even.how), whose glass unit's is modelled on. A tab bar over a
//! picture that changes with its tab, alerts of every shape, menus, the
//! controls whose knobs lift into lenses, and panes of glass to move about.
//!
//! In a window narrower than [`WIDE`] a page is pushed over the list, in a
//! [`NavStack`], and has a round button of glass to go back, as a finger
//! from the left edge does; in a wider one it is beside it.
//!
//! `UNIT_PAGE=kit` (or `kit/alert`, one of [`Demo`]'s slugs) starts the
//! gallery here, and so does `?page=kit` in a browser.

use dioxus::prelude::*;
use unit::icon::paths;
use unit::prelude::*;

/// The least width with room for the list beside a page.
const WIDE: f64 = 760.0;

/// A page of the kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demo {
    TabBar,
    Alert,
    Menu,
    Switch,
    Slider,
    Segmented,
    Button,
    Glass,
}

/// The list's groups, in order.
const GROUPS: [(&str, &[Demo]); 3] = [
    (
        "Navigation and Presentation",
        &[Demo::TabBar, Demo::Alert, Demo::Menu],
    ),
    (
        "Controls",
        &[Demo::Button, Demo::Switch, Demo::Slider, Demo::Segmented],
    ),
    ("Materials", &[Demo::Glass]),
];

impl Demo {
    fn title(self) -> &'static str {
        match self {
            Demo::TabBar => "Tab Bar",
            Demo::Alert => "Alert",
            Demo::Menu => "Menu",
            Demo::Switch => "Switch",
            Demo::Slider => "Slider",
            Demo::Segmented => "Segmented Control",
            Demo::Button => "Button",
            Demo::Glass => "Glass",
        }
    }

    /// Its name in an address: `kit/tab-bar`.
    pub fn slug(self) -> String {
        self.title().to_lowercase().replace(' ', "-")
    }

    /// The page an address names: `kit` alone is the list.
    pub fn named(page: &str) -> Option<Demo> {
        let slug = page.strip_prefix("kit/")?;
        GROUPS
            .iter()
            .flat_map(|(_, demos)| demos.iter().copied())
            .find(|d| d.slug() == slug)
    }

    /// Whether its page is a picture to the window's edges.
    fn pictured(self) -> bool {
        matches!(self, Demo::TabBar | Demo::Menu | Demo::Glass)
    }
}

/// The kit's page, under a [`UnitRoot`].
#[component]
pub fn Kit(
    /// The page shown first.
    first: Option<Demo>,
    dark: bool,
    ondark: EventHandler<bool>,
    /// Back to the gallery it was opened from.
    onleave: Option<EventHandler<()>>,
) -> Element {
    let unit = use_unit();
    // For a long press while the finger is still down.
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    use_hook(move || {
        if std::env::var_os("UNIT_NO_TIMER").is_none() {
            unit.set_timer(unit_native::sleep);
        }
    });
    let window = unit.window();
    let wide = window.inner_width() >= WIDE;
    let mut open = use_signal(|| first);
    // The page last shown stays drawn while it slides away.
    let mut last = use_signal(|| first.unwrap_or(Demo::TabBar));
    let mut show = move |demo: Demo| {
        last.set(demo);
        open.set(Some(demo));
    };
    let demo = last();
    let place = if wide { "kit-wide" } else { "" };
    let safe = window.safe;
    let list = rsx! {
            div { class: "kit-list", role: "navigation", "aria-label": "Components",
                div { class: "kit-list-scroll",
                    div { class: "kit-large-title", role: "heading", "aria-level": "1", "unit" }
                    div { class: "kit-lead", "Components in Liquid Glass, as iOS 26 draws them." }
                    for (title, demos) in GROUPS {
                        Section { key: "{title}", title,
                            for d in demos.iter().copied() {
                                Row { key: "{d.slug()}", title: d.title(), accessory: Accessory::Chevron,
                                      class: if wide && d == demo { "kit-current" } else { "" },
                                      onpress: move |_| show(d) }
                            }
                        }
                    }
                    if let Some(leave) = onleave {
                        Section {
                            Row { title: "Every component", accessory: Accessory::Chevron, onpress: move |_| leave.call(()) }
                        }
                    }
                }
                div { class: "kit-corner",
                    Glass { pill: true, lights: true, class: "kit-round",
                        Button { variant: Variant::Ghost, class: "unit-icon", icon: if dark { SUN } else { MOON },
                                 label: if dark { "Light" } else { "Dark" },
                                 onpress: move |_| ondark.call(!dark) }
                    }
                }
            }
    };
    let page = rsx! {
            div { class: "kit-page",
                match demo {
                    Demo::TabBar => rsx! { TabBarDemo {} },
                    Demo::Alert => rsx! { AlertDemo {} },
                    Demo::Menu => rsx! { MenuDemo {} },
                    Demo::Switch => rsx! { SwitchDemo {} },
                    Demo::Slider => rsx! { SliderDemo {} },
                    Demo::Segmented => rsx! { SegmentedDemo {} },
                    Demo::Button => rsx! { ButtonDemo {} },
                    Demo::Glass => rsx! { GlassDemo {} },
                }
                div { class: if demo.pictured() { "kit-bar kit-on-picture" } else { "kit-bar" },
                    div { class: "kit-bar-title", role: "heading", "aria-level": "1", "{demo.title()}" }
                    if !wide {
                        Glass { pill: true, lights: true, class: "kit-round",
                            Button { variant: Variant::Ghost, class: "unit-icon", icon: paths::CHEVRON_LEFT, label: "Back",
                                     onpress: move |_| open.set(None) }
                        }
                    }
                }
            }
    };
    rsx! {
        style { {CSS} }
        div { class: "kit {place}",
            style: "--kit-top: {safe.top}px; --kit-bottom: {safe.bottom}px; --kit-left: {safe.left}px; --kit-right: {safe.right}px",
            if wide {
                {list}
                {page}
            } else {
                NavStack {
                    places: [
                        Some(Place::new("list", list)),
                        open().map(|demo| Place::new(demo.slug(), page)),
                    ]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>(),
                    onback: move |_| open.set(None),
                }
            }
        }
    }
}

const TABS: [(&str, &str); 3] = [
    ("Home", HOME),
    ("Search", paths::SEARCH),
    ("Profile", PROFILE),
];

#[component]
fn TabBarDemo() -> Element {
    let mut tab = use_signal(|| 0usize);
    rsx! {
        Wallpaper { which: tab() }
        div { class: "kit-middle",
            div { class: "kit-caption",
                div { class: "kit-caption-title", "Tab Bar" }
                div { class: "kit-caption-state", role: "status", "Selected: {TABS[tab()].0}" }
                div { class: "kit-caption-body",
                    "Tap a tab, or hold the bar and drag. The picture changes with the tab, to look through the glass at." }
            }
        }
        div { class: "kit-foot",
            TabBar {
                label: "Tabs",
                items: TABS.map(|(name, icon)| BarItem::new(name, icon)).to_vec(),
                selected: tab(),
                onchange: move |i| tab.set(i),
            }
        }
    }
}

/// One of the alerts the page shows: its group, its name, its words and its
/// buttons.
struct Sample {
    group: &'static str,
    name: &'static str,
    title: &'static str,
    message: &'static str,
    actions: Vec<AlertAction>,
}

/// UiUi's samples: the first four are the layouts there are for the buttons.
fn samples() -> Vec<Sample> {
    let sample = |group, name, title, message, actions| Sample {
        group,
        name,
        title,
        message,
        actions,
    };
    let ok = || AlertAction::new("OK");
    let cancel = || AlertAction::cancel("Cancel");
    vec![
        sample(
            "Actions",
            "One Action",
            "Saved",
            "Your changes have been saved.",
            vec![ok()],
        ),
        sample(
            "Actions",
            "Two Actions",
            "Title",
            "A message that explains what happens.",
            vec![cancel(), ok()],
        ),
        sample(
            "Actions",
            "Three Actions",
            "Title",
            "A message that explains what happens.",
            vec![AlertAction::destructive("Delete"), cancel(), ok()],
        ),
        sample(
            "Actions",
            "Long Action Titles",
            "Choose a Format",
            "Actions whose titles do not fit side by side are stacked.",
            vec![
                AlertAction::new("Keep Original Format"),
                AlertAction::new("Convert to Most Compatible"),
            ],
        ),
        sample(
            "Action Styles",
            "Preferred Action",
            "Save Changes?",
            "Your edits will be lost if you don’t save them.",
            vec![cancel(), AlertAction::new("Save").preferred()],
        ),
        sample(
            "Action Styles",
            "Destructive Action",
            "Delete Photo?",
            "This photo will be deleted from all your devices.",
            vec![cancel(), AlertAction::destructive("Delete")],
        ),
        sample(
            "Action Styles",
            "Disabled Action",
            "Sign In Required",
            "Continue is unavailable until you sign in.",
            vec![cancel(), AlertAction::new("Continue").enabled(false)],
        ),
        sample(
            "Text",
            "Title Only",
            "Turn Off Notifications?",
            "",
            vec![cancel(), AlertAction::new("Turn Off")],
        ),
        sample(
            "Text",
            "Message Only",
            "",
            "A message without a title is set in the body style.",
            vec![ok()],
        ),
    ]
}

#[component]
fn AlertDemo() -> Element {
    let samples = use_hook(|| std::rc::Rc::new(samples()));
    let mut asked = use_signal(|| 0usize);
    let mut open = use_signal(|| false);
    let mut chose = use_signal(|| String::from("No action chosen yet."));
    let groups = ["Actions", "Action Styles", "Text"];
    let now = &samples[asked()];
    let words = |s: &str| (!s.is_empty()).then(|| s.to_string());
    let labels: Vec<String> = now.actions.iter().map(|a| a.label.clone()).collect();
    rsx! {
        div { class: "kit-scroll",
            for (g, group) in groups.into_iter().enumerate() {
                Section { key: "{group}", title: group,
                    footer: (g + 1 == groups.len()).then(&*chose),
                    for (i, s) in samples.iter().enumerate().filter(|(_, s)| s.group == group) {
                        Row { key: "{i}", title: s.name, class: "kit-link",
                              onpress: move |_| { asked.set(i); open.set(true); } }
                    }
                }
            }
        }
        Alert {
            open: open(),
            title: words(now.title),
            message: words(now.message),
            actions: now.actions.clone(),
            onaction: move |i: usize| {
                open.set(false);
                chose.set(format!("Chose “{}”.", labels[i]));
            },
        }
    }
}

#[component]
fn MenuDemo() -> Element {
    let said = use_signal(|| String::from("Nothing chosen yet."));
    const NAMES: [&str; 6] = ["Share", "Favourite", "Copy", "Duplicate", "Hide", "Delete"];
    let entries = |from: usize| -> Vec<Entry> {
        vec![
            Item::new(from, "Share").icon(paths::SHARE).into(),
            Item::new(from + 1, "Favourite")
                .icon(paths::BOOKMARK)
                .into(),
            Entry::Separator,
            Item::new(from + 2, "Copy").icon(paths::COPY).into(),
            Item::new(from + 3, "Duplicate").icon(paths::PLUS).into(),
            Item::new(from + 4, "Hide").icon(paths::EYE_OFF).into(),
            Entry::Separator,
            Item::new(from + 5, "Delete")
                .icon(paths::TRASH)
                .destructive()
                .into(),
        ]
    };
    let pick = move |i: usize| said.clone().set(format!("Chose “{}”.", NAMES[i]));
    rsx! {
        Wallpaper { which: 0 }
        ContextMenu { entries: entries(0), onpick: pick, class: "kit-middle",
            div { class: "kit-caption",
                div { class: "kit-caption-title", "Menu" }
                div { class: "kit-caption-state", role: "status", "{said}" }
                div { class: "kit-caption-body",
                    "Each button pours into its menu and takes it back. Hold the picture, or press it with the other button, for one where you press." }
            }
        }
        for (i, (at, icon)) in [("top: 0; right: 0", paths::MORE), ("bottom: 0; left: 0", paths::PLUS), ("bottom: 0; right: 0", paths::SHARE)].into_iter().enumerate() {
            div { key: "{i}", class: "kit-menu-corner", style: "{at}",
                GlassGroup {
                    Glass { pill: true, lights: true, class: "kit-round",
                        MenuButton { entries: entries(0), onpick: pick, variant: Variant::Ghost,
                                     class: "unit-icon", icon, label: "Menu {i + 1}", height: 44.0 }
                    }
                }
            }
        }
    }
}

#[component]
fn SwitchDemo() -> Element {
    let mut on = use_signal(|| [true, false, true]);
    rsx! {
        div { class: "kit-scroll",
            Section { title: "Switches", footer: "Press and hold one, and drag its knob: it lifts into a lens.",
                for (i, name) in ["Wi-Fi", "Bluetooth", "Airplane Mode"].into_iter().enumerate() {
                    Switch { key: "{i}", on: on()[i], onchange: move |v| on.write()[i] = v, "{name}" }
                }
            }
            Section { title: "Disabled",
                Switch { on: true, disabled: true, onchange: |_| {}, "On" }
                Switch { on: false, disabled: true, onchange: |_| {}, "Off" }
            }
        }
    }
}

#[component]
fn SliderDemo() -> Element {
    let mut volume = use_signal(|| 0.6f64);
    let mut stepped = use_signal(|| 4.0f64);
    rsx! {
        div { class: "kit-scroll",
            Section { title: "Volume", footer: "{(volume() * 100.0).round()}%",
                div { Slider { value: volume(), label: "Volume", onchange: move |v| volume.set(v) } }
            }
            Section { title: "In steps", footer: "{stepped()} of 10",
                div { Slider { value: stepped(), min: 0.0, max: 10.0, step: 1.0, label: "Steps", onchange: move |v| stepped.set(v) } }
            }
        }
    }
}

#[component]
fn SegmentedDemo() -> Element {
    let mut span = use_signal(|| 1usize);
    let mut map = use_signal(|| 0usize);
    let options = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    rsx! {
        div { class: "kit-scroll kit-segments",
            Segmented { label: "Span", options: options(&["Day", "Week", "Month", "Year"]), selected: Some(span()), onchange: move |i| span.set(i) }
            Segmented { label: "Map", options: options(&["Explore", "Driving", "Satellite"]), selected: Some(map()), onchange: move |i| map.set(i) }
            Segmented { label: "Disabled", options: options(&["One", "Two"]), selected: Some(0), disabled: true, onchange: |_| {} }
            Text { dim: true, "Hold the chosen segment and drag it along." }
        }
    }
}

#[component]
fn ButtonDemo() -> Element {
    let mut said = use_signal(|| String::from("Nothing pressed yet."));
    rsx! {
        div { class: "kit-scroll",
            Section { title: "Buttons", footer: "{said}",
                div { div { class: "kit-buttons",
                    Button { variant: Variant::Primary, onpress: move |_| said.set("Filled.".into()), "Filled" }
                    Button { onpress: move |_| said.set("Grey.".into()), "Grey" }
                    Button { variant: Variant::Link, onpress: move |_| said.set("Plain.".into()), "Plain" }
                    Button { variant: Variant::Danger, onpress: move |_| said.set("Destructive.".into()), "Destructive" }
                    Button { disabled: true, onpress: |_| {}, "Disabled" }
                } }
            }
            div { class: "kit-swatch",
                Wallpaper { which: 2 }
                div { class: "kit-swatch-glass",
                    Glass { pill: true, lights: true, class: "kit-capsule",
                        Button { variant: Variant::Ghost, onpress: move |_| said.set("Glass.".into()), "Glass" } }
                    Glass { pill: true, lights: true, clear: true, class: "kit-capsule",
                        Button { variant: Variant::Ghost, onpress: move |_| said.set("Clear glass.".into()), "Clear Glass" } }
                }
            }
        }
    }
}

#[component]
fn GlassDemo() -> Element {
    let mut picture = use_signal(|| 2usize);
    let mut clear = use_signal(|| false);
    let mut apart = use_signal(|| true);
    // Where the large pane has been dragged, and the press that is dragging
    // it: where the pointer went down, and where the pane was.
    let mut at = use_signal(|| (0.0f64, 0.0f64));
    let mut from = use_signal(|| None::<(f64, f64, f64, f64)>);
    let (x, y) = at();
    rsx! {
        Wallpaper { which: picture() }
        div { class: "kit-glass-field",
            onpointermove: move |e: PointerEvent| {
                let Some((px, py, x, y)) = *from.peek() else { return };
                if e.held_buttons().is_empty() {
                    from.set(None);
                    return;
                }
                let p = e.client_coordinates();
                at.set((x + p.x - px, y + p.y - py));
            },
            onpointerup: move |_| from.set(None),
            onpointercancel: move |_| from.set(None),
            div { class: "kit-glass-drag", style: "transform: translate({x}px, {y}px)",
                onpointerdown: move |e: PointerEvent| {
                    let p = e.client_coordinates();
                    let (x, y) = *at.peek();
                    from.set(Some((p.x, p.y, x, y)));
                },
                Glass { clear: clear(), class: "kit-glass-pane",
                    div { class: "kit-caption-state", if clear() { "Clear" } else { "Regular" } }
                    div { "Drag me about." }
                }
            }
        }
        div { class: "kit-foot kit-glass-foot",
            GlassGroup { class: "kit-pair",
                Glass { pill: true, clear: clear(), lights: true, class: "kit-capsule",
                    Button { variant: Variant::Ghost, onpress: move |_| clear.toggle(), if clear() { "Regular" } else { "Clear" } } }
                Glass { pill: true, clear: clear(), lights: true, class: if apart() { "kit-round kit-droplet" } else { "kit-round kit-droplet kit-joined" },
                    Button { variant: Variant::Ghost, class: "unit-icon", icon: if apart() { paths::MINUS } else { paths::PLUS },
                             label: if apart() { "Join" } else { "Part" }, onpress: move |_| apart.toggle() } }
                Glass { pill: true, clear: clear(), lights: true, class: "kit-round",
                    Button { variant: Variant::Ghost, class: "unit-icon", icon: paths::PHOTO, label: "Next picture",
                             onpress: move |_| picture.set((picture() + 1) % PICTURES) } }
            }
        }
    }
}

/// How many pictures [`Wallpaper`] has.
const PICTURES: usize = 3;

/// The outline of hills across a picture 400 by 900, down to its foot:
/// `base` is how far down they are and `rise` how far they go up and down.
fn hills(base: f64, rise: f64, seed: f64) -> String {
    let mut d = format!("M-10 910 L-10 {base:.1}");
    for i in 0..=60 {
        let x = f64::from(i) * 7.0 - 10.0;
        let y = base
            - rise * (0.6 * (x / 71.0 + seed).sin() + 0.4 * (x / 29.0 + seed * 2.3).sin())
            - rise * 0.12 * (x / 9.0 + seed * 5.1).sin();
        d.push_str(&format!(" L{x:.1} {y:.1}"));
    }
    d.push_str(" L410 910 Z");
    d
}

/// One strand of a sheet of them that ripples down a picture.
fn strand(i: usize) -> String {
    let x0 = i as f64 * 9.0 - 60.0;
    let mut d = String::new();
    for step in 0..=45 {
        let y = f64::from(step) * 21.0 - 20.0;
        let sway = 26.0 * (y / 130.0 + x0 / 90.0).sin() + 11.0 * (y / 47.0 - x0 / 60.0).sin();
        d.push_str(&format!(
            "{}{:.1} {y:.1}",
            if step == 0 { "M" } else { " L" },
            x0 + sway + y * 0.08
        ));
    }
    d
}

/// A picture behind the glass, filling what it is in: hills at dusk, a dark
/// sheet that ripples, or fruit. Drawn here, so there is nothing to fetch.
#[component]
fn Wallpaper(which: usize) -> Element {
    rsx! {
        div { class: "kit-picture", "aria-hidden": "true",
            match which % PICTURES {
                0 => rsx! {
                    svg { view_box: "0 0 400 900", preserve_aspect_ratio: "xMidYMid slice",
                        defs {
                            linearGradient { id: "kit-sky", x1: "0", y1: "0", x2: "0", y2: "1",
                                stop { offset: "0", stop_color: "#1b2a5c" }
                                stop { offset: "0.35", stop_color: "#7a4a8f" }
                                stop { offset: "0.6", stop_color: "#f0846b" }
                                stop { offset: "0.8", stop_color: "#ffd08a" }
                            }
                        }
                        rect { width: "400", height: "900", fill: "url(#kit-sky)" }
                        circle { cx: "280", cy: "430", r: "46", fill: "#fff3cf" }
                        for (i, (base, rise, color)) in [(560.0, 50.0, "#b8627f"), (640.0, 42.0, "#8a4a78"), (715.0, 36.0, "#5a3a6b"),
                                                         (790.0, 28.0, "#33305a"), (850.0, 20.0, "#1a2244")].into_iter().enumerate() {
                            path { key: "{i}", d: hills(base, rise, i as f64 * 1.7 + 0.6), fill: color }
                        }
                    }
                },
                1 => rsx! {
                    svg { view_box: "0 0 400 900", preserve_aspect_ratio: "xMidYMid slice",
                        rect { width: "400", height: "900", fill: "#08090b" }
                        for i in 0..52usize {
                            path { key: "{i}", d: strand(i), fill: "none",
                                   stroke: if i % 7 == 3 { "#dfe6ee" } else if i % 3 == 0 { "#6f7a88" } else { "#2c323b" },
                                   stroke_width: if i % 7 == 3 { "2.4" } else { "4.5" } }
                        }
                    }
                },
                _ => rsx! {
                    svg { view_box: "0 0 400 900", preserve_aspect_ratio: "xMidYMid slice",
                        rect { width: "400", height: "900", fill: "#0d8f8a" }
                        for (i, (x, y, r, rind, flesh)) in [
                            (70.0, 120.0, 105.0, "#ff8a1f", "#ffd7a1"), (330.0, 215.0, 120.0, "#f5344c", "#ffb3b0"),
                            (120.0, 390.0, 125.0, "#f7c514", "#fff3b8"), (345.0, 500.0, 90.0, "#5bb531", "#d9f2a6"),
                            (75.0, 670.0, 110.0, "#f5344c", "#ffb3b0"), (300.0, 760.0, 130.0, "#ff8a1f", "#ffd7a1"),
                        ].into_iter().enumerate() {
                            g { key: "{i}",
                                circle { cx: "{x}", cy: "{y}", r: "{r}", fill: rind }
                                circle { cx: "{x}", cy: "{y}", r: "{r * 0.88}", fill: "#fffdf5" }
                                for k in 0..10 {
                                    path { key: "{k}", d: slice(x, y, r * 0.82, k), fill: flesh }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}

/// The `k`th of ten slices of a fruit about `x`, `y`.
fn slice(x: f64, y: f64, r: f64, k: i32) -> String {
    let turn = std::f64::consts::TAU / 10.0;
    let mid = f64::from(k) * turn + 0.2;
    let point = |a: f64, r: f64| (x + r * a.cos(), y + r * a.sin());
    let (ax, ay) = point(mid, r * 0.1);
    let (bx, by) = point(mid - turn * 0.43, r * 0.96);
    let (cx, cy) = point(mid + turn * 0.43, r * 0.96);
    format!(
        "M{ax:.1} {ay:.1} L{bx:.1} {by:.1} A{0:.1} {0:.1} 0 0 1 {cx:.1} {cy:.1} Z",
        r * 0.96
    )
}

const HOME: &str = "M3 10.5 12 3l9 7.5M5 9v11a1 1 0 0 0 1 1h4v-6h4v6h4a1 1 0 0 0 1-1V9";
const PROFILE: &str = "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 7a3 3 0 1 0 0 6a3 3 0 1 0 0-6M6.2 18.8a7 7 0 0 1 11.6 0";
const MOON: &str = "M20.5 14.5A8.5 8.5 0 1 1 9.5 3.5a7 7 0 0 0 11 11z";
const SUN: &str = "M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4";

const CSS: &str = r#"
html, body { margin: 0; }
.kit { position: fixed; left: 0; top: 0; right: 0; bottom: 0; overflow: hidden; background: var(--unit-bg); font-size: 17px;
       -webkit-user-select: none; user-select: none; -webkit-touch-callout: none; }
.kit-list, .kit-page { position: absolute; left: 0; top: 0; right: 0; bottom: 0; overflow: hidden; background: var(--unit-bg); }
.kit-wide .kit-list { right: auto; width: 320px; border-right: 1px solid var(--unit-separator); }
.kit-wide .kit-page { left: 321px; }
.kit-list-scroll, .kit-scroll { position: absolute; left: 0; top: 0; right: 0; bottom: 0; overflow-y: auto; box-sizing: border-box;
    display: flex; flex-direction: column; gap: 22px; }
.kit-list-scroll { padding: calc(var(--kit-top) + 66px) 16px calc(var(--kit-bottom) + 32px) calc(var(--kit-left) + 16px); }
.kit-scroll { padding: calc(var(--kit-top) + 76px) calc(var(--kit-right) + 16px) calc(var(--kit-bottom) + 32px) 16px; }
/* A page in a wide window is a column down its middle. */
.kit-wide .kit-scroll > * { width: 100%; max-width: 560px; align-self: center; box-sizing: border-box; }
.kit-list-scroll > *, .kit-scroll > * { flex: none; }
.kit-large-title { font-size: 34px; line-height: 41px; font-weight: 700; }
.kit-lead { margin-top: -18px; color: var(--unit-dim); font-size: 15px; }
.kit .unit-section-title { font-size: 15px; font-weight: 600; }
.kit-current { background: var(--unit-control); }
.kit-link { color: var(--unit-accent); }
.kit-corner { position: absolute; right: 16px; top: calc(var(--kit-top) + 10px); }
.kit-round.unit-glass { box-sizing: border-box; width: 44px; height: 44px; display: flex; align-items: center; justify-content: center; }
.kit-round .unit-button { width: 44px; height: 44px; border-radius: 22px; }
.kit-round .unit-button:hover:where(:not([disabled])), .kit-capsule .unit-button:hover:where(:not([disabled])) { background: transparent; }
.kit-capsule.unit-glass { box-sizing: border-box; height: 44px; display: flex; align-items: center; }
.kit-capsule .unit-button { height: 44px; padding: 0 20px; font-weight: 500; }
.kit-bar { position: absolute; left: 0; top: 0; right: 0; height: calc(var(--kit-top) + 64px); pointer-events: none; }
.kit-bar > .unit-glass { position: absolute; left: calc(var(--kit-left) + 16px); top: calc(var(--kit-top) + 10px); pointer-events: auto; }
.kit-bar-title { position: absolute; left: 70px; right: 70px; top: calc(var(--kit-top) + 10px); line-height: 44px; text-align: center;
                 font-weight: 600; }
.kit-on-picture .kit-bar-title { color: #ffffff; text-shadow: 0 1px 4px rgba(0, 0, 0, 0.6); }
.kit-picture, .kit-picture svg { position: absolute; left: 0; top: 0; width: 100%; height: 100%; display: block; }
.kit-middle { position: absolute; left: 0; top: 0; right: 0; bottom: 0; box-sizing: border-box; padding: 24px;
              display: flex; align-items: center; justify-content: center; }
.kit-caption { box-sizing: border-box; width: 100%; max-width: 520px; min-height: 158px; padding: 20px; border-radius: 20px;
               display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; text-align: center;
               color: var(--unit-text); background: rgba(242, 242, 247, 0.82); }
.unit-root[data-appearance="dark"] .kit-caption { background: rgba(28, 28, 30, 0.82); }
.kit-caption-title { font-size: 28px; line-height: 34px; font-weight: 700; }
.kit-caption-state { font-size: 15px; line-height: 20px; font-weight: 600; }
.kit-caption-body { font-size: 13px; line-height: 18px; }
.kit-foot { position: absolute; left: 0; right: 0; bottom: 0; }
.kit-foot .unit-tabbar { margin-bottom: calc(var(--kit-bottom) * 0.6 + 21px); }
.kit-menu-corner { position: absolute; margin: calc(var(--kit-top) + 10px) 16px calc(var(--kit-bottom) + 21px); z-index: 2; }
.kit-segments > .unit-segmented { align-self: stretch; }
.kit-segments > .unit-segmented > .unit-segment { flex: 1 1 0; justify-content: center; }
.kit-buttons { display: flex; flex-wrap: wrap; gap: 10px; margin: 8px 0; }
.kit-swatch { position: relative; height: 240px; border-radius: 26px; overflow: hidden; }
.kit-swatch-glass { position: absolute; left: 0; top: 0; right: 0; bottom: 0; display: flex; gap: 16px; align-items: center; justify-content: center; }
.kit-glass-field { position: absolute; left: 0; top: 0; right: 0; bottom: 0; display: flex; align-items: center; justify-content: center;
                   touch-action: none; }
.kit-glass-drag { cursor: grab; }
.kit-glass-pane.unit-glass { box-sizing: border-box; width: 260px; height: 180px; padding: 20px; border-radius: 34px;
                             display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; }
.kit-glass-foot { display: flex; justify-content: center; padding-bottom: calc(var(--kit-bottom) + 21px); pointer-events: none; }
.kit-pair { display: flex; gap: 14px; pointer-events: auto; }
.kit-droplet { transition: transform var(--unit-motion-enter) var(--unit-ease); }
.kit-droplet.kit-joined { transform: translateX(-30px); }
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_named_by_its_address() {
        assert_eq!(Demo::named("kit/tab-bar"), Some(Demo::TabBar));
        assert_eq!(Demo::named("kit"), None);
        assert_eq!(Demo::named("kit/nowhere"), None);
        for (_, demos) in GROUPS {
            for d in demos {
                assert_eq!(Demo::named(&format!("kit/{}", d.slug())), Some(*d));
            }
        }
    }
}

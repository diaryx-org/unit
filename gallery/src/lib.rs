//! The gallery's page: every unit component, working, on one page. The
//! binary shows it in a window or a browser; the tests lay it out headless.

use dioxus::prelude::*;
use unit::Insets;
use unit::icon::paths;
use unit::prelude::*;

pub mod framed;
pub mod kit;

/// Ids of the menus' items.
const CUT: usize = 1;
const COPY: usize = 2;
const PASTE: usize = 3;
const WRAP: usize = 4;
const H1: usize = 10;
const H2: usize = 11;
const DELETE: usize = 12;
const OPEN: usize = 20;
const RENAME: usize = 21;
const TRASH: usize = 22;
const COPY_FILE: usize = 23;
const SHARE_FILE: usize = 24;

/// Which page the gallery starts on: the environment's UNIT_PAGE (`kit`,
/// `kit/alert`: see [`kit`]), or a web page's `?page=kit`; every component
/// otherwise.
fn chosen_page() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    return std::env::var("UNIT_PAGE").unwrap_or_default();
    #[cfg(target_arch = "wasm32")]
    return web_query("page");
}

/// Whether the kit is shown in place of every component, for a button on
/// either page to go to the other.
#[derive(Clone, Copy)]
struct InKit(Signal<bool>);

/// The page, at the appearance and density the page itself chooses.
#[allow(non_snake_case)]
pub fn Gallery() -> Element {
    let page = use_hook(chosen_page);
    let mut kit = use_context_provider(|| InKit(Signal::new(page.starts_with("kit")))).0;
    if kit() {
        return rsx! {
            KitShown { page, accent: Accent::System, onleave: move |_| kit.set(false) }
        };
    }
    rsx! { Everything {} }
}

/// The kit ([`kit::Kit`]) in the look it is made in, an iPhone's, under a
/// finger, whatever the machine.
#[component]
fn KitShown(
    page: String,
    accent: Accent,
    #[props(default)] still: bool,
    size: Option<(f64, f64)>,
    onleave: Option<EventHandler<()>>,
) -> Element {
    let appearance = chosen().0;
    // One the page can turn, so one of the two: the system's is read as
    // light, as nothing here can see it.
    let mut dark = use_signal(|| appearance == Appearance::Dark);
    let appearance = if dark() {
        Appearance::Dark
    } else {
        Appearance::Light
    };
    let mut theme = Theme::ios();
    // iOS's own blue, which unit's is a darker one of for its words' sake.
    if accent == Accent::System {
        theme.light.accent = "#0088ff";
    }
    page_colours(&theme, appearance);
    let motion = if still {
        MotionSetting::Reduced
    } else {
        chosen_motion()
    };
    rsx! {
        UnitRoot { appearance, density: Density::Touch, accent: Accent::Theme, theme, motion,
            presents: Presents::Unit,
            Sized { size }
            kit::Kit { first: kit::Demo::named(&page), dark: dark(), ondark: move |d| dark.set(d), onleave }
        }
    }
}

#[component]
fn Everything() -> Element {
    let (appearance, density) = chosen();
    let appearance = use_signal(|| appearance);
    let density = use_signal(|| density);
    let theme = use_signal(chosen_theme);
    let motion = use_signal(chosen_motion);
    let presents = use_signal(chosen_presents);
    rsx! {
        Shown { appearance, density, theme, motion, presents, accent: Accent::System }
    }
}

/// Who draws the page's context menu: the system, with the environment's
/// UNIT_PRESENTS=system; unit otherwise.
fn chosen_presents() -> Presents {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("UNIT_PRESENTS").is_ok_and(|p| p == "system") {
        return Presents::System;
    }
    Presents::Unit
}

/// How the page moves: the environment's UNIT_MOTION (full, reduced), or a
/// web page's `?motion=reduced`; the system's otherwise.
fn chosen_motion() -> MotionSetting {
    #[cfg(not(target_arch = "wasm32"))]
    let asked = std::env::var("UNIT_MOTION").unwrap_or_default();
    #[cfg(target_arch = "wasm32")]
    let asked = web_query("motion");
    match asked.as_str() {
        "full" => MotionSetting::Full,
        "reduced" => MotionSetting::Reduced,
        _ => MotionSetting::System,
    }
}

/// Which of unit's themes the page starts in: the environment's
/// UNIT_THEME (unit, soft, sharp, glass, macos, ios, adwaita, or platform
/// for the one drawn after this machine's), or a web page's `?theme=soft`.
fn chosen_theme() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    let asked = std::env::var("UNIT_THEME").unwrap_or_default();
    #[cfg(target_arch = "wasm32")]
    let asked = web_query("theme");
    let asked = match asked.as_str() {
        "platform" => Look::platform().theme.name.to_string(),
        _ => asked,
    };
    Theme::all()
        .iter()
        .position(|t| t.name.eq_ignore_ascii_case(&asked))
        .unwrap_or(0)
}

/// A query parameter of the page's address, on the web.
#[cfg(target_arch = "wasm32")]
fn web_query(name: &str) -> String {
    let search = js_sys::eval("location.search")
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    search
        .trim_start_matches('?')
        .split('&')
        .find_map(|kv| kv.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or_default()
        .to_string()
}

/// The appearance and density the environment asks for: a window can start
/// dark, or at a finger's density, for a look at each:
/// UNIT_APPEARANCE=dark, UNIT_DENSITY=touch.
fn chosen() -> (Appearance, Density) {
    let env = |_name: &str| {
        #[cfg(not(target_arch = "wasm32"))]
        return std::env::var(_name).unwrap_or_default();
        #[cfg(target_arch = "wasm32")]
        return String::new();
    };
    let appearance = match env("UNIT_APPEARANCE").as_str() {
        "dark" => Appearance::Dark,
        "light" => Appearance::Light,
        _ => Appearance::System,
    };
    // The device's own, unless the environment names one.
    let density = match env("UNIT_DENSITY").as_str() {
        "touch" => Density::Touch,
        "regular" => Density::Regular,
        _ => Density::detected(),
    };
    (appearance, density)
}

/// The page as [`Gallery`] draws it, told its window is `width` × `height`
/// CSS pixels: what a window's host tells unit ([`Unit::set_viewport`]),
/// for the tests, which lay it out with no window. Still unless `moving`:
/// a test's clock stands at 0 unless it moves it, so whatever moved would
/// stand where its motion began.
#[component]
pub fn GallerySized(width: f64, height: f64, #[props(default)] moving: bool) -> Element {
    let (appearance, density) = chosen();
    let appearance = use_signal(|| appearance);
    let density = use_signal(|| density);
    let theme = use_signal(chosen_theme);
    let motion = use_signal(move || {
        if moving {
            MotionSetting::Full
        } else {
            MotionSetting::Reduced
        }
    });
    let presents = use_signal(chosen_presents);
    let page = use_hook(chosen_page);
    if page.starts_with("kit") {
        return rsx! {
            KitShown { page, accent: Accent::System, still: !moving, size: (width, height) }
        };
    }
    rsx! {
        Shown { appearance, density, theme, motion, presents, accent: Accent::Theme, size: (width, height) }
    }
}

/// The page at one appearance and density with the theme's own accent: what
/// the audit (`tests/audit.rs`) walks, the same on any machine and whatever
/// the environment says, so its tests can run side by side.
#[component]
pub fn GalleryAt(
    appearance: Appearance,
    density: Density,
    /// The window's size, as a host would tell unit.
    size: Option<(f64, f64)>,
    /// Which of [`Theme::all`]: unit's own unless given.
    #[props(default)]
    theme: usize,
) -> Element {
    let appearance = use_signal(|| appearance);
    let density = use_signal(|| density);
    let theme = use_signal(|| theme);
    // Still: the audit reads every look as it is at rest.
    let motion = use_signal(|| MotionSetting::Reduced);
    let presents = use_signal(|| Presents::Unit);
    rsx! {
        Shown { appearance, density, theme, motion, presents, accent: Accent::Theme, size }
    }
}

#[component]
fn Shown(
    appearance: Signal<Appearance>,
    density: Signal<Density>,
    /// Which of [`Theme::all`].
    theme: Signal<usize>,
    motion: Signal<MotionSetting>,
    presents: Signal<Presents>,
    accent: Accent,
    size: Option<(f64, f64)>,
) -> Element {
    let shown = Theme::all().swap_remove(theme().min(Theme::all().len() - 1));
    // UNIT_GLASS: the theme with its floats and bars of glass, as a host
    // draws Soft (`Theme::soft().with_glass()`).
    #[cfg(not(target_arch = "wasm32"))]
    let shown = if std::env::var_os("UNIT_GLASS").is_some() {
        shown.with_glass()
    } else {
        shown
    };
    page_colours(&shown, appearance());
    rsx! {
        UnitRoot { appearance: appearance(), density: density(), accent, theme: shown, motion: motion(), presents: presents(), class: "gallery",
            style { {GALLERY_CSS} }
            Sized { size }
            Page { appearance, density, theme, motion, presents }
            // The page's own element, outside any component, as a host's
            // editor is: unit's styles leave its box as the page drew it.
            div { class: "gallery-own" }
        }
    }
}

/// In a browser's canvas, the page behind the canvas takes the gallery's
/// background, by day and by night, and the appearance it is shown in: a
/// phone's browser draws its own bars in the page's color
/// (gallery/blitz/index.html).
fn page_colours(_shown: &Theme, _appearance: Appearance) {
    #[cfg(all(feature = "native", target_arch = "wasm32"))]
    {
        use wasm_bindgen::JsCast;
        let global = js_sys::global();
        if let Some(page) = js_sys::Reflect::get(&global, &"__unitPage".into())
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        {
            let _ = page.call3(
                &global,
                &_shown.light.bg.into(),
                &_shown.dark.bg.into(),
                &_appearance.attr().into(),
            );
        }
    }
}

/// Tells unit how large the window is, as a host does: `size` where the
/// page is told it, and else the window Blitz draws in, followed as it is
/// resized. Blitz sends the page no `resize` event of its own, which a
/// browser's root reads it from.
#[component]
fn Sized(size: Option<(f64, f64)>) -> Element {
    let unit = use_unit();
    if let Some((w, h)) = size {
        unit.set_viewport(w, h);
        return rsx! {};
    }
    // In a browser's canvas the page says how large the window is and where
    // its safe area lies (gallery/blitz/index.html).
    #[cfg(all(feature = "native", target_arch = "wasm32"))]
    return rsx! { CanvasWindow {} };
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    return rsx! { unit_native::Host {} };
    #[cfg(not(feature = "native"))]
    return rsx! {};
}

/// The canvas's size and the safe area inside it, as the page around the
/// canvas measures them (`window.__unitWindow`: width, height, then the
/// insets from the top round to the left), given to unit as they change. A
/// phone's browser draws its own bars over a page that asks to reach the
/// screen's edges, and says how far in they come. And the canvas's frames.
#[cfg(all(feature = "native", target_arch = "wasm32"))]
#[component]
fn CanvasWindow() -> Element {
    let unit = use_unit();
    let running = use_signal(|| false);
    use_hook(move || {
        let last = std::cell::Cell::new([0.0f64; 6]);
        unit::scroll::frames(unit, running, move |_| {
            let measured = js_sys::Reflect::get(&js_sys::global(), &"__unitWindow".into())
                .ok()
                .filter(|v| !v.is_undefined());
            if let Some(measured) = measured {
                let at = |i: u32| {
                    js_sys::Reflect::get_u32(&measured, i)
                        .ok()
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0)
                };
                let now = [at(0), at(1), at(2), at(3), at(4), at(5)];
                // Only what has changed: the gallery's own Phone and Keyboard
                // set a safe area of their own, to be kept until the window's does.
                if now != last.get() {
                    last.set(now);
                    if now[0] > 0.0 && now[1] > 0.0 {
                        unit.set_viewport(now[0], now[1]);
                    }
                    unit.set_insets(Insets {
                        top: now[2],
                        right: now[3],
                        bottom: now[4],
                        left: now[5],
                    });
                }
            }
            true
        });
        // After the loop above has begun, which keeps the browser's own
        // frames: it never ends, and on the window's it would draw the page
        // again in every one.
        let shell = consume_context::<std::sync::Arc<dyn blitz_traits::shell::ShellProvider>>();
        unit.set_frames(move || Box::pin(blitz_traits::shell::next_frame(&*shell)));
    });
    rsx! {}
}

/// How many of [`Theme::all`] are unit's own, before those drawn after a
/// platform.
const OWN_THEMES: usize = 4;

const GALLERY_CSS: &str = r#"
html, body { margin: 0; }
/* The page is as long as its content: its colour goes on above and below it, where it is
   pulled past its ends. */
.gallery { min-height: 100vh; padding: 20px 24px 80px;
           box-shadow: 0 -100vh 0 var(--unit-bg), 0 100vh 0 var(--unit-bg); }
.gallery-grid { display: flex; flex-wrap: wrap; gap: 16px; align-items: flex-start; }
.gallery-grid > .unit-card { width: 340px; max-width: 100%; }
.gallery-grid > .unit-card.gallery-wide { width: 696px; }
.gallery-said { color: var(--unit-dim); margin-top: 8px; }
.gallery-last { position: fixed; top: 8px; left: 50%; width: 280px; margin-left: -140px; z-index: 50;
                padding: 6px 14px; text-align: center; font-size: 0.85em; pointer-events: none;
                white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.gallery-own { width: 100px; height: 1px; padding: 0 10px; }
.gallery-dot { width: 10px; height: 10px; border-radius: 5px; background: #b4541a; }
/* A shelf that scrolls under panes of glass. */
.gallery-scene { position: relative; height: 380px; overflow: hidden; border-radius: var(--unit-radius-large);
                 background: var(--unit-bg); }
.gallery-scene-page { position: absolute; left: 0; top: 0; width: 100%; height: 100%; overflow-y: auto;
                      box-sizing: border-box; padding: 64px 16px 90px; }
.gallery-covers { display: flex; flex-wrap: wrap; gap: 12px; margin-bottom: 14px; }
.gallery-cover { width: 96px; height: 132px; border-radius: 4px 8px 8px 4px; }
/* The bar: two panes of one group. Beside it, a group of its own, a button
   whose menu is unit's: where the theme's floats are glass it pours out of
   the button and back into it. */
.gallery-glass-top { position: absolute; left: 12px; right: 68px; top: 10px; height: 44px;
                     display: flex; gap: 12px; align-items: flex-start; }
.gallery-glass-corner { position: absolute; right: 12px; top: 10px; width: 44px; height: 44px; }
.gallery-glass-top > .unit-glass, .gallery-glass-corner > .unit-glass, .gallery-glass-bottom > .unit-glass {
    height: 44px; box-sizing: border-box; padding: 0 6px; display: flex; align-items: center; gap: 4px; }
.gallery-glass-round.unit-glass { width: 44px; padding: 0; justify-content: center; }
.gallery-glass-title { flex: 1; justify-content: center; font-weight: 600; }
/* The dock: a pane, and a button beside it that slides into it and out. */
.gallery-glass-bottom { position: absolute; left: 50%; bottom: 14px; width: 300px; margin-left: -150px;
                        height: 44px; display: flex; gap: 12px; }
.gallery-glass-dock { flex: 1; justify-content: space-around; }
.gallery-glass-add { width: 44px; justify-content: center;
                     transition: transform var(--unit-motion-enter) var(--unit-ease); }
.gallery-glass-add.joined { transform: translateX(-20px); }
.gallery-glass-pane { position: absolute; left: 16px; top: 84px; width: 210px; padding: 12px 14px;
                      display: flex; flex-direction: column; gap: 8px; box-sizing: border-box; }
"#;

#[component]
fn Page(
    appearance: Signal<Appearance>,
    density: Signal<Density>,
    theme: Signal<usize>,
    motion: Signal<MotionSetting>,
    presents: Signal<Presents>,
) -> Element {
    let unit = use_unit();
    // For a long press while the finger is still down. With UNIT_NO_TIMER set
    // the page has none, and a hold fires on the release.
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    use_hook(move || {
        if std::env::var_os("UNIT_NO_TIMER").is_none() {
            unit.set_timer(unit_native::sleep);
        }
    });
    let mut said = use_signal(|| String::from("Nothing yet."));
    let mut bold = use_signal(|| false);
    let mut strong = use_signal(|| false);
    let mut folded = use_signal(|| false);
    let mut italic = use_signal(|| false);
    let mut spelling = use_signal(|| true);
    let mut wrap = use_signal(|| false);
    let mut glassy = use_signal(|| true);
    let mut glass_joined = use_signal(|| false);
    let mut size = use_signal(|| Some(1usize));
    let mut view = use_signal(|| Some(0usize));
    let mut tone = use_signal(|| Some(1usize));
    let mut hour = use_signal(|| 9u32);
    let mut volume = use_signal(|| 0.4f64);
    let mut stepped = use_signal(|| 3.0f64);
    let mut name = use_signal(String::new);
    let mut secret = use_signal(String::new);
    let mut reader = use_signal(String::new);
    let mut notes = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut wrong = use_signal(|| false);
    let mut font = use_signal(|| Some(0usize));
    let mut circle = use_signal(|| 0usize);
    let mut faces = use_signal(|| vec![true, false, false]);
    let mut tab = use_signal(|| 0usize);
    let mut picked = use_signal(|| Some(2usize));
    let mut modal = use_signal(|| false);
    let mut sheet = use_signal(|| false);
    let mut alert = use_signal(|| false);
    // A sheet put in the page only while it is open, as an app that
    // mounts each of its sheets on demand does.
    let mut mounted = use_signal(|| false);
    let mut markup = use_signal(|| 0usize);
    let mut synced = use_signal(|| vec![true, false]);
    let mut every = use_signal(|| Some(0usize));
    let mut advanced = use_signal(|| false);
    let mut pinned = use_signal(|| false);
    // What a phone would set: its safe area, and the keyboard up.
    let mut edges = use_signal(|| 0usize);
    let mut tip = use_signal(|| true);
    let mut place = use_signal(|| 0usize);
    let mut went = use_signal(Vec::<&str>::new);
    let mut journal = use_signal(|| false);
    let mut folder = use_signal(|| String::from("Archive"));
    // The file browser: where it is, how it shows the folder, what it has
    // chosen, how it is sorted, and what the search holds.
    let mut path = use_signal(|| vec![String::from("Home"), String::from("Journal")]);
    let mut icons = use_signal(|| true);
    let mut chosen = use_signal(|| Selection::only("Notes.md"));
    let mut sort = use_signal(|| Sort {
        column: 0,
        ascending: true,
    });
    let mut query = use_signal(String::new);
    // The photos: which are chosen, and the one the viewer shows.
    let mut picked_photos = use_signal(Selection::new);
    let mut tray_chosen = use_signal(Selection::new);
    let mut viewing = use_signal(|| None::<usize>);
    // The photo opened from the grid and where its tile is, which it flies
    // out of and back into.
    let mut opened_from = use_signal(|| None::<(usize, Spot)>);

    let edit = vec![
        Item::new(CUT, "Cut").shortcut("⌘X").into(),
        Item::new(COPY, "Copy").shortcut("⌘C").into(),
        Item::new(PASTE, "Paste")
            .shortcut("⌘V")
            .enabled(false)
            .into(),
        Entry::Separator,
        Item::new(WRAP, "Wrap Lines").checked(wrap()).into(),
        Item::new(DELETE, "Delete")
            .icon(paths::TRASH)
            .destructive()
            .into(),
        Entry::submenu(
            "Heading",
            vec![
                Item::new(H1, "Heading 1").into(),
                Item::new(H2, "Heading 2").into(),
            ],
        ),
    ];
    let pick = move |id: usize| {
        if id == WRAP {
            wrap.toggle();
        }
        said.set(format!("Menu item {id} chosen."));
    };
    let fonts: Vec<Choice> = vec!["System".into(), "Serif".into(), "Mono".into()];
    let face_choices: Vec<Choice> = vec![
        Choice::new("Sans").styled("font-family: sans-serif"),
        Choice::new("Serif").styled("font-family: serif"),
        Choice::new("Mono").styled("font-family: monospace"),
    ];
    let fruit: Vec<String> = ["Apple", "Apricot", "Banana", "Cherry", "Damson"]
        .map(String::from)
        .into();
    let here = path().last().cloned().unwrap_or_default();
    let files = listing(&here, &query(), sort());
    let shown: Vec<String> = files.iter().map(|f| f.name.clone()).collect();
    let tiles: Vec<Tile> = files.iter().map(File::tile).collect();
    let rows: Vec<TableRow> = files.iter().map(File::row).collect();
    // A file's menu, condensed: what is done most in a palette at its
    // top, the rest in rows under it.
    let file_menu = vec![
        Entry::header(match chosen().len() {
            1 => "1 file".to_string(),
            n => format!("{n} files"),
        }),
        Entry::palette(vec![
            Item::new(OPEN, "Open").icon(paths::ARROW_UP_RIGHT),
            Item::new(RENAME, "Rename").icon(paths::PENCIL),
            Item::new(COPY_FILE, "Duplicate").icon(paths::COPY),
            Item::new(TRASH, "Trash").icon(paths::TRASH).destructive(),
        ]),
        Entry::Separator,
        Item::new(SHARE_FILE, "Share…").icon(paths::SHARE).into(),
    ];
    let on_file = move |id: usize| {
        let n = chosen.peek().len();
        let what = if n == 1 {
            "1 item".to_string()
        } else {
            format!("{n} items")
        };
        said.set(match id {
            OPEN => format!("Open {what}."),
            RENAME => format!("Rename {what}."),
            COPY_FILE => format!("Duplicate {what}."),
            SHARE_FILE => format!("Share {what}."),
            _ => format!("Move {what} to the Trash."),
        });
    };
    let open_file = move |key: String| {
        if folders().contains(&key.as_str()) {
            path.write().push(key);
            chosen.set(Selection::new());
            query.set(String::new());
        } else {
            said.set(format!("Opened {key}."));
        }
    };
    let photos: Vec<Photo> = photos()
        .into_iter()
        .enumerate()
        .map(|(i, p)| match opened_from() {
            Some((at, spot)) if at == i => p.from(spot),
            _ => p,
        })
        .collect();
    let photo_tiles: Vec<Tile> = photos
        .iter()
        .enumerate()
        .map(|(i, p)| {
            Tile::new(format!("photo-{i}"), p.alt.clone())
                .image(p.src.clone())
                .section(if i < 4 { "Daytime" } else { "Evening" })
        })
        .collect();
    // What is waiting to go into an entry: each placed by its own button,
    // the one still uploading not yet to be chosen.
    let tray_tiles: Vec<Tile> = photos
        .iter()
        .take(3)
        .enumerate()
        .map(|(i, p)| {
            let tile = Tile::new(format!("tray-{i}"), p.alt.clone()).image(p.src.clone());
            if i == 2 {
                tile.detail("Uploading…").unselectable()
            } else {
                tile.action("Place", paths::PLUS)
            }
        })
        .collect();

    // The page keeps clear of the window's safe area: its head starts below
    // a status bar, its foot ends above a home indicator, and what it says
    // over the top sits under the one.
    let (safe, _) = unit.edges();
    let names: Vec<String> = Theme::all().iter().map(|t| t.name.to_string()).collect();
    rsx! {
        style {
            ".gallery {{ padding: {20.0 + safe.top}px {24.0 + safe.right}px {80.0 + safe.bottom}px {24.0 + safe.left}px; }} \
             .gallery-last {{ top: {8.0 + safe.top}px; }}"
        }
        Stack { gap: 16.0,
            Stack { axis: Axis::Horizontal, align: Align::Center, wrap: true,
                Heading { level: 1, "unit" }
                Spacer {}
                if let Some(InKit(mut kit)) = try_consume_context::<InKit>() {
                    Button { onpress: move |_| kit.set(true), "Liquid Glass kit" }
                }
                // unit's own; those drawn after a platform are in a card.
                Segmented {
                    label: "Theme",
                    options: names[..OWN_THEMES].to_vec(),
                    selected: Some(theme()).filter(|&t| t < OWN_THEMES),
                    onchange: move |i| theme.clone().set(i),
                }
                Segmented {
                    label: "Appearance",
                    options: vec!["System".into(), "Light".into(), "Dark".into()],
                    selected: Some(match appearance() { Appearance::System => 0, Appearance::Light => 1, Appearance::Dark => 2 }),
                    onchange: move |i| appearance.clone().set([Appearance::System, Appearance::Light, Appearance::Dark][i]),
                }
                Segmented {
                    label: "Edges",
                    options: vec!["Window".into(), "Phone".into(), "Keyboard".into()],
                    selected: Some(edges()),
                    onchange: move |i| {
                        edges.set(i);
                        let phone = Insets { top: 47.0, bottom: 34.0, ..Insets::default() };
                        unit.set_insets(if i == 0 { Insets::default() } else { phone });
                        unit.set_keyboard(if i == 2 { 336.0 } else { 0.0 });
                    },
                }
                Segmented {
                    label: "Motion",
                    options: vec!["System".into(), "Full".into(), "Reduced".into()],
                    selected: Some(match motion() { MotionSetting::System => 0, MotionSetting::Full => 1, MotionSetting::Reduced => 2 }),
                    onchange: move |i| motion.clone().set([MotionSetting::System, MotionSetting::Full, MotionSetting::Reduced][i]),
                }
                Segmented {
                    label: "Density",
                    options: vec!["Pointer".into(), "Touch".into()],
                    selected: Some(if density() == Density::Touch { 1 } else { 0 }),
                    onchange: move |i| density.clone().set(if i == 1 { Density::Touch } else { Density::Regular }),
                }
            }
            Text { dim: true, "Every component, working. What the last one did:" }
            div { class: "gallery-said", role: "status", "{said}" }
            // The same words where they can be seen from far down a long page, as a
            // phone's is: over its top, once something has been done.
            if said() != "Nothing yet." {
                Glass { pill: true, class: "gallery-last", "{said}" }
            }

            div { class: "gallery-grid",
                Card { title: "Buttons",
                    Stack { axis: Axis::Horizontal, wrap: true,
                        Button { onpress: move |_| said.set("Default pressed.".into()), "Default" }
                        Button { variant: Variant::Primary, onpress: move |_| said.set("Primary pressed.".into()), "Primary" }
                        Button { variant: Variant::Ghost, onpress: move |_| said.set("Ghost pressed.".into()), "Ghost" }
                        Button { variant: Variant::Danger, onpress: move |_| said.set("Delete pressed.".into()), "Delete" }
                        Button { disabled: true, onpress: move |_| said.set("Disabled pressed!".into()), "Disabled" }
                        Button { icon: paths::PLUS, onpress: move |_| said.set("Add pressed.".into()), "Add" }
                        // The system's picker, by a press or Return and Space.
                        FileButton { label: "Choose Pictures…", icon: paths::PHOTO, accept: "image/*",
                                     multiple: true,
                                     onchoose: move |files: Vec<dioxus::html::FileData>| {
                                         let names: Vec<String> = files.iter().map(|f| f.name()).collect();
                                         said.set(format!("Chose {}.", names.join(", ")));
                                     },
                                     oncancel: move |_| said.set("Chose nothing.".into()) }
                        Button { icon: paths::SHARE, label: "Share", variant: Variant::Ghost, class: "unit-icon",
                                 onpress: move |_| said.set("Share pressed.".into()) }
                        ToggleButton { pressed: bold(), label: "Bold", onchange: move |v| bold.set(v), b { "B" } }
                        // A toolbar's: pressed, it leaves the keys where they were.
                        ToggleButton { pressed: italic(), label: "Italic", refuses_keys: true,
                                       onchange: move |v| {
                                           italic.set(v);
                                           said.set(format!("Italic {}.", if v { "on" } else { "off" }));
                                       },
                                       i { "I" } }
                        // Drawn as the page's own, and a button to Tab and Return.
                        Pressable { class: "gallery-tile", "aria-label": "A tile",
                                    onpress: move |_| said.set("Tile pressed.".into()), "Tile" }
                        // The same for a tool over an editor, which keeps its keys.
                        Pressable { class: "gallery-tile", refuses_keys: true, inline: true, "aria-label": "A tool",
                                    onpress: move |_| said.set("Tool pressed.".into()), "Tool" }
                        // A toolbar's: Ghost, until pressed.
                        ToggleButton { variant: Variant::Ghost, pressed: pinned(), label: "Pin", icon: paths::BOOKMARK,
                                       onchange: move |v| pinned.set(v) }
                        MenuButton { variant: Variant::Ghost, class: "unit-icon", label: "More", icon: paths::MORE,
                                     entries: edit.clone(), onpick: pick }
                        Button { variant: Variant::Link, "title": "Every version kept of this entry",
                                 onpress: move |_| said.set("Versions pressed.".into()),
                                 oncontextmenu: move |e: MouseEvent| {
                                     e.prevent_default();
                                     said.set("Versions' menu.".into());
                                 },
                                 "Versions…" }
                    }
                }
                Card { title: "Choices",
                    Checkbox { checked: spelling(), onchange: move |v| spelling.set(v), "Check spelling" }
                    Checkbox { checked: false, disabled: true, onchange: move |_| {}, "Unavailable" }
                    Switch { on: wrap(), onchange: move |v| wrap.set(v), "Wrap lines" }
                    Divider {}
                    RadioGroup {
                        label: "Size",
                        options: vec!["Small".into(), "Medium".into(), "Large".into()],
                        selected: size(),
                        onchange: move |i| size.set(Some(i)),
                    }
                    Divider {}
                    Segmented {
                        label: "View",
                        options: vec!["Day".into(), "Week".into(), "Month".into()],
                        selected: view(),
                        onchange: move |i| view.set(Some(i)),
                    }
                    Divider {}
                    Swatches {
                        label: "Colour",
                        swatches: vec![
                            Swatch::new("Rose", "#f7c9c9").edge("#d99a9a"),
                            Swatch::new("Sage", "#cfe3cc").edge("#93b38e"),
                            Swatch::new("Sky", "#a9dcf7").edge("#6fb3d8"),
                            Swatch::new("Ink", "#3a3a3c"),
                        ],
                        selected: tone(),
                        onchange: move |i| tone.set(Some(i)),
                        SwatchAction { label: "Random", icon: paths::SHUFFLE,
                                       onpress: move |_| tone.set(Some((tone().unwrap_or(0) + 1) % 4)) }
                    }
                    Stack { axis: Axis::Horizontal, align: Align::Center,
                        Text { "Every day at {hour()}:00" }
                        Spacer {}
                        Stepper { label: "Hour", value_text: format!("{}:00", hour()),
                                  can_decrement: hour() > 0, can_increment: hour() < 23,
                                  ondecrement: move |_| hour.set(hour() - 1),
                                  onincrement: move |_| hour.set(hour() + 1) }
                    }
                }
                Card { title: "Sliders",
                    Field { label: "Volume", note: format!("{:.0}%", volume() * 100.0),
                        Slider { label: "Volume", value: volume(), text: format!("{:.0}%", volume() * 100.0),
                                 onchange: move |v| volume.set(v) }
                    }
                    Field { label: "Steps", note: format!("{}", stepped()),
                        Slider { label: "Steps", value: stepped(), min: 0.0, max: 10.0, step: 1.0,
                                 onchange: move |v| stepped.set(v) }
                    }
                    Progress { label: "Progress", value: volume() }
                }
                Card { title: "Text",
                    TextField { label: "Name", value: name(), placeholder: "Your name",
                                oninput: move |v| name.set(v) }
                    TextField { label: "Password", kind: InputKind::Password, revealable: true,
                                value: secret(), autocomplete: "new-password",
                                oninput: move |v| secret.set(v) }
                    TextArea { label: "Notes", value: notes(), rows: 3, oninput: move |v| notes.set(v) }
                    Text { dim: true, "Hello, {name}. Your password is {secret().chars().count()} characters long." }
                }
                Card { title: "Sign in",
                    Text { dim: true, "The code sent to ana@example.com. 123456 is right." }
                    CodeField { label: "Code", value: code(), invalid: wrong(),
                                oninput: move |v| { code.set(v); wrong.set(false); },
                                oncomplete: move |v: String| {
                                    let right = v == "123456";
                                    wrong.set(!right);
                                    said.set(if right { "Signed in.".into() } else { format!("{v} is not the code.") });
                                } }
                }
                Card { title: "Menus",
                    Stack { axis: Axis::Horizontal, wrap: true, align: Align::Center,
                        // A drawn chevron, not a glyph a face may lack.
                        MenuButton { entries: edit.clone(), onpick: pick,
                            "Edit" Icon { d: paths::CHEVRON_DOWN, size: 14.0 } }
                        Select { label: "Font", choices: fonts.clone(), selected: font(),
                                 onpick: move |i| font.set(Some(i)) }
                    }
                    ContextMenu { entries: edit.clone(), onpick: pick,
                        div { class: "unit-callout", style: "margin-top: 10px",
                            "Right-click or hold here for a context menu." }
                    }
                    LongPress { onhold: move |_| said.set("Held.".into()),
                                onpress: move |_| said.set("Tapped, not held.".into()),
                        div { class: "unit-callout", "Tap or hold here." }
                    }
                    Chips { label: "Faces", choices: face_choices, on: faces(),
                            onpick: move |i: usize| faces.with_mut(|f: &mut Vec<bool>| f[i] = !f[i]) }
                    Chips { label: "Circle", single: true, on: (0..3).map(|i| circle() == i).collect::<Vec<_>>(),
                            choices: vec![Choice::new("Only You"),
                                          Choice::new("Family").dot("#b4541a").badge("4"),
                                          Choice::new("Friends").dot("#3a7bd5").badge("12")],
                            onpick: move |i: usize| circle.set(i) }
                }
                Card { title: "Navigation",
                    Tabs { label: "Sections", tabs: vec!["General".into(), "Editor".into(), "About".into()],
                           selected: tab(), onchange: move |i| tab.set(i),
                        match tab() {
                            0 => rsx! { Text { "General settings would go here." } },
                            1 => rsx! { Text { "Editor settings would go here." } },
                            _ => rsx! { Text { "unit, a component library." } },
                        }
                    }
                    ListBox { label: "Fruit", items: fruit.clone(), selected: picked(),
                              onchange: move |i| picked.set(Some(i)),
                              onactivate: move |i: usize| said.set(format!("Opened {}.", fruit[i])) }
                    Disclosure { title: "More details",
                        Text { "Hidden until opened." }
                    }
                }
                Card { title: "Icons",
                    div { style: "display: flex; flex-wrap: wrap; gap: 14px;",
                        for (name, d) in paths::ALL {
                            span { key: "{name}", title: "{name}", Icon { d, size: 24.0 } }
                        }
                        Icon { d: paths::BOOKMARK, ink: Ink::Accent, filled: true, size: 24.0 }
                        Icon { d: paths::PLAY, filled: true, size: 24.0 }
                    }
                }
                Card { title: "Lists",
                    Section { title: "Account", footer: "Rows in a group, as a settings pane has them.",
                        Row { title: "Name", trailing: rsx! {
                            TextField { inline: true, label: "Name", value: name(), placeholder: "Your name",
                                        oninput: move |v| name.set(v) }
                        } }
                        Row { title: "Appearance", detail: "System", icon: paths::SHARE,
                              accessory: Accessory::Chevron,
                              onpress: move |_| said.set("Appearance opened.".into()) }
                        Switch { on: wrap(), onchange: move |v| wrap.set(v), "Wrap lines" }
                        TextField { inline: true, label: "Add a reader", placeholder: "Add a reader…",
                                    value: reader(), oninput: move |v| reader.set(v),
                                    action: "Add", action_disabled: reader().trim().is_empty(),
                                    onaction: move |v: String| { said.set(format!("Added {v}.")); reader.set(String::new()); } }
                        Row { title: "Sign Out", destructive: true,
                              onpress: move |_| said.set("Signed out.".into()) }
                    }
                    Section { title: "Libraries",
                        Row { title: "Journal", accessory: Accessory::Check(true),
                              onpress: move |_| said.set("Journal opened.".into()) }
                        Row { title: "Archive", onpress: move |_| said.set("Archive opened.".into()),
                              leading: rsx! { div { class: "gallery-dot" } },
                              trailing: rsx! {
                                  Button { variant: Variant::Ghost, onpress: move |_| said.set("Archive removed.".into()), "Remove" }
                              } }
                    }
                    Section { title: "Contents", footer: "Rows set in by their depth, as a nested list's are.",
                        Row { title: "Part One", onpress: move |_| said.set("Part One opened.".into()) }
                        Row { title: "The Harbour", depth: 1, subtitle: "Chapter 1",
                              onpress: move |_| said.set("The Harbour opened.".into()) }
                        Row { title: "Low tide", depth: 2, subtitle: "From Ana",
                              note: "\u{201c}The boats lean over on the mud.\u{201d}",
                              onpress: move |_| said.set("Low tide opened.".into()) }
                    }
                    Section { title: "Sync", footer: "Each ticked on its own; how often, a choice of three.",
                        Segmented { label: "How often", options: vec!["Hourly".into(), "Daily".into(), "Weekly".into()],
                                    selected: every(), onchange: move |i| every.set(Some(i)) }
                        for (i, m) in ["Journals", "Pictures"].into_iter().enumerate() {
                            Row { key: "{i}", title: m, accessory: Accessory::Checkbox(synced()[i]),
                                  onpress: move |_| synced.with_mut(|s| s[i] = !s[i]) }
                        }
                        Row { title: "Last synced", subtitle: "Three days ago: some changes are only here",
                              tone: Tone::Warning, "title": "Sync again to send them",
                              oncontextmenu: move |e: MouseEvent| {
                                  e.prevent_default();
                                  said.set("Last synced's menu.".into());
                              },
                              onpress: move |_| said.set("Synced.".into()) }
                        Row { title: "Advanced", accessory: Accessory::Chevron, expanded: advanced(),
                              onpress: move |_| advanced.set(!advanced()) }
                        if advanced() {
                            Row { title: "Server", detail: "sync.example.com", depth: 1 }
                        }
                    }
                    Section { title: "Markup",
                        for (i, m) in ["Markdown", "Plain text", "Org"].into_iter().enumerate() {
                            Row { key: "{i}", title: m, subtitle: (i == 0).then(|| "What the editor writes".to_string()),
                                  accessory: Accessory::Check(markup() == i),
                                  onpress: move |_| markup.set(i) }
                        }
                    }
                }
                Card { title: "Navigation stack",
                    div { style: "height: 190px",
                        NavStack {
                            onback: move |_| { went.write().pop(); },
                            places: std::iter::once("Library").chain(went()).enumerate().map(|(depth, name)| {
                                let within: &[&str] = match depth {
                                    0 => &["Journal", "Letters"],
                                    1 => &["October", "November"],
                                    _ => &[],
                                };
                                let under = depth.checked_sub(1).map(|d| match d {
                                    0 => "Library",
                                    d => went()[d - 1],
                                });
                                Place::new(name, rsx! {
                                    NavBar { title: name, back: under.map(str::to_string), onback: move |_| { went.write().pop(); } }
                                    Section {
                                        for &d in within {
                                            Row { key: "{d}", title: d, accessory: Accessory::Chevron,
                                                  onpress: move |_| went.write().push(d) }
                                        }
                                        if within.is_empty() {
                                            Row { title: "Nothing written yet" }
                                        }
                                    }
                                })
                            }).collect::<Vec<_>>(),
                        }
                    }
                }
                Card { title: "Bars",
                    NavBar { title: "Entries", back: "Library",
                             onback: move |_| said.set("Back to Library pressed.".into()),
                             forward: "Harbour", onforward: move |_| said.set("Forward pressed.".into()),
                             trailing: rsx! {
                                 Button { icon: paths::PLUS, label: "New", variant: Variant::Ghost, class: "unit-icon",
                                          onpress: move |_| said.set("New pressed.".into()) }
                             } }
                    NavBar { title: "The Harbour at Low Tide, in October", back: "Library",
                             onback: move |_| said.set("Back to Library pressed.".into()),
                             trailing: rsx! {
                                 for (name, d) in [("Search", paths::SEARCH), ("Share", paths::SHARE),
                                                   ("Bookmark", paths::BOOKMARK), ("More", paths::MORE)] {
                                     Button { key: "{name}", icon: d, label: name, variant: Variant::Ghost, class: "unit-icon",
                                              onpress: move |_| said.set(format!("{name} pressed.")) }
                                 }
                             } }
                    TabBar { label: "Places", selected: place(), onchange: move |i| place.set(i),
                             trailing: rsx! {
                                 Button { variant: Variant::Primary, class: "unit-icon", label: "New entry", icon: paths::PLUS,
                                          onpress: move |_| said.set("New entry pressed.".into()) }
                             },
                             items: vec![
                                 BarItem::new("Shelf", paths::MORE),
                                 BarItem::new("Search", paths::SEARCH),
                                 BarItem::new("Share", paths::SHARE),
                             ] }
                    Tree { label: "Folders",
                        TreeRow { label: "Journal", expanded: journal(), selected: folder() == "Journal",
                                  leading: rsx! { span { style: "display: block; width: 10px; height: 10px; border-radius: 3px; background: #a9dcf7" } },
                                  detail: "2",
                                  ontoggle: move |v| journal.set(v), onpress: move |_| folder.set("Journal".into()),
                                  onmenu: move |_| said.set("Journal's menu.".into()) }
                        if journal() {
                            for f in ["2026", "Drafts"] {
                                TreeRow { key: "{f}", label: f, depth: 1, selected: folder() == f,
                                          onpress: move |_| folder.set(f.into()) }
                            }
                        }
                        TreeRow { label: "Archive", selected: folder() == "Archive",
                                  onpress: move |_| folder.set("Archive".into()) }
                    }
                }
                Card { title: "Frame", class: "gallery-wide",
                    div { class: "gallery-scene",
                        Frame { folded: folded(),
                            sidebar: rsx! {
                                Sidebar { label: "A library",
                                    header: rsx! { SidebarButton { folded: false, onfold: move |f| folded.set(f) } },
                                    footer: rsx! { Text { dim: true, "The month" } },
                                    Row { title: "Shelf", icon: paths::LIBRARY,
                                          onpress: move |_| said.set("Shelf pressed.".into()) }
                                    Row { title: "Bookmarks", icon: paths::BOOKMARK,
                                          onpress: move |_| said.set("Bookmarks pressed.".into()) }
                                }
                            },
                            top: rsx! {
                                Toolbar { label: "Tools",
                                    start: folded().then(|| rsx! { SidebarButton { folded: true, onfold: move |f| folded.set(f) } }),
                                    end: rsx! {
                                        Button { icon: paths::MORE, class: "unit-icon", label: "More tools",
                                                 onpress: move |_| said.set("More tools pressed.".into()) }
                                    },
                                    ToggleButton { label: "Strong", pressed: strong(), onchange: move |v| strong.set(v), "B" }
                                    ToolGap {}
                                    Button { onpress: move |_| said.set("Lists pressed.".into()), "Lists" }
                                }
                            },
                            Section { title: "Beside a sidebar, or over a dock",
                                for name in ["Harbour", "Lighthouse", "Ferry", "Breakwater", "Mooring"] {
                                    Row { key: "{name}", title: name }
                                }
                            }
                        }
                    }
                    Dock { label: "A dock",
                        trailing: rsx! {
                            DockButton { label: "Add a page", icon: paths::PLUS,
                                         onpress: move |_| said.set("Add a page pressed.".into()) }
                        },
                        DockItem { label: "The shelf", icon: paths::LIBRARY, on: true,
                                   onpress: move |_| said.set("The shelf pressed.".into()) }
                        DockItem { label: "Marked pages", icon: paths::BOOKMARK,
                                   onpress: move |_| said.set("Marked pages pressed.".into()) }
                        DockItem { label: "Find a page", icon: paths::SEARCH,
                                   onpress: move |_| said.set("Find a page pressed.".into()) }
                    }
                }
                Card { title: "Glass", class: "gallery-wide",
                    div { class: "gallery-scene",
                        div { class: "gallery-scene-page",
                            div { class: "gallery-covers",
                                for (i, tone) in ["#b4432f", "#2f6f8f", "#e0a526", "#3d7a4a", "#6a4c93", "#1f2a44",
                                                  "#d2691e", "#111111", "#c2185b", "#00897b", "#f4511e", "#5c6bc0"]
                                    .into_iter().enumerate() {
                                    div { key: "{i}", class: "gallery-cover", style: "background: {tone}" }
                                }
                            }
                            for i in 0..4 {
                                Text { key: "{i}",
                                    "We rowed out past the buoy before anyone was awake. The water was glass,                                      and the far shore was still a grey line under the pines. Grandpa says the                                      pike come up at dawn. We saw nothing but our own wake, and a heron that                                      would not look at us." }
                            }
                        }
                        // Before the bars, so that the menu one of them opens is drawn
                        // over it and not under.
                        Glass { class: "gallery-glass-pane",
                            Heading { level: 3, "A pane" }
                            Text { dim: true, "The shelf scrolls under it, frosted, and bends at its rim." }
                            Switch { on: glassy(), onchange: move |v| glassy.set(v), "Wrap lines" }
                        }
                        GlassGroup { class: "gallery-glass-top",
                            Glass { pill: true, lights: true, class: "gallery-glass-round",
                                Button { icon: paths::CHEVRON_LEFT, label: "Back", variant: Variant::Ghost, class: "unit-icon",
                                         onpress: move |_| said.set("Back, on glass, pressed.".into()) }
                            }
                            Glass { pill: true, class: "gallery-glass-title", "The Lake" }
                        }
                        GlassGroup { class: "gallery-glass-corner",
                            Glass { pill: true, lights: true, class: "gallery-glass-round",
                                MenuButton { icon: paths::MORE, label: "More, on glass", variant: Variant::Ghost,
                                             class: "unit-icon", height: 44.0,
                                             // A page's menu on a phone: what is done most in
                                             // a palette, a choice of three, and the rest in
                                             // submenus, which a phone has no room for beside it.
                                             entries: vec![
                                                 Entry::palette(vec![
                                                     Item::new(1, "Share").icon(paths::SHARE),
                                                     Item::new(2, "Bookmarked").icon(paths::BOOKMARK).checked(true),
                                                     Item::new(3, "Duplicate").icon(paths::COPY),
                                                     Item::new(5, "Trash").icon(paths::TRASH).destructive(),
                                                 ]),
                                                 Entry::palette(vec![
                                                     Item::new(11, "Reflow").checked(true),
                                                     Item::new(12, "Pages").checked(false),
                                                     Item::new(13, "Source").checked(false),
                                                 ]),
                                                 Entry::submenu("Page", vec![
                                                     Item::new(20, "Page or Album Here…").icon(paths::PLUS).into(),
                                                     Item::new(21, "New Library…").checked(false).into(),
                                                 ]),
                                                 Entry::submenu("Attach", vec![
                                                     Item::new(22, "Photo…").icon(paths::PHOTO).into(),
                                                     Item::new(23, "File…").icon(paths::DOCUMENT).into(),
                                                 ]),
                                                 // A dot of its colour by a circle's name.
                                                 Entry::submenu("Show to", vec![
                                                     Item::new(24, "Everyone").icon(paths::EYE).into(),
                                                     Item::new(6, "Family").dot("#d2691e").checked(true).into(),
                                                     Item::new(7, "Book Club").dot("#2f6f8f").checked(false).into(),
                                                     Entry::Separator,
                                                     Entry::palette(vec![
                                                         Item::new(8, "Red").dot("#c2301c"),
                                                         Item::new(9, "Gold").dot("#e0a526"),
                                                         Item::new(10, "Blue").dot("#2163c0"),
                                                     ]),
                                                 ]),
                                                 Entry::submenu("History", vec![
                                                     Item::new(25, "Versions…").into(),
                                                     Item::new(26, "Undo Last Change").icon(paths::UNDO).into(),
                                                 ]),
                                                 Entry::submenu("Move", vec![
                                                     Item::new(27, "Move to…").into(),
                                                     Item::new(28, "Move Earlier").icon(paths::ARROW_UP).enabled(false).into(),
                                                     Item::new(29, "Move Later").icon(paths::ARROW_DOWN).into(),
                                                 ]),
                                             ],
                                             onpick: move |i| said.set(format!("Item {i}, from the glass menu, picked.")) }
                            }
                        }
                        GlassGroup { class: "gallery-glass-bottom",
                            Glass { pill: true, class: "gallery-glass-dock",
                                for (name, d) in [("Bookmarks", paths::BOOKMARK), ("Shelf", paths::LIBRARY),
                                                  ("Search", paths::SEARCH), ("Settings", paths::GEAR)] {
                                    Button { key: "{name}", icon: d, label: name, variant: Variant::Ghost, class: "unit-icon",
                                             onpress: move |_| said.set(format!("{name}, on glass, pressed.")) }
                                }
                            }
                            Glass { pill: true, lights: true, class: if glass_joined() { "gallery-glass-add joined" } else { "gallery-glass-add" },
                                Button { icon: paths::PLUS, label: "Join the dock", variant: Variant::Ghost, class: "unit-icon",
                                         onpress: move |_| {
                                             glass_joined.toggle();
                                             said.set(if glass_joined() { "The button flowed into the dock." } else { "The button parted from the dock." }.into());
                                         } }
                            }
                        }
                    }
                }
                Card { title: "Files", class: "gallery-wide",
                    Stack { axis: Axis::Horizontal, align: Align::Center, wrap: true,
                        Breadcrumbs { path: path(), label: "Folders",
                                      onpick: move |i: usize| {
                                          path.write().truncate(i + 1);
                                          chosen.set(Selection::new());
                                      } }
                        Spacer {}
                        Segmented { label: "Show", options: vec!["Icons".into(), "List".into()],
                                    selected: Some(if icons() { 0 } else { 1 }),
                                    onchange: move |i| icons.set(i == 0) }
                    }
                    SearchField { label: "Search files", placeholder: "Search {here}", value: query(),
                                  oninput: move |q: String| {
                                      let folder = path.peek().last().cloned().unwrap_or_default();
                                      let names: Vec<String> = listing(&folder, &q, *sort.peek())
                                          .into_iter().map(|f| f.name).collect();
                                      chosen.write().retain(&names);
                                      query.set(q);
                                  } }
                    if shown.is_empty() && query().is_empty() {
                        EmptyState { icon: paths::LIBRARY, title: "{here} is empty",
                                     "Files saved here will show up here." }
                    } else if shown.is_empty() {
                        EmptyState { icon: paths::SEARCH, title: "No files match",
                                     action: "Clear Search", onaction: move |_| query.set(String::new()),
                                     "Nothing in {here} has \u{201c}{query}\u{201d} in its name." }
                    } else if icons() {
                        TileGrid { label: "Files in {here}", tiles, size: 96.0, selection: chosen(),
                                   onselect: move |s| chosen.set(s), onactivate: open_file,
                                   menu: file_menu.clone(), onpick: on_file }
                    } else {
                        Table { label: "Files in {here}", rows, selection: chosen(),
                                columns: vec![
                                    Column::new("Name").sortable(),
                                    Column::new("Size").width(76.0).end().sortable(),
                                    Column::new("Modified").width(104.0).sortable().secondary(),
                                ],
                                sort: sort(), onsort: move |s| sort.set(s),
                                onselect: move |s| chosen.set(s), onactivate: open_file,
                                menu: file_menu.clone(), onpick: on_file }
                    }
                    Text { dim: true, "{chosen().len()} of {shown.len()} chosen." }
                }
                Card { title: "Photos", class: "gallery-wide",
                    TileGrid { label: "Photos", tiles: photo_tiles, size: 88.0, fill: true, labels: false,
                               selection: picked_photos(), opens: true,
                               onselect: move |s| picked_photos.set(s),
                               onopen: move |(k, spot): (String, Option<Spot>)| {
                                   let i = k.trim_start_matches("photo-").parse().ok();
                                   opened_from.set(i.zip(spot));
                                   viewing.set(i);
                               } }
                    Stack { axis: Axis::Horizontal, align: Align::Center,
                        Text { dim: true, "Tap one to see it whole." }
                        Spacer {}
                        Button { onpress: move |_| { opened_from.set(None); viewing.set(Some(0)); }, "View Photos…" }
                    }
                }
                Card { title: "Tray",
                    TileGrid { label: "Tray", tiles: tray_tiles, size: 96.0, selection: tray_chosen(),
                               onselect: move |s| tray_chosen.set(s),
                               onaction: move |k: String| said.set(format!("Placed {k}.")) }
                    Text { dim: true, "{tray_chosen().len()} chosen." }
                }
                Card { title: "Scrolling",
                    Scrolled {}
                }
                Card { title: "Overlays",
                    Stack { axis: Axis::Horizontal, wrap: true,
                        Button { onpress: move |_| {
                            unit.open_dialog(
                                Dialog::new("Add Link").message("The address the text links to.")
                                    .field("", "https://").buttons("Add", "Cancel"),
                                move |a| said.set(format!("The dialog answered {a:?}.")),
                            );
                        }, "Prompt…" }
                        Button { onpress: move |_| {
                            unit.open_dialog(
                                Dialog::new("Delete the draft?").message("This cannot be undone.")
                                    .buttons("Delete", "Cancel").destructive(),
                                move |a| said.set(format!("The alert answered {a:?}.")),
                            );
                        }, "Confirm…" }
                        Button { onpress: move |_| alert.set(true), "Alert…" }
                        Button { onpress: move |_| {
                            unit.open_actions(
                                ActionSheet::new(vec![
                                    SheetAction::new(1, "Share").icon(paths::SHARE),
                                    SheetAction::new(2, "Duplicate"),
                                    SheetAction::new(3, "Delete").icon(paths::TRASH).destructive(),
                                ]).title("The entry").message("What to do with it."),
                                move |a| said.set(format!("Action {a:?} chosen.")),
                            );
                        }, "Actions…" }
                        Button { onpress: move |_| modal.set(true), "Modal…" }
                        Button { onpress: move |_| sheet.set(true), "Sheet…" }
                        Button { onpress: move |_| mounted.set(true), "Mounted sheet…" }
                        Button { onpress: move |_| {
                            unit.toast_with(Toast::new("Saved.").tone(Tone::Success).action("Undo"),
                                move || said.set("Undone.".into()));
                        }, "Toast" }
                        Button { onpress: move |_| {
                            unit.toast_with(Toast::new("Moved.").action("Undo").lasts(std::time::Duration::from_secs(2)),
                                move || said.set("Move undone.".into()));
                        }, "Brief toast" }
                    }
                    Stack { axis: Axis::Horizontal, wrap: true,
                        Badge { "3" }
                        Badge { tone: Tone::Success, "Synced" }
                        Badge { tone: Tone::Warning, "Offline" }
                        Badge { tone: Tone::Danger, "Error" }
                    }
                    Callout { tone: Tone::Warning, title: "Heads up", "A callout in the page." }
                    if tip() {
                        Callout { title: "A tip", action: "Show me",
                                  onaction: move |_| said.set("Tip shown.".into()),
                                  ondismiss: move |_| tip.set(false),
                                  "One that can be acted on, or put away." }
                    }
                }
                Card { title: "Platform",
                    // Themes drawn after a platform's own controls, on any.
                    Segmented {
                        label: "Platform theme",
                        options: names[OWN_THEMES..].to_vec(),
                        selected: theme().checked_sub(OWN_THEMES),
                        onchange: move |i| theme.clone().set(OWN_THEMES + i),
                    }
                    Text { dim: true, "Who draws a context menu:" }
                    // The system's where it has one the gallery can show: on a
                    // Mac and an iPhone.
                    Segmented {
                        label: "Context menu",
                        options: vec!["Unit\u{2019}s".into(), "System\u{2019}s".into()],
                        selected: Some(if presents() == Presents::System { 1 } else { 0 }),
                        onchange: move |i| presents.clone().set(if i == 1 { Presents::System } else { Presents::Unit }),
                    }
                }
            }
        }
        Modal { open: modal(), title: "A modal", onclose: move |_| modal.set(false),
            actions: rsx! {
                Button { onpress: move |_| modal.set(false), "Cancel" }
                Button { variant: Variant::Primary, onpress: move |_| { modal.set(false); said.set("Modal done.".into()); }, "Done" }
            },
            Text { "Content of the page's own, with its own state:" }
            Checkbox { checked: spelling(), onchange: move |v| spelling.set(v), "Check spelling" }
            Select { label: "Font", choices: fonts.clone(), selected: font(), onpick: move |i| font.set(Some(i)) }
        }
        if mounted() {
            Modal { open: true, title: "Mounted", placement: Placement::Sheet, class: "gallery-mounted",
                    onclose: move |_| mounted.set(false),
                Text { "In the page only while open." }
            }
        }
        Alert { open: alert(), title: "Save changes?", message: "Your edits will be lost if you don’t save them.",
            actions: vec![AlertAction::destructive("Discard"), AlertAction::cancel("Keep editing"), AlertAction::new("Save").preferred()],
            onaction: move |i| {
                alert.set(false);
                said.set(format!("The alert's button {i} pressed."));
            },
        }
        Modal { open: sheet(), title: "A sheet", placement: Placement::Sheet,
                cancel: "Cancel", done: "Done", onclose: move |_| sheet.set(false),
                ondone: move |_| { sheet.set(false); said.set("Sheet done.".into()); },
            Switch { on: wrap(), onchange: move |v| wrap.set(v), "Wrap lines" }
            Slider { label: "Volume", value: volume(), onchange: move |v| volume.set(v) }
        }
        PhotoViewer { open: viewing().is_some(), photos: photos.clone(), index: viewing().unwrap_or(0),
                      onchange: move |i| viewing.set(Some(i)), onclose: move |_| viewing.set(None),
                      actions: rsx! {
                          Button { variant: Variant::Ghost, class: "unit-icon", label: "Share", icon: paths::SHARE,
                                   onpress: move |_| said.set(format!("Shared photo {}.", viewing().unwrap_or(0) + 1)) }
                      } }
    }
}

/// A box of forty lines, scrolled by the wheel and by its bar: what a view
/// that keeps its own scroll does with `unit::scroll`.
#[allow(non_snake_case)]
fn Scrolled() -> Element {
    const LINES: usize = 40;
    const LINE: f64 = 20.0;
    const HEIGHT: f64 = 160.0;
    let mut scroll =
        use_signal(|| unit::scroll::Scroll::new((0.0, HEIGHT), (0.0, LINES as f64 * LINE)));
    // Where a finger or a held button last was, while it drags the lines.
    let mut dragging = use_signal(|| None::<f64>);
    // The lines thrown: let go while moving, they go on, slowing, and spring
    // back from an end they pass. A press stops them.
    let unit = use_unit();
    let tracker =
        use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(unit::scroll::Tracker::default())));
    let mut glide = use_signal(|| None::<unit::scroll::Glide>);
    let gliding = use_signal(|| false);
    let s = scroll();
    let top = -s.y;
    let press = {
        let tracker = tracker.clone();
        move |e: PointerEvent| {
            let y = e.client_coordinates().y;
            glide.set(None);
            tracker.borrow_mut().reset();
            tracker.borrow_mut().push(unit::scroll::now(), y);
            dragging.set(Some(y));
        }
    };
    // The lines follow the pointer while it is held, wherever it goes.
    let drag = {
        let tracker = tracker.clone();
        move |e: PointerEvent| {
            let Some(was) = *dragging.peek() else {
                return;
            };
            if e.held_buttons().is_empty() {
                dragging.set(None);
                return;
            }
            let y = e.client_coordinates().y;
            tracker.borrow_mut().push(unit::scroll::now(), y);
            dragging.set(Some(y));
            let mut s = scroll.write();
            s.y -= y - was;
            s.clamp();
        }
    };
    let release = {
        let tracker = tracker.clone();
        move || {
            // Copies to write through: a signal is a handle.
            let (mut dragging, mut glide) = (dragging, glide);
            if dragging.peek().is_none() {
                return;
            }
            dragging.set(None);
            // The lines move against the finger.
            let vel = -tracker.borrow().velocity(unit::scroll::now());
            if vel == 0.0 {
                return;
            }
            let s = *scroll.peek();
            let (_, (min, max)) = s.range();
            glide.set(Some(unit::scroll::Glide {
                pos: s.y,
                vel,
                min,
                max,
            }));
            unit::scroll::frames(unit, gliding, move |dt| {
                let Some(mut g) = *glide.peek() else {
                    return false;
                };
                let (mut scroll, mut glide) = (scroll, glide);
                let moving = g.step(dt);
                scroll.write().y = g.pos;
                glide.set(moving.then_some(g));
                moving
            });
        }
    };
    let (drag_over, release_over, release_cancel, release_leave, release_up) = (
        drag.clone(),
        release.clone(),
        release.clone(),
        release.clone(),
        release.clone(),
    );
    let taking = if dragging().is_some() { "auto" } else { "none" };
    rsx! {
        div { class: "gallery-scrolled",
            // A finger here is the box's to scroll, not the page's.
            style: "position: relative; height: {HEIGHT}px; overflow: hidden; touch-action: none;",
            onpointerdown: press,
            onpointermove: drag,
            onpointerup: move |_| release(),
            onpointercancel: move |_| release_cancel(),
            onwheel: move |e: WheelEvent| {
                // The box's own: the page under it does not scroll too.
                e.prevent_default();
                e.stop_propagation();
                let (dx, dy) = unit::scroll::wheel_delta(e.delta(), HEIGHT);
                scroll.write().wheel(dx, dy);
            },
            div { style: "position: absolute; left: 0; right: 14px; top: {top}px;",
                for i in 1..=LINES {
                    div { key: "{i}", class: "gallery-line", style: "height: {LINE}px;", "Line {i}" }
                }
            }
            ScrollBar { axis: Axis::Vertical, scroll: s,
                label: "Lines".to_string(),
                onscroll: move |y| {
                    let mut s = scroll.write();
                    s.y = y;
                    s.clamp();
                },
            }
            // While the lines are dragged, the window's pointer is the box's:
            // a finger that leaves it goes on scrolling it.
            div {
                style: "position: fixed; left: 0; top: 0; right: 0; bottom: 0; z-index: 1000; touch-action: none; pointer-events: {taking};",
                onpointermove: drag_over,
                onpointerup: move |_| release_up(),
                onpointercancel: move |_| release_over(),
                onpointerleave: move |_| release_leave(),
            }
        }
    }
}

/// The folders the file browser has.
fn folders() -> [&'static str; 4] {
    ["Home", "Journal", "Photos", "Drafts"]
}

/// One file or folder in the file browser.
#[derive(Clone, Debug, PartialEq)]
struct File {
    name: String,
    folder: bool,
    /// Bytes.
    size: u64,
    modified: &'static str,
}

impl File {
    fn new(name: &str, size: u64, modified: &'static str) -> File {
        File {
            name: name.to_string(),
            folder: folders().contains(&name),
            size,
            modified,
        }
    }

    fn icon(&self) -> &'static str {
        match () {
            _ if self.folder => paths::LIBRARY,
            _ if self.name.ends_with(".jpg") => paths::PHOTO,
            _ => paths::DOCUMENT,
        }
    }

    fn size_text(&self) -> String {
        match self.size {
            _ if self.folder => "\u{2014}".to_string(),
            s if s >= 1_000_000 => format!("{:.1} MB", s as f64 / 1e6),
            s => format!("{} KB", s.div_ceil(1000)),
        }
    }

    fn tile(&self) -> Tile {
        let tile = Tile::new(self.name.clone(), self.name.clone()).icon(self.icon());
        if self.folder {
            tile
        } else {
            tile.detail(self.size_text())
        }
    }

    fn row(&self) -> TableRow {
        TableRow::new(
            self.name.clone(),
            vec![
                self.name.clone(),
                self.size_text(),
                self.modified.to_string(),
            ],
        )
        .icon(self.icon())
    }
}

/// What is in `folder` whose name has `query` in it, sorted by `sort`.
fn listing(folder: &str, query: &str, sort: Sort) -> Vec<File> {
    let mut files = match folder {
        "Home" => vec![
            File::new("Journal", 0, "2026-11-09"),
            File::new("Photos", 0, "2026-10-30"),
            File::new("Drafts", 0, "2026-08-14"),
            File::new("Reading list.md", 2_400, "2026-07-02"),
        ],
        "Journal" => vec![
            File::new("Notes.md", 12_300, "2026-11-09"),
            File::new("Harbour.md", 48_900, "2026-11-04"),
            File::new("Low tide.md", 6_100, "2026-10-21"),
            File::new("Boats.jpg", 2_310_000, "2026-10-21"),
            File::new("Letters.md", 31_000, "2026-09-12"),
            File::new("Plans.md", 3_800, "2026-06-01"),
            File::new("Drafts", 0, "2026-08-14"),
        ],
        "Photos" => (1..=6)
            .map(|i| {
                File::new(
                    &format!("IMG_00{i}.jpg"),
                    1_800_000 + i * 90_000,
                    "2026-10-30",
                )
            })
            .collect(),
        _ => vec![],
    };
    let q = query.to_lowercase();
    files.retain(|f| f.name.to_lowercase().contains(&q));
    files.sort_by(|a, b| {
        let by = match sort.column {
            1 => a.size.cmp(&b.size),
            2 => a.modified.cmp(b.modified),
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        };
        if sort.ascending { by } else { by.reverse() }
    });
    files
}

/// The photos: a sky, a hill and a sun drawn in SVG at a few times of day,
/// in the page itself, so the gallery needs no files and no network.
fn photos() -> Vec<Photo> {
    const DAYS: [(&str, &str, &str, &str, &str); 6] = [
        (
            "Dawn over the harbour",
            "#f6c6a8",
            "#fbe7d3",
            "#3b5b6b",
            "#ffd27a",
        ),
        (
            "Noon on the hill",
            "#7ec3f0",
            "#d8eefc",
            "#4d8a4a",
            "#fff6b0",
        ),
        (
            "A grey afternoon",
            "#9aa5ad",
            "#d3d8dc",
            "#5d6b62",
            "#eef0f2",
        ),
        (
            "Sunset from the pier",
            "#f08a5d",
            "#f9c784",
            "#3d3a5c",
            "#ffdd8a",
        ),
        (
            "Dusk, the lights coming on",
            "#3b3f75",
            "#8a6fa8",
            "#1f2a3a",
            "#f3c97a",
        ),
        (
            "Night, the moon up",
            "#0d1b2a",
            "#1b263b",
            "#0b1320",
            "#e0e1dd",
        ),
    ];
    DAYS.iter()
        .map(|(alt, top, bottom, hill, sun)| {
            let svg = format!(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 400 300'>\
                 <defs><linearGradient id='s' x1='0' y1='0' x2='0' y2='1'>\
                 <stop offset='0' stop-color='{top}'/><stop offset='1' stop-color='{bottom}'/>\
                 </linearGradient></defs>\
                 <rect width='400' height='300' fill='url(#s)'/>\
                 <circle cx='290' cy='110' r='34' fill='{sun}'/>\
                 <path d='M0 230 Q110 160 220 215 T400 200 V300 H0Z' fill='{hill}'/></svg>"
            );
            let src = format!("data:image/svg+xml,{}", percent(&svg));
            Photo::new(src, *alt).caption(*alt).size(400.0, 300.0)
        })
        .collect()
}

/// `text` with what a URL cannot hold as it is written out as `%XX`.
fn percent(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for c in text.chars() {
        match c {
            '<' | '>' | '#' | '%' | '"' | '{' | '}' | ' ' => {
                out.push_str(&format!("%{:02X}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

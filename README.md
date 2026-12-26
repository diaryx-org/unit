# unit

Components for [Dioxus](https://dioxuslabs.com) that work the same on the web
and on dioxus-native (Blitz), on a desktop and on a phone, and that assistive
tech reads on each. It needs only `dioxus`, no renderer and no JavaScript.
Every component, working, is at <https://diaryx-org.github.io/unit/>: the
gallery built for the web from main. The same page as Blitz draws it, in a
canvas (through WebGL 2), is at <https://diaryx-org.github.io/unit/blitz/>:
what a window shows, with what only Blitz draws, as glass bending the page
at its rim. Its one face is Inter (`LICENSE-INTER`), since a browser lists no
system fonts. Add `?page=kit` to either for the kit, a list of components and
a page for each in Liquid Glass, after the gallery of
[UiUi](https://github.com/ktiays/UiUi), whose material and measurements unit's
glass takes (MIT).

```sh
cargo test --workspace                   # the library, and every component laid out by Blitz
cargo run -p unit-gallery                # every component, in a window drawn by Blitz
UNIT_PAGE=kit cargo run -p unit-gallery  # the kit: Liquid Glass, a page to a component (kit/alert starts at one)
dx serve -p unit-gallery --platform web --no-default-features --features web
gallery/web/build.sh                     # the gallery as a static site, as Pages publishes it
UNIT_APPEARANCE=dark UNIT_DENSITY=touch cargo run -p unit-gallery
cargo run -p unit-gallery --example shot -- out.png .gallery-scene   # the gallery into a PNG, with no window
corgi test --workspace                   # the tests, where corgi is installed: its store is shared with diaryx
```

The library is at the root, the gallery in `gallery/`, and the system's menus
and window host in `native/`. `UNIT_THEME=platform UNIT_PRESENTS=system` starts the gallery's
window as the machine's own. It began in
diaryx-org/leaf, as `crates/unit`, and grew out of leaf's `leaf-dioxus-ui`.
A consumer takes it by git:

```toml
unit = { git = "https://github.com/diaryx-org/unit", branch = "main" }
```

## What is in it

| | |
|---|---|
| Buttons | `Button` (default, primary, ghost, danger), `ToggleButton`, each with an `icon`; `Pressable`, a page's own row or tile that Tab reaches and Return and Space press; `FileButton`, the system's file picker (an `accept`, `multiple`, a `directory`), a browser's or, on Blitz, the platform's |
| Icons | `Icon`: a path on a 24-unit grid stroked in `currentColor`, the text's or an `Ink` of the theme's; `icon::paths` |
| Choices | `Checkbox`, `Switch`, `RadioGroup`, `Segmented`, `Slider`, `Chips` (each with a colour's dot and a count, if it has them; or `single`, a radio group drawn as pills) |
| Text | `TextField` (text, search, email, URL, password, number; with an `action` at its end, pressed by Return too; a password `revealable` by an eye, and drawn as bullets on Blitz too), `TextArea`, `CodeField` (a one-time code: a cell for each digit, one field to assistive tech, a whole code pasted or filled in at once) |
| Menus | `MenuButton`, `Select`, `ContextMenu` (the secondary button, or a finger held); items with shortcuts, ticks, icons, separators, submenus, and destructive ones; a `palette`, a few items side by side in one row (Copy, Share, Delete; or Reflow, Pages, Source, ticked where they stand), which keeps a long menu short |
| Lists | `Section` (rows under a caption), `Row` (icon, title, subtitle, a note under it, value, a chevron or a tick, a control at the right, set in by a `depth`) |
| Navigation | `Tabs`, `ListBox` (arrows, Home, End, typeahead), `Disclosure`, `NavStack` (a phone's places one over another: the page gives the whole stack, and going in and back slide, back over any number at once; a finger from the left edge takes the top one away; `use_front` tells what is in a place whether it is the one in front), `NavBar` (back, forward, a title to press), `TabBar` (with a button of its own at the end), `Tree` and `TreeRow` |
| Collections | `TileGrid` (a folder's icons, a library of photos: tiles of a fixed size or stretched to `fill` the row, with or without `labels`, under `section` headings, some not to be chosen, each with a button of its own) and `Table` (rows under column titles that sort), each choosing as a file browser does into a `Selection` the page keeps: a press alone, ⌘ or Ctrl to add, Shift for a range, the arrows, ⌘A, Space, Return or a double click to open, a letter to jump, a menu on the selection; on a phone a tap opens, or puts in and out while it `toggles` |
| Browsing | `Breadcrumbs` (the folders down to where the page is), `SearchField` (a magnifier, and a button and Escape to empty it), `EmptyState` (nothing here, and what to do), `PhotoViewer` (one photo over the window, by the arrows, its buttons or a swipe; zoomed as a phone's Photos zooms, by a pinch, a double tap or the wheel with ⌘ or Ctrl, on `unit::zoom`'s model) |
| Overlays | `Unit::open_dialog` (alerts, confirmations, a prompt), `Unit::open_actions` (an action sheet), `Alert` (as many buttons as it has answers), `Modal` and its `Sheet` placement (a sheet along the bottom on a phone held upright, with Cancel and Done and dragged down to close, and a card in the middle of a wider window; `BottomSheet` for a sheet everywhere), `Unit::toast` (until dismissed, or for as long as it `lasts`) |
| Gestures | `LongPress` and `use_hold`: a finger held still, timed by the host's sleep (`Unit::set_timer`) |
| Frame | `Frame`: a `Sidebar` beside the page where the window has room for one and a `Dock` (or a `TabBar`) along the bottom where it has not, a bar along the top, a short `Toolbar` over the keyboard, and the page under them, clear of the bars, the safe area and the keyboard. Flat bars under a pointer, the theme's under a finger. `SidebarButton`, `DockItem`, `DockButton`, `Toolbar` and `ToolGap`; `use_room` for a page that draws itself |
| Layout | `Stack`, `Spacer`, `Card`, `Glass` (a pane the page shows through, frosted, iOS 26's material where Blitz draws that, and its rim bending what is under it; a `clear` one for over a picture; one that `lights` is lit while it is pressed) and `GlassGroup` (panes that flow into one another as they near, there too), `Divider`, `Field` (a form's row), `Heading`, `Text`, `Badge`, `Progress`, `Callout` |
| Theme | `Theme`: a light and a dark `Palette`, a pointer's and a finger's `Metrics` (corners among them), a `Shape` (edges, pills, shadows, how a menu's rows sit, what glass does to the page under it), and a text and a heading font, written as CSS custom properties; `Appearance`, `Density` (the device's own unless given: a finger's sizes where a finger points) and `Accent` on the root. Four are unit's own: `Theme::default()` (Unit), `Theme::soft()` (Diaryx's: warm, round, faces by fill, on a spring), `Theme::sharp()` (square and ruled) and `Theme::glass()` (unit's own with what floats made of glass: menus, dialogs, sheets and toasts frosted panes the page shows through, the bars panes that float over it, and what appears pouring out on a spring measured from a phone's own menus; `with_glass()` gives any theme the same floats and bars); the gallery switches between them, and `?theme=soft` opens it in one. Three more are drawn after a platform's own controls, on any platform: `Theme::macos()`, `Theme::ios()` (after [UiUi](https://github.com/ktiays/UiUi)'s record of iOS 26) and `Theme::adwaita()` (libadwaita's). A theme's `Motion` times its changes: a switch's knob sliding, a hover easing, a menu, dialog, sheet or toast growing in and fading out; where floats are glass, what marks the choice in a `Switch`, `Slider`, `Segmented` or `TabBar` lifts into a lens as it is pressed, which bends what it passes over, is dragged, and settles on springs; `MotionSetting` on the root keeps a page still where the system or the host asks, and a terminal's cells never move |

Its component list and its theme of tokens take after
[Libero](https://github.com/tdymel/libero)'s; how it is built does not.

## Using it

```rust
use dioxus::prelude::*;
use unit::prelude::*;

fn App() -> Element {
    let mut wrap = use_signal(|| false);
    rsx! {
        UnitRoot {
            Switch { on: wrap(), onchange: move |v| wrap.set(v), "Wrap lines" }
            Button { variant: Variant::Primary, onpress: move |_| {}, "Save" }
        }
    }
}
```

`UnitRoot` puts the theme's stylesheet in the page, keeps the page's focus,
and draws the overlay that menus, dialogs and toasts appear in. A page
rendered on a server can pass `stylesheet: false` and serve
`Unit::stylesheet(&theme)` as a file of its own, which a browser caches. A
browser needs nothing more; a window drawn by Blitz needs what the host
checklist below says. A host that reads keys itself, as
an editor reading them from winit does, passes `keys: Keys::Host`, calls
`Unit::key` and `Unit::text` before it uses a key, and gives keys to the
renderer while `Unit::typing()`. A toolbar over the host's editor gives
its buttons `refuses_keys: true`: pressed, they leave the keys with the
editor, as a Mac's toolbar buttons do. unit's styles set `box-sizing` on its
own elements only, so the host's under `UnitRoot` keep the box model they
chose.

### Looking like the platform

A page that asks for no theme has `Look::platform()`: a theme, an accent and
a choice of menus for the machine it is on, a browser's machine included.
macOS's, iOS's (glass, on a phone), or on Linux GNOME's, and unit's own
anywhere else. A root given a `theme` has that theme's accent and unit's menus
unless told otherwise. A page rendered on a server is on the server's machine
and not its reader's: give its root a theme.

Three things are asked apart, since an iPad is iOS, touched, and as wide as a
desktop's window (`unit::window`): `Platform::detected()` chooses the look,
`Density::detected()` the sizes, and `Window::layout()`, by the room there is,
a sidebar or a dock. On a desktop the environment stands in for a device, for
any app on unit:

```sh
UNIT_PLATFORM=ios UNIT_SAFE=59,0,34,0 cargo run -p unit-gallery --example framed   # and UNIT_KEYBOARD=336, UNIT_DENSITY=regular
```

The theme is a resemblance, drawn by unit. `presents: Presents::System` asks
for the real thing where there is one: a `ContextMenu`, and the menu of a
collection's tiles or rows, is then shown by the system. That needs a host that has given unit
something to show it with (`Unit::set_presenter`); `native/` (`unit-native`)
is that for a Mac's `NSMenu` and, from iOS 17.4, an iPhone's `UIMenu`, and
its docs say what those leave out. Everywhere else unit draws the menu, as it
does every other overlay. `ContextMenu { presents: Presents::Unit }` keeps one
menu unit's.

```toml
unit-native = { git = "https://github.com/diaryx-org/unit", branch = "main" }
```

`accent: Accent::System` on the root takes the accent from the system where
unit can read one, and the theme's anywhere else. On a Mac, with the `apple`
feature, that is the accent and highlight chosen in System Settings, and the
focus ring drawn from them, followed when the user changes them:

```toml
unit = { git = "https://github.com/diaryx-org/unit", branch = "main", features = ["apple"] }
```

### What a host tells unit

A browser tells unit what it needs. Blitz passes on none of it, so a host
drawing with Blitz (dioxus-native, an app of its own) tells unit itself, on
**every** platform it runs on. `unit-native` is that host. An app launched by
dioxus-native mounts it first under its root, and gives unit nothing else but
its clipboard:

```rust
rsx! { UnitRoot { unit_native::Host {} /* the page */ } }
```

An app with an event loop of its own calls `unit_native::equip` for each page,
and `unit_native::measure(&window).tell(unit)` when its window changes and
when `unit_native::watch` says the keyboard has moved. An app that reads the
window's facts itself, above its root, has them as a signal from
`unit_native::use_measured`. What unit cannot read (on Android, whose winit says
only how large the window is) the app gives once, before its first page, with
`unit_native::supply`. What is told:

| Call | When | Without it |
|---|---|---|
| `Unit::set_viewport(w, h)` | at start, and whenever the window is resized or its scale changes: winit's `SurfaceResized` and `ScaleFactorChanged`, in logical pixels | menus are not kept inside the window; `PhotoViewer` fits its photo and does not zoom or slide; `Sheet` cannot tell a phone from a desktop, and goes by density |
| `Unit::set_timer(sleep)` | at start: the host runtime's sleep | a long press fires only when the finger lifts; `PhotoViewer`'s flings, springs and slides jump to where they end |
| `Unit::set_frames(next)` | at start, where the host knows its window's frames: with Blitz from diaryx-org's `leaf`, `blitz_traits::shell::next_frame` on the `Arc<dyn ShellProvider>` in the page's context | what unit moves itself (the lens, `PhotoViewer`, a drawer's spring) steps on the sleep, every 16 ms at best and not with the display |
| `Unit::set_insets(safe)` | on a phone, at start and whenever the safe area changes | sheets, bars, dialogs, toasts and the photo viewer run under the status bar and the home indicator |
| `Unit::set_keyboard(h)` | on a phone, as the soft keyboard rises and falls | a sheet and a toast are covered by the keyboard |
| `Unit::set_presenter(unit_native::presenter(&window))` | at start, on a Mac and an iPhone, for a page that asks for `Presents::System` | the page's context menus are unit's |
| `Unit::set_system_dark(dark)` | at start, and as the system changes, where the page's appearance is the system's | on iOS, which winit does not ask, the page is light; elsewhere the styles follow the colour scheme Blitz is given, but what is coloured from Rust (`Unit::ink`, `Unit::dark`) is light |
| `Unit::set_system_still(still)` | likewise, for less motion | Blitz moves whatever the system asks |

A page reads the window back with `Unit::window()`.

## Why it is built the way it is

A component library for a browser leans on things Blitz does not have:

| A browser's library | Under Blitz | Here |
|---|---|---|
| closes a menu through `document::eval` | `eval` is a no-op | a backdrop takes the press outside; keys reach the page's handler first |
| moves DOM focus with `set_focus` from a task | a panic: Blitz holds its document borrowed | the page keeps its own focus, set by a press and by Tab |
| lets the renderer press a focused button on Return | Blitz does not | the page does where the renderer does not |
| acts on mouse events | a finger sends pointer and touch events only | pointer events and `click` |
| makes a menu when it opens, inside its button | Blitz does not lay out an absolutely positioned element a later frame inserts | one overlay at the root, mounted from the first frame |
| measures an element to place a popup or read a slider | measuring needs the borrowed DOM | geometry computed from known sizes; a slider's track cut into stops |

Accessibility is ARIA on real elements: `<button>` where it can be, and
`role`, `aria-checked`, `aria-pressed`, `aria-selected`, `aria-expanded`,
`aria-valuenow`, `aria-modal`, `aria-label`, `aria-labelledby`. A browser
reads them as it reads any page; Blitz builds its AccessKit tree from the
same attributes, for VoiceOver, TalkBack and UI automation.

## The audit

`gallery/tests/audit.rs` checks everything the gallery draws, and each overlay
open, light and dark, at a pointer's density and a finger's, down to a 320-point
phone, and with labels far longer than the gallery's. It reads what Blitz
computed and laid out, and the tree assistive tech reads: each control's name
and state, the size of its target, text and edge contrast, whether Tab reaches
it and shows a ring, whether anything runs off the page, and whether an overlay
opens on screen.

A cell is one check of one thing in one mode. `gallery/audit.baseline` lists
the cells known to fail, and it only shrinks: a cell that newly fails is a red
build, and one that newly passes is a red build until `UNIT_AUDIT=tighten`
takes it off the list. So improving unit is a climb: pick a failing cell, fix
it, tighten, commit. A check and a fix never share a commit, so a climb cannot
pass by easing its own test. How a component looks is not scored; that is a
person's to judge.

```sh
corgi test -p unit-gallery --test audit --force                     # the score and each failure, in target/audit.txt
UNIT_AUDIT=tighten corgi test -p unit-gallery --test audit --force  # take fixed cells off the list
```

## Blitz

The gallery builds Blitz from diaryx-org's fork, its `leaf` branch, which
carries what the gallery's tests found Blitz needed (diaryx-org/blitz#1):

- **ARIA's states.** Blitz read roles but not states: a checkbox's tick, a
  toggle's pressed state, a slider's value, a dialog's modality.
- **A node removed under `display: none`** stayed in its layout parent's
  children, and showing the parent again laid out a freed node: the "layout
  child … is not in the slab" panic.
- **A press** focused only text fields, so keys never reached a pressed list
  or tab row; and a click went to whatever the release landed on, so a press
  that closed a menu also clicked what lay under it.

and blitz-shell carrying out assistive tech's click, so VoiceOver and an
agent's `AXPress` press a control in the gallery's window.

## Licence

unit is MIT or Apache-2.0, at your choice (`LICENSE-MIT`, `LICENSE-APACHE`).
Its icon paths (`icon::paths`) are [Lucide](https://lucide.dev)'s, under the
ISC licence in `LICENSE-LUCIDE`.

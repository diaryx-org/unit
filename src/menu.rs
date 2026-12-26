//! A menu, as data and as a state machine: what it holds ([`Entry`]), where
//! each of its open levels stands, which item is highlighted, and what a key
//! or the pointer does to it. Nothing here draws; `layer.rs` does, from this.
//!
//! Every geometry is computed rather than measured: a menu's levels are
//! absolutely positioned boxes in the page's overlay, and a submenu has to
//! know where its parent's item is. Measuring the parent after layout would
//! need the DOM, which a page on dioxus-native can only read from a task
//! while Blitz holds it borrowed. So an item is [`Sizes::item`] tall, a
//! separator [`Sizes::separator`], and a level's width is estimated from its
//! longest label.

use dioxus::html::{Key, Modifiers};

/// A menu's sizes, in CSS pixels — the stylesheet's `.unit-item`,
/// `.unit-sep` and `.unit-menu`, for each density.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    /// An item's height.
    pub item: f64,
    pub separator: f64,
    /// A level's padding, top and bottom.
    pub pad: f64,
    /// A lowercase letter of the menus' face, for estimating width: a
    /// label's is its letters' ([`Sizes::text`]), each so many of these.
    pub char: f64,
    /// Whether every character of the face is that wide: a terminal's.
    pub mono: bool,
    pub min_width: f64,
    /// How far a level is kept off the viewport's edges.
    pub margin: f64,
    /// How far a submenu overlaps its parent, as the system's do.
    pub overlap: f64,
    /// A palette's height: a row of items side by side, each an icon over
    /// a short label ([`Entry::Palette`]). A palette of words alone, with no
    /// icons, is an item's height.
    pub palette: f64,
    /// A palette's narrowest cell.
    pub cell: f64,
    /// The widest a level is drawn, however long its rows: a label longer
    /// is cut short. A level is never wider than the page less its margins
    /// either.
    pub max_width: f64,
    /// What a row holds beside its label: the tick's column on the left,
    /// the room for a shortcut or a submenu's arrow on the right, and the
    /// row's own margins.
    pub gutters: f64,
    /// The share of the page's room for a menu (its height, less what is
    /// kept clear and the margins) that a level may take: one with more
    /// rows is that tall and scrolls. 1 for the whole of it.
    pub tall: f64,
}

impl Sizes {
    pub const REGULAR: Sizes = Sizes {
        item: 24.0,
        separator: 9.0,
        pad: 5.0,
        // 13px: as a finger's, of a smaller face.
        char: 7.5,
        mono: false,
        min_width: 160.0,
        margin: 4.0,
        overlap: 4.0,
        palette: 44.0,
        cell: 52.0,
        max_width: 380.0,
        gutters: 44.0,
        tall: 1.0,
    };

    /// For a finger: rows tall enough to tap, in a menu that stays small on
    /// a phone, as the system's do: as wide as its longest row and no wider
    /// than four of a palette's cells, so well inside a phone's width, and
    /// no taller than half the room, scrolling under the finger past that.
    pub const TOUCH: Sizes = Sizes {
        item: 44.0,
        separator: 13.0,
        pad: 6.0,
        // 17px: a round lowercase letter of a wide sans (Inter's o is 10).
        char: 10.0,
        mono: false,
        min_width: 180.0,
        margin: 8.0,
        overlap: 4.0,
        palette: 64.0,
        cell: 64.0,
        max_width: 280.0,
        // The row's margins (12), the tick's column (28), the room before
        // a shortcut or an arrow (18), the row's own padding (8), and the
        // level's edge (2).
        gutters: 68.0,
        tall: 0.5,
    };

    /// For a terminal's cells: an item and a separator a row each, and a
    /// row above and below the items, where the border is drawn — `pad` is
    /// the stylesheet's 23px padding and the 1px border together, so a level
    /// is exactly as tall as its rows. `char` is a 16px monospace face's
    /// advance. A level keeps to the grid: no margin off the edges, and a
    /// submenu overlapping its parent by one cell, so they share a border.
    pub const CELL: Sizes = Sizes {
        item: 24.0,
        separator: 24.0,
        pad: 24.0,
        char: 9.7,
        mono: true,
        min_width: 160.0,
        margin: 0.0,
        overlap: 9.7,
        // A row: the labels side by side, no icons.
        palette: 24.0,
        cell: 48.0,
        max_width: 380.0,
        gutters: 44.0,
        tall: 1.0,
    };
}

impl Sizes {
    /// How wide `text` is drawn, about, and if anything a little more: a
    /// label cut short is worse than a menu a few pixels wide. Its letters
    /// are counted by their kind, in lowercase letters of the face
    /// ([`Sizes::char`]): an `i` half of one, a capital one and a third, a
    /// digit a little over one, an `m` one and a half, an ellipsis one and three fifths, and anything
    /// outside Latin (an ideograph, an emoji) two. A terminal's are all one.
    pub fn text(&self, text: &str) -> f64 {
        if self.mono {
            return text.chars().count() as f64 * self.char;
        }
        let letters: f64 = text
            .chars()
            .map(|c| match c {
                'i' | 'j' | 'l' | 'I' | '.' | ',' | ':' | ';' | '!' | '|' | '\'' | ' ' => 0.5,
                't' | 'f' | 'r' | '(' | ')' | '[' | ']' | '-' | '/' | '"' => 0.7,
                'm' | 'w' => 1.55,
                'M' | 'W' | '@' | '%' => 1.75,
                '…' | '—' | '⌘' | '⇧' | '⌥' | '⌃' => 1.6,
                c if c.is_ascii_uppercase() => 1.3,
                c if c.is_ascii_digit() => 1.05,
                c if c.is_ascii() => 1.0,
                // An accented Latin letter is a letter.
                c if (c as u32) < 0x250 => {
                    if c.is_uppercase() {
                        1.3
                    } else {
                        1.0
                    }
                }
                _ => 2.0,
            })
            .sum();
        letters * self.char
    }
}

/// A box in the window, in CSS pixels: left, top, width, height.
pub type Rect = (f64, f64, f64, f64);

/// An item's icon, or its dot, and the gap after it: `.unit-item .unit-svg`.
const ICON: f64 = 22.0;

/// One thing a menu shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Item(Item),
    Separator,
    /// A heading over the entries after it: what a menu is about ("The
    /// entry"), or a group's name. It is not chosen, and the arrows pass it.
    Header(String),
    /// A label that opens another menu beside it.
    Submenu {
        label: String,
        entries: Vec<Entry>,
        enabled: bool,
    },
    /// Items side by side in one row, each an icon over a short label: the
    /// few things done most, at the top of a long menu (Copy, Share,
    /// Duplicate, Delete), or a choice of a few, ticked where it stands
    /// (Reflow, Pages, Source) instead of a submenu of them. One entry for
    /// the arrows up and down; left and right go along it.
    Palette(Vec<Item>),
}

/// An item that does something when chosen: its `id` is what the menu's
/// pick handler is given.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: usize,
    pub label: String,
    /// The key that does the same, shown at the right: `⌘B`.
    pub shortcut: Option<String>,
    pub checked: bool,
    /// Whether it is ticked or not, rather than an action: read out as a
    /// checkbox. Set by [`Item::checked`].
    pub checkable: bool,
    pub enabled: bool,
    /// An icon before the label: a path for [`crate::Icon`].
    pub icon: Option<&'static str>,
    /// Destroys something: drawn in the danger colour.
    pub destructive: bool,
    /// A dot of colour in the icon's place, a CSS colour: the circle or
    /// the space the item names. A mark only, read out as nothing.
    pub dot: Option<String>,
}

impl Item {
    pub fn new(id: usize, label: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            shortcut: None,
            checked: false,
            checkable: false,
            enabled: true,
            icon: None,
            destructive: false,
            dot: None,
        }
    }

    /// A dot of `colour`, any CSS colour, where an icon would be: the
    /// colour of what the item names.
    pub fn dot(mut self, colour: impl Into<String>) -> Self {
        self.dot = Some(colour.into());
        self
    }

    /// Whether it has a mark before its label: an icon, or a dot.
    pub fn marked(&self) -> bool {
        self.icon.is_some() || self.dot.is_some()
    }

    pub fn icon(mut self, d: &'static str) -> Self {
        self.icon = Some(d);
        self
    }

    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn shortcut(mut self, s: impl Into<String>) -> Self {
        let s = s.into();
        self.shortcut = (!s.is_empty()).then_some(s);
        self
    }

    pub fn checked(mut self, yes: bool) -> Self {
        self.checked = yes;
        self.checkable = true;
        self
    }

    pub fn enabled(mut self, yes: bool) -> Self {
        self.enabled = yes;
        self
    }
}

impl From<Item> for Entry {
    fn from(i: Item) -> Self {
        Entry::Item(i)
    }
}

impl Entry {
    /// A heading over the entries after it.
    pub fn header(label: impl Into<String>) -> Self {
        Entry::Header(label.into())
    }

    /// A submenu of `entries`, enabled while any of them is.
    pub fn submenu(label: impl Into<String>, entries: Vec<Entry>) -> Self {
        let enabled = entries.iter().any(Entry::enabled);
        Entry::Submenu {
            label: label.into(),
            entries,
            enabled,
        }
    }

    /// A row of `items` side by side ([`Entry::Palette`]).
    pub fn palette(items: Vec<Item>) -> Self {
        Entry::Palette(items)
    }

    pub fn enabled(&self) -> bool {
        match self {
            Entry::Item(i) => i.enabled,
            Entry::Separator | Entry::Header(_) => false,
            Entry::Submenu { enabled, .. } => *enabled,
            Entry::Palette(items) => items.iter().any(|i| i.enabled),
        }
    }

    fn height(&self, z: Sizes) -> f64 {
        match self {
            Entry::Separator => z.separator,
            // Words alone, a choice of a few: a row's height.
            Entry::Palette(items) if items.iter().all(|i| !i.marked()) => z.item,
            Entry::Palette(_) => z.palette,
            _ => z.item,
        }
    }

    /// A row's width between its gutters; a palette's is its own
    /// ([`Entry::palette_width`]), and nothing here.
    fn width(&self, z: Sizes) -> f64 {
        match self {
            Entry::Item(i) => {
                (if i.marked() { ICON } else { 0.0 })
                    + z.text(&i.label)
                    + i.shortcut.as_deref().map_or(0.0, |s| z.text(s) + 24.0)
            }
            Entry::Separator | Entry::Palette(_) => 0.0,
            Entry::Header(label) => z.text(label),
            Entry::Submenu { label, .. } => z.text(label) + 16.0,
        }
    }

    /// The width of a level that holds this palette with every cell's label
    /// whole: the cells share the row equally, so each is as wide as the
    /// widest label, in the palette's smaller face with room either side of
    /// it, or its narrowest; then the gaps between them, the row's margins
    /// and the level's edge. `None` for any other entry.
    fn palette_width(&self, z: Sizes) -> Option<f64> {
        let Entry::Palette(items) = self else {
            return None;
        };
        let plain = items.iter().all(|i| !i.marked());
        // Words alone are in the menu's face; under an icon, a smaller one.
        let face = if plain || z.mono { 1.0 } else { 0.8 };
        let widest = items
            .iter()
            .map(|i| (z.text(&i.label) * face + 2.0 * CELL_PAD + 2.0).max(z.cell))
            .fold(0.0, f64::max);
        let n = items.len() as f64;
        Some(widest * n + 2.0 * (n - 1.0).max(0.0) + 14.0)
    }
}

/// The room either side of a palette cell's label: `.unit-cell-label`.
const CELL_PAD: f64 = 6.0;

/// One open level of a menu: its entries, its box, and its highlighted
/// item.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub entries: Vec<Entry>,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    /// The height it is drawn at where its entries are taller than the room
    /// the page has for it: it scrolls inside that. `None` where they fit.
    pub clip: Option<f64>,
    pub hot: Option<usize>,
    /// Which of a palette's items is highlighted, where [`Level::hot`] is
    /// a palette.
    pub cell: usize,
    pub sizes: Sizes,
    /// Which opening this is, of every level any menu has opened: the box
    /// its rows scroll in is drawn anew for each (`layer.rs`), so a level
    /// opens at its first row however far the last one was scrolled.
    pub opening: u64,
    /// How far its rows are scrolled up: within [`Level::reach`], or past
    /// either end by a rubber band's give while a finger pulls it there.
    pub scroll: f64,
    /// What it opened out of, in the window: the control that opened the
    /// menu, the point a context menu was asked for at, or for a submenu
    /// its row in the level before. A theme whose menus pour draws the
    /// level leaving that box and going back into it (`layer.rs`).
    pub source: Option<Rect>,
    /// The corners of the control it opened out of, where it was one: a
    /// button's, a pill's. With them the layer draws that control's shape
    /// in glass while the level pours, for the level to part from and
    /// come back to. `None` out of a point or a row.
    pub round: Option<f64>,
    /// Whether it stands over the level that opened it, a submenu the page
    /// has no room for beside its parent, rather than beside it.
    pub over: bool,
    /// The row a level standing over its parent begins with, before its
    /// entries: the label of the row that opened it, which it covers, and
    /// the way back to the parent. It is a row tall, and no entry: the
    /// arrows pass it, Left and Escape do what pressing it does.
    pub back: Option<String>,
}

/// A finger further than this from where it came down on a menu, in CSS
/// pixels, is scrolling it and chooses nothing.
pub const SLOP: f64 = 10.0;

/// A finger down on a level: where it came down and how far the level was
/// scrolled then, whether it has gone far enough to scroll, and where it
/// has been, for the speed it lets go at.
#[derive(Clone, Debug, PartialEq)]
struct Pull {
    depth: usize,
    y: f64,
    from: f64,
    moved: bool,
    track: crate::scroll::Tracker,
}

/// The next level's [`Level::opening`].
static OPENINGS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

impl Level {
    fn new(entries: Vec<Entry>, z: Sizes) -> Self {
        let rows = (entries.iter().map(|e| e.width(z)).fold(0.0, f64::max) + z.gutters)
            .clamp(z.min_width, z.max_width.max(z.min_width));
        // A palette's cells are not cut to the widest a level of rows is: a
        // level is as wide as its palette needs, as far as the page allows
        // ([`Level::fit`]).
        let palettes = entries
            .iter()
            .filter_map(|e| e.palette_width(z))
            .fold(0.0, f64::max);
        let width = rows.max(palettes);
        Self {
            entries,
            left: 0.0,
            top: 0.0,
            width,
            clip: None,
            hot: None,
            cell: 0,
            sizes: z,
            opening: OPENINGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            scroll: 0.0,
            source: None,
            round: None,
            over: false,
            back: None,
        }
    }

    /// No wider than a page `wide` leaves inside its margins.
    fn fit(&mut self, wide: f64) {
        let room = wide - 2.0 * self.sizes.margin;
        self.width = self.width.min(room.max(self.sizes.cell));
    }

    /// How tall the level is drawn: its rows' height, or where they are
    /// more than it may show, the height it is clipped to.
    pub fn shown(&self) -> f64 {
        self.clip.unwrap_or_else(|| self.height())
    }

    /// Where entry `i` is drawn, in the window: its row, as far as the
    /// level is scrolled, and no further than the level's own box.
    fn row(&self, i: usize) -> Rect {
        let z = self.sizes;
        let reach = self.reach();
        let top = self.top + self.entry_top(i) - self.scroll.clamp(0.0, reach);
        let height = self.entries[i].height(z);
        let last = (self.top + self.shown() - height).max(self.top);
        (self.left, top.clamp(self.top, last), self.width, height)
    }

    /// How tall the box its rows are drawn in is: the level less its
    /// padding, and where it is clipped its border.
    pub fn view(&self) -> f64 {
        let pad = 2.0 * self.sizes.pad;
        match self.clip {
            Some(h) => (h - pad - 2.0).max(0.0),
            None => self.height() - pad,
        }
    }

    /// How far its rows scroll: nothing where they fit.
    pub fn reach(&self) -> f64 {
        (self.height() - 2.0 * self.sizes.pad - self.view()).max(0.0)
    }

    /// Scroll just far enough that entry `i` is in view.
    fn reveal(&mut self, i: usize) {
        let z = self.sizes;
        // The first entry brings what is before it, the way back, with it.
        let lead = if i == 0 { self.lead() } else { 0.0 };
        let top = self.entry_top(i) - z.pad - lead;
        let bottom = top + lead + self.entries[i].height(z);
        let s = self.scroll.clamp(0.0, self.reach());
        self.scroll = s.max(bottom - self.view()).min(top);
    }

    /// Stand the level between `top` and `bottom`, the page's room for a
    /// menu, with its top at `at` where that fits: moved up where it would
    /// run past `bottom`, and where it is taller than its share of the room
    /// ([`Sizes::tall`]), that tall and scrolling.
    fn stand(&mut self, at: f64, top: f64, bottom: f64) {
        let z = self.sizes;
        let room = (bottom - top).max(z.item);
        // Never so short that five rows and half the next, which says there
        // are more, are not seen: with a keyboard up, half the room is
        // three rows. And never more than the room.
        let most = (room * z.tall).max(2.0 * z.pad + 5.5 * z.item).min(room);
        self.clip = (self.height() > most).then_some(most);
        self.top = at.min(bottom - self.shown()).max(top);
    }

    pub fn height(&self) -> f64 {
        let z = self.sizes;
        2.0 * z.pad + self.lead() + self.entries.iter().map(|e| e.height(z)).sum::<f64>()
    }

    /// The height of what is drawn before its entries: the way back, in a
    /// level standing over its parent.
    fn lead(&self) -> f64 {
        self.back.as_ref().map_or(0.0, |_| self.sizes.item)
    }

    /// The top of entry `i`, from the level's top.
    fn entry_top(&self, i: usize) -> f64 {
        let z = self.sizes;
        z.pad + self.lead() + self.entries[..i].iter().map(|e| e.height(z)).sum::<f64>()
    }

    /// The next entry that can be highlighted from `from`, going `down` —
    /// wrapping, as a system menu does.
    fn step(&self, from: Option<usize>, down: bool) -> Option<usize> {
        let n = self.entries.len();
        if n == 0 {
            return None;
        }
        let mut i = from;
        for _ in 0..n {
            let next = match (i, down) {
                (None, true) => 0,
                (None, false) => n - 1,
                (Some(i), true) => (i + 1) % n,
                (Some(i), false) => (i + n - 1) % n,
            };
            if self.entries[next].enabled() {
                return Some(next);
            }
            i = Some(next);
        }
        None
    }

    /// Highlight entry `i`, and where it is a palette, its first item that
    /// can be chosen at or after `cell`. Over a row, `cell` is kept: the
    /// column the arrows go on down in, into the next palette.
    fn light(&mut self, i: Option<usize>, cell: usize) {
        self.hot = i;
        self.cell = cell;
        if let Some(Entry::Palette(items)) = i.and_then(|i| self.entries.get(i)) {
            let n = items.len();
            self.cell = (0..n)
                .map(|k| (cell.min(n.saturating_sub(1)) + k) % n)
                .find(|&k| items[k].enabled)
                .unwrap_or(0);
        }
    }

    /// Move along the highlighted palette, `right` or left, past what
    /// cannot be chosen: whether there was anywhere to go.
    fn along(&mut self, right: bool) -> bool {
        let Some(Entry::Palette(items)) = self.hot.and_then(|i| self.entries.get(i)) else {
            return false;
        };
        let mut k = self.cell;
        loop {
            k = match (right, k) {
                (true, k) if k + 1 < items.len() => k + 1,
                (false, k) if k > 0 => k - 1,
                _ => return false,
            };
            if items[k].enabled {
                self.cell = k;
                return true;
            }
        }
    }
}

/// What a key or a press did to the menu.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Not the menu's: the key goes on to whoever is under it.
    Ignored,
    /// The menu changed, or the key was swallowed.
    Handled,
    /// This item was chosen; the menu closes.
    Pick(usize),
    /// The menu closes with nothing chosen.
    Close,
}

/// An open menu: its levels, the first one's and each submenu after it.
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub levels: Vec<Level>,
    /// The page's size, which no level is let past.
    viewport: (f64, f64),
    /// What is kept clear at the page's top and bottom: a phone's safe
    /// area, and its keyboard.
    clear: (f64, f64),
    /// Whether a level has scrolled since the last press: the finger that
    /// lets go then was scrolling the menu, not choosing from it.
    scrolled: bool,
    /// Whether the pointer has moved over the menu, or pressed in it, since
    /// it opened: until then a release is the end of the press that opened
    /// it — a right-click's — and picks nothing.
    pub armed: bool,
    /// The finger down on a level, if one is.
    pull: Option<Pull>,
    /// A level a finger let go of moving, or past an end: which, and how it
    /// goes on ([`Menu::glide`]).
    glide: Option<(usize, crate::scroll::Glide)>,
    /// The wheel or the trackpad over a level.
    wheel: crate::scroll::Wheel,
    /// Whether the press under way went back from a submenu standing over
    /// its parent ([`Menu::press_under`]): its release chooses nothing.
    swallow: bool,
}

impl Menu {
    /// `entries`, opened with the first level's top-left at `at`, kept in a
    /// page of `viewport`'s size: moved left, or above `at` (less `above`,
    /// the height of whatever it opened under), where it would run off.
    pub fn open(
        entries: Vec<Entry>,
        at: (f64, f64),
        above: f64,
        viewport: (f64, f64),
        sizes: Sizes,
    ) -> Self {
        Self::open_clear(entries, at, above, viewport, (0.0, 0.0), sizes)
    }

    /// [`Menu::open`], with `clear` kept free at the page's top and bottom,
    /// a phone's safe area: no level stands in it, and one with more
    /// entries than the room between holds is that tall and scrolls.
    pub fn open_clear(
        entries: Vec<Entry>,
        at: (f64, f64),
        above: f64,
        viewport: (f64, f64),
        clear: (f64, f64),
        sizes: Sizes,
    ) -> Self {
        let mut level = Level::new(entries, sizes);
        level.fit(viewport.0);
        let w = level.width;
        let margin = sizes.margin;
        let (top, bottom) = (clear.0 + margin, viewport.1 - clear.1 - margin);
        level.left = at.0.min(viewport.0 - w - margin).max(margin);
        level.stand(at.1, top, bottom);
        // No room under what it opened from, and room over it: there.
        let h = level.shown();
        if at.1 + h > bottom && at.1 - above - h > top {
            level.top = at.1 - above - h;
        }
        Self {
            levels: vec![level],
            viewport,
            clear,
            scrolled: false,
            armed: false,
            pull: None,
            glide: None,
            wheel: Default::default(),
            swallow: false,
        }
    }

    /// The menu opened out of `source`, a box in the window: the control
    /// that opened it, or a small box round the point it was asked for at
    /// ([`Level::source`]).
    pub fn out_of(mut self, source: Rect) -> Self {
        self.levels[0].source = Some(source);
        self
    }

    /// The box the menu opened out of ([`Menu::out_of`]) is a control's,
    /// its corners `round` ([`Level::round`]).
    pub fn out_of_a_control(mut self, round: f64) -> Self {
        self.levels[0].round = Some(round);
        self
    }

    /// A finger came down on level `depth`, at `y` in the window, at `now`
    /// milliseconds: it holds the level where it is.
    pub fn finger_down(&mut self, depth: usize, y: f64, now: f64) {
        self.glide = None;
        let Some(level) = self.levels.get(depth) else {
            return;
        };
        let mut track = crate::scroll::Tracker::default();
        track.push(now, y);
        self.pull = Some(Pull {
            depth,
            y,
            from: level.scroll,
            moved: false,
            track,
        });
    }

    /// The finger moved to `y`. Once it has gone further than [`SLOP`] it
    /// is scrolling: the level follows it, past either end as a phone's
    /// list stretches (one whose rows all fit stretches too, and goes
    /// nowhere), and nothing is highlighted or chosen. Whether it is.
    pub fn finger_move(&mut self, y: f64, now: f64) -> bool {
        let Some(pull) = self.pull.as_mut() else {
            return false;
        };
        pull.track.push(now, y);
        let dy = y - pull.y;
        if !pull.moved && dy.abs() <= SLOP {
            return false;
        }
        pull.moved = true;
        let (depth, raw) = (pull.depth, pull.from - dy);
        self.scrolled = true;
        let last = self.levels.len() - 1;
        if let Some(level) = self.levels.get_mut(depth) {
            level.scroll = crate::scroll::rubber(raw, 0.0, level.reach(), level.view().max(1.0));
            // The row it came down on is no longer pressed; a submenu's row
            // stays lit while its menu is open.
            if depth == last {
                level.hot = None;
            }
        }
        true
    }

    /// The finger lifted. Whether it was scrolling, and the level now goes
    /// on by itself ([`Menu::glide`]): at the finger's speed, or back from
    /// past an end.
    pub fn finger_up(&mut self, now: f64) -> bool {
        let Some(pull) = self.pull.take().filter(|p| p.moved) else {
            return false;
        };
        let Some(level) = self.levels.get(pull.depth) else {
            return false;
        };
        self.glide = Some((
            pull.depth,
            crate::scroll::Glide {
                pos: level.scroll,
                // The rows go up as the finger goes down.
                vel: -pull.track.velocity(now),
                min: 0.0,
                max: level.reach(),
            },
        ));
        true
    }

    /// Whether a finger is down on a level.
    pub fn held(&self) -> bool {
        self.pull.is_some()
    }

    /// Move the level a finger let go of on by `dt` milliseconds. Whether
    /// it is still moving.
    pub fn glide(&mut self, dt: f64) -> bool {
        let Some((depth, mut g)) = self.glide else {
            return false;
        };
        let moving = g.step(dt);
        match self.levels.get_mut(depth) {
            Some(level) => level.scroll = g.pos,
            None => {
                self.glide = None;
                return false;
            }
        }
        self.glide = moving.then_some((depth, g));
        moving
    }

    /// A wheel or a trackpad over level `depth`, by `dy` CSS pixels: its
    /// rows scroll, and fingers pull them past either end. Whether the level
    /// now goes on by itself ([`Menu::glide`]).
    pub fn wheel(&mut self, depth: usize, hand: crate::scroll::Hand, dy: f64, now: f64) -> bool {
        use crate::scroll::{Glide, Wheeled};
        let Some(level) = self.levels.get_mut(depth) else {
            return false;
        };
        let (max, view) = (level.reach(), level.view().max(1.0));
        match self
            .wheel
            .turn(hand, dy, level.scroll, (0.0, max), view, now)
        {
            Wheeled::Stay => false,
            Wheeled::To(y) => {
                self.glide = None;
                level.scroll = y;
                false
            }
            Wheeled::Go(vel) => {
                let glide = Glide {
                    pos: level.scroll,
                    vel,
                    min: 0.0,
                    max,
                };
                self.glide = Some((depth, glide));
                true
            }
        }
    }

    /// A level scrolled under the pointer.
    pub fn scroll(&mut self) {
        self.scrolled = true;
    }

    /// Highlight entry `i` of level `depth`, opening its submenu or closing
    /// any deeper level.
    pub fn hover(&mut self, depth: usize, i: usize) {
        self.hover_at(depth, i, 0);
    }

    /// Highlight item `cell` of the palette at entry `i` of level `depth`
    /// ([`Menu::hover`] for any other entry). A cell that cannot be chosen
    /// highlights nothing, as such an item does.
    pub fn hover_at(&mut self, depth: usize, i: usize, cell: usize) {
        self.armed = true;
        if depth >= self.levels.len() {
            return;
        }
        self.levels.truncate(depth + 1);
        let level = &mut self.levels[depth];
        let enabled = match level.entries.get(i) {
            Some(Entry::Palette(items)) => items.get(cell).is_some_and(|c| c.enabled),
            entry => entry.is_some_and(Entry::enabled),
        };
        level.hot = enabled.then_some(i);
        level.cell = if enabled { cell } else { 0 };
        if enabled {
            self.open_submenu(depth, i);
        }
    }

    /// Open the submenu at entry `i` of level `depth`, if it is one.
    fn open_submenu(&mut self, depth: usize, i: usize) -> bool {
        let parent = &self.levels[depth];
        let Some(Entry::Submenu {
            label,
            entries,
            enabled: true,
        }) = parent.entries.get(i)
        else {
            return false;
        };
        let mut level = Level::new(entries.clone(), parent.sizes);
        level.fit(self.viewport.0);
        let w = level.width;
        let z = parent.sizes;
        let row = parent.row(i);
        let right = parent.left + parent.width - z.overlap;
        let left = parent.left - w + z.overlap;
        let (room_top, room_bottom) = (
            self.clear.0 + z.margin,
            self.viewport.1 - self.clear.1 - z.margin,
        );
        if right + w <= self.viewport.0 - z.margin {
            level.left = right;
        } else if left >= z.margin {
            // No room to the right: to the left of the parent instead.
            level.left = left;
        } else {
            // Nor to the left, on a phone: over the parent, from the row
            // that opened it down, as wide as the parent at least, so that
            // it covers that row and begins with the row's own label, which
            // is the way back.
            level.over = true;
            level.back = Some(label.clone());
            level.width = w.max(parent.width);
            level.left = parent
                .left
                .min(self.viewport.0 - z.margin - level.width)
                .max(z.margin);
        }
        // Its first row level with the parent's: beside it, or on it.
        level.stand(row.1 - z.pad, room_top, room_bottom);
        level.source = Some(row);
        self.levels.truncate(depth + 1);
        self.levels.push(level);
        true
    }

    /// Highlight the first level's first item that can be chosen.
    pub fn hot_first(&mut self) {
        let level = &mut self.levels[0];
        let first = level.step(None, true);
        level.light(first, 0);
    }

    /// The pointer pressed in the menu.
    pub fn press(&mut self) {
        self.armed = true;
        self.scrolled = false;
        // A finger's press says which level it is on next ([`Menu::finger_down`]).
        self.pull = None;
    }

    /// Whether level `depth` has a submenu standing over it: it is drawn
    /// dimmed, with no row lit, and a press on it is the way back to it.
    pub fn under(&self, depth: usize) -> bool {
        self.levels.get(depth + 1).is_some_and(|l| l.over)
    }

    /// Back from level `depth`, a submenu, to the level that opened it: the
    /// row a level standing over its parent begins with was pressed
    /// ([`Level::back`]).
    pub fn back(&mut self, depth: usize) {
        if depth > 0 {
            self.levels.truncate(depth);
        }
    }

    /// A press on level `depth` while a submenu stands over it: back to it,
    /// and nothing of it chosen by that press.
    pub fn press_under(&mut self, depth: usize) {
        if self.under(depth) {
            self.levels.truncate(depth + 1);
            self.swallow = true;
        }
    }

    /// The pointer let go over entry `i` of level `depth`.
    pub fn release(&mut self, depth: usize, i: usize) -> Outcome {
        self.release_at(depth, i, 0)
    }

    /// The pointer let go over item `cell` of the palette at entry `i` of
    /// level `depth` ([`Menu::release`] for any other entry).
    pub fn release_at(&mut self, depth: usize, i: usize, cell: usize) -> Outcome {
        let swallowed = std::mem::take(&mut self.swallow);
        if !self.armed || std::mem::take(&mut self.scrolled) || swallowed {
            return Outcome::Handled;
        }
        // A finger chooses from the level it came down on: one that opened
        // a submenu under itself, over the row it pressed, lifts on the
        // submenu and chooses nothing from it.
        if self.pull.as_ref().is_some_and(|p| p.depth != depth) {
            return Outcome::Handled;
        }
        if let Some(level) = self.levels.get_mut(depth)
            && matches!(level.entries.get(i), Some(Entry::Palette(_)))
        {
            level.cell = cell;
        }
        self.activate(depth, i)
    }

    fn activate(&mut self, depth: usize, i: usize) -> Outcome {
        let level = self.levels.get(depth);
        let cell = level.map_or(0, |l| l.cell);
        match level.and_then(|l| l.entries.get(i)) {
            Some(Entry::Item(item)) if item.enabled => Outcome::Pick(item.id),
            Some(Entry::Palette(items)) => match items.get(cell) {
                Some(item) if item.enabled => Outcome::Pick(item.id),
                _ => Outcome::Handled,
            },
            Some(Entry::Submenu { enabled: true, .. }) => {
                // Already open, by the press this release ends: it stays
                // as it is, and is not opened anew.
                let open = self.levels[depth].hot == Some(i) && self.levels.len() > depth + 1;
                self.levels[depth].hot = Some(i);
                self.levels.truncate(depth + 2);
                if open || self.open_submenu(depth, i) {
                    let deeper = depth + 1;
                    let first = self.levels[deeper].step(None, true);
                    self.levels[deeper].light(first, 0);
                }
                Outcome::Handled
            }
            _ => Outcome::Handled,
        }
    }

    /// A key, while the menu is open. Every key is the menu's — as a system
    /// menu's are — but those it does nothing with, which close it and go on.
    pub fn key(&mut self, key: &Key, mods: Modifiers) -> Outcome {
        use dioxus::html::NamedKey::*;
        let depth = self.levels.len() - 1;
        match key {
            // Out of a submenu standing over its parent, which hides the
            // rest of the menu, before out of the menu.
            Key::Named(Escape) if self.levels[depth].over => {
                self.levels.pop();
                Outcome::Handled
            }
            Key::Named(Escape) => Outcome::Close,
            Key::Named(ArrowDown) | Key::Named(ArrowUp) => {
                let down = *key == Key::Named(ArrowDown);
                let level = &mut self.levels[depth];
                let next = level.step(level.hot, down);
                // Down a column of a palette and back up it.
                level.light(next, level.cell);
                if let Some(i) = next {
                    level.reveal(i);
                }
                Outcome::Handled
            }
            Key::Named(ArrowRight) => {
                if self.levels[depth].along(true) {
                    return Outcome::Handled;
                }
                if let Some(i) = self.levels[depth].hot
                    && !matches!(self.levels[depth].entries.get(i), Some(Entry::Palette(_)))
                {
                    self.activate(depth, i);
                }
                Outcome::Handled
            }
            Key::Named(ArrowLeft) => {
                if !self.levels[depth].along(false) && depth > 0 {
                    self.levels.pop();
                }
                Outcome::Handled
            }
            Key::Named(Enter) => match self.levels[depth].hot {
                Some(i) => self.activate(depth, i),
                None => Outcome::Close,
            },
            Key::Character(c) if c == " " && mods.is_empty() => match self.levels[depth].hot {
                Some(i) => self.activate(depth, i),
                None => Outcome::Handled,
            },
            // A letter jumps to the next item starting with it.
            Key::Character(c) if mods.is_empty() || mods == Modifiers::SHIFT => {
                let c = c.to_lowercase();
                let level = &mut self.levels[depth];
                let starts = |label: &str| label.to_lowercase().starts_with(&c);
                // Each item that can be chosen, as (entry, cell), after the
                // highlighted one and round: a palette's in its order.
                let mut stops = Vec::new();
                for (k, entry) in level.entries.iter().enumerate() {
                    match entry {
                        Entry::Item(i) if i.enabled && starts(&i.label) => stops.push((k, 0)),
                        Entry::Submenu {
                            label,
                            enabled: true,
                            ..
                        } if starts(label) => stops.push((k, 0)),
                        Entry::Palette(items) => stops.extend(
                            items
                                .iter()
                                .enumerate()
                                .filter(|(_, i)| i.enabled && starts(&i.label))
                                .map(|(cell, _)| (k, cell)),
                        ),
                        _ => {}
                    }
                }
                let now = level.hot.map(|h| (h, level.cell));
                let found = stops
                    .iter()
                    .find(|&&stop| now.is_none_or(|now| stop > now))
                    .or(stops.first());
                if let Some(&(k, cell)) = found {
                    level.hot = Some(k);
                    level.cell = cell;
                }
                Outcome::Handled
            }
            _ => Outcome::Close,
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::html::NamedKey;

    use super::*;

    fn entries() -> Vec<Entry> {
        vec![
            Item::new(1, "Bold").shortcut("⌘B").into(),
            Item::new(2, "Italic").enabled(false).into(),
            Entry::Separator,
            Entry::submenu(
                "Heading",
                vec![
                    Item::new(10, "Heading 1").into(),
                    Item::new(11, "Heading 2").into(),
                ],
            ),
        ]
    }

    const PAGE: (f64, f64) = (800.0, 600.0);

    #[test]
    fn a_heading_is_an_item_tall_and_never_highlighted() {
        let headed = vec![
            Entry::header("The entry"),
            Item::new(1, "Open").into(),
            Entry::Separator,
            Entry::header("Danger"),
            Item::new(2, "Delete").destructive().into(),
        ];
        let l = Level::new(headed, Sizes::REGULAR);
        let z = Sizes::REGULAR;
        assert_eq!(l.height(), 2.0 * z.pad + 4.0 * z.item + z.separator);
        assert_eq!(
            l.step(None, true),
            Some(1),
            "the first item, under the heading"
        );
        assert_eq!(
            l.step(Some(1), true),
            Some(4),
            "past the rule and the heading"
        );
        assert_eq!(l.step(Some(4), true), Some(1), "round, past the heading");
    }

    /// A finger scrolls a menu as it scrolls a phone's list: not until it
    /// has moved past the slop, then the rows follow it, past an end by a
    /// rubber band's give, and let go they carry on or spring back. One
    /// whose rows all fit stretches too. The row it came down on is lit
    /// until it moves off.
    #[test]
    fn a_finger_scrolls_a_menu_and_stretches_it_past_its_ends() {
        let many: Vec<Entry> = (0..30).map(|i| Item::new(i, "Row").into()).collect();
        let z = Sizes::TOUCH;
        let mut m = Menu::open_clear(
            many.clone(),
            (40.0, 300.0),
            0.0,
            (440.0, 956.0),
            (62.0, 34.0),
            z,
        );
        let reach = m.levels[0].reach();
        assert!(reach > 100.0);
        m.press();
        m.hover(0, 3);
        m.finger_down(0, 500.0, 0.0);
        assert!(
            !m.finger_move(492.0, 10.0),
            "within the slop it is still a tap"
        );
        assert_eq!((m.levels[0].scroll, m.levels[0].hot), (0.0, Some(3)));
        assert!(m.finger_move(440.0, 20.0));
        assert_eq!((m.levels[0].scroll, m.levels[0].hot), (60.0, None));
        assert_eq!(
            m.release(0, 5),
            Outcome::Handled,
            "and its lift picks nothing"
        );
        // Pulled down past the top: less than the finger went.
        m.finger_move(600.0, 400.0);
        let over = m.levels[0].scroll;
        assert!(over < 0.0 && over > -100.0, "{over}");
        // Let go at rest there, it springs back to the top.
        assert!(m.finger_up(600.0));
        while m.glide(16.0) {}
        assert!(m.levels[0].scroll.abs() < 0.5);
        // Thrown, it carries on, and stops within its ends.
        m.finger_down(0, 500.0, 1000.0);
        m.finger_move(460.0, 1010.0);
        m.finger_move(420.0, 1020.0);
        assert!(m.finger_up(1021.0));
        let let_go = m.levels[0].scroll;
        while m.glide(16.0) {}
        let rest = m.levels[0].scroll;
        assert!(rest > let_go + 50.0 && rest <= reach, "{let_go} -> {rest}");
        // The wheel stops at an end; a key brings the row it lights into view.
        m.wheel(0, crate::scroll::Hand::Notch, 1e6, 0.0);
        assert_eq!(m.levels[0].scroll, reach);
        m.levels[0].hot = None;
        m.key(
            &Key::Named(dioxus::html::NamedKey::ArrowDown),
            Modifiers::empty(),
        );
        assert_eq!((m.levels[0].hot, m.levels[0].scroll), (Some(0), 0.0));

        // A menu whose rows all fit goes nowhere, and gives a little.
        let few: Vec<Entry> = many.into_iter().take(4).collect();
        let mut m = Menu::open_clear(few, (40.0, 300.0), 0.0, (440.0, 956.0), (62.0, 34.0), z);
        assert_eq!(m.levels[0].reach(), 0.0);
        m.finger_down(0, 400.0, 0.0);
        m.finger_move(340.0, 300.0);
        let over = m.levels[0].scroll;
        assert!(over > 0.0 && over < 60.0, "{over}");
        assert!(m.finger_up(400.0));
        while m.glide(16.0) {}
        assert!(m.levels[0].scroll.abs() < 0.5);
    }

    #[test]
    fn a_menu_opens_where_it_was_asked_and_inside_the_page() {
        let m = Menu::open(entries(), (100.0, 50.0), 0.0, PAGE, Sizes::REGULAR);
        assert_eq!((m.levels[0].left, m.levels[0].top), (100.0, 50.0));
        let m = Menu::open(entries(), (790.0, 50.0), 0.0, PAGE, Sizes::REGULAR);
        let l = &m.levels[0];
        assert!(l.left + l.width <= PAGE.0, "{}", l.left);
        // Near the bottom it opens above the point instead.
        let m = Menu::open(entries(), (100.0, 590.0), 20.0, PAGE, Sizes::REGULAR);
        let l = &m.levels[0];
        assert_eq!(l.top + l.height(), 570.0);
    }

    #[test]
    fn a_menu_taller_than_the_room_is_that_tall_and_scrolls() {
        // A phone: 440 by 956, the status bar's 62 and the home bar's 34
        // kept clear, and more rows than fit between them, in a menu let
        // take all the room there is.
        let many: Vec<Entry> = (0..30).map(|i| Item::new(i, "Row").into()).collect();
        let page = (440.0, 956.0);
        let z = Sizes {
            tall: 1.0,
            ..Sizes::TOUCH
        };
        let mut m = Menu::open_clear(many.clone(), (40.0, 300.0), 0.0, page, (62.0, 34.0), z);
        let l = &m.levels[0];
        assert!(l.height() > page.1);
        assert_eq!(l.top, 62.0 + z.margin);
        assert_eq!(l.clip, Some(956.0 - 62.0 - 34.0 - 2.0 * z.margin));
        // A finger that scrolled it chooses nothing as it lets go; the next
        // press and release does.
        m.press();
        m.scroll();
        assert_eq!(m.release(0, 3), Outcome::Handled);
        m.press();
        assert_eq!(m.release(0, 3), Outcome::Pick(3));
        // One that fits stands clear of the edges kept, and is not clipped.
        let few: Vec<Entry> = many.into_iter().take(4).collect();
        let m = Menu::open_clear(few, (40.0, 0.0), 0.0, page, (62.0, 34.0), z);
        assert_eq!((m.levels[0].top, m.levels[0].clip), (62.0 + z.margin, None));
    }

    /// A phone, 402 by 874, its status bar's 62 and its home bar's 34 kept
    /// clear.
    const PHONE: (f64, f64) = (402.0, 874.0);
    const KEPT: (f64, f64) = (62.0, 34.0);

    /// Under a finger a menu is as wide as its longest row and no wider
    /// than its limit, which is well inside a phone; a row longer than
    /// that is cut short, not the menu widened to the screen.
    #[test]
    fn a_fingers_menu_is_as_wide_as_its_longest_row_and_well_inside_a_phone() {
        let z = Sizes::TOUCH;
        let open = |entries: Vec<Entry>| {
            Menu::open_clear(entries, (300.0, 120.0), 44.0, PHONE, KEPT, z)
                .levels
                .remove(0)
        };
        let short = open(vec![
            Item::new(1, "Copy").into(),
            Item::new(2, "Paste").into(),
        ]);
        assert_eq!(short.width, z.min_width);
        let middling = open(vec![
            Item::new(1, "Copy").into(),
            Item::new(2, "Move to Another Folder").into(),
        ]);
        assert_eq!(middling.width, z.text("Move to Another Folder") + z.gutters);
        // A label is counted for no less than a wide sans draws it (Inter,
        // at a finger's 17px), and not much more.
        for (label, drawn) in [
            ("Page or Album Here…", 176.4),
            ("New Library…", 112.1),
            ("Move to Another Folder", 190.1),
            ("Wrap Lines", 90.5),
            ("Provenance", 96.2),
            ("Move Earlier", 100.5),
            ("Heading 1", 78.8),
            ("0123456789", 100.8),
            ("abcdefghijklmnopqrstuvwxyz", 237.1),
            ("ABCDEFGHIJKLMNOPQRSTUVWXYZ", 301.2),
        ] {
            let counted = z.text(label);
            assert!(
                counted >= drawn && counted <= 1.25 * drawn,
                "{label}: {counted} for {drawn}"
            );
        }
        // So a level's rows have their labels whole: with an icon, under a
        // tick's column, before a submenu's arrow.
        let whole = open(vec![
            Item::new(1, "Page or Album Here…")
                .icon(crate::icon::paths::COPY)
                .into(),
            Item::new(2, "New Library…").checked(true).into(),
        ]);
        assert!(whole.width >= z.gutters + ICON + 176.4, "{}", whole.width);
        let arrowed = open(vec![Entry::submenu(
            "Page or Album Here…",
            vec![Item::new(1, "New Library…").into()],
        )]);
        // The arrow's 14 after the room the gutters leave before it.
        assert!(
            arrowed.width >= z.gutters + 14.0 + 176.4,
            "{}",
            arrowed.width
        );
        // A terminal's letters are all one cell.
        assert_eq!(Sizes::CELL.text("New Library…"), 12.0 * Sizes::CELL.char);
        assert!(middling.width > z.min_width && middling.width < z.max_width);
        let long = open(vec![
            Entry::header("The Harbour at Low Tide, in October, Before the Boats Came In"),
            Item::new(1, "Copy").into(),
        ]);
        assert_eq!(long.width, z.max_width);
        // Clearly narrower than the phone, and inside it with its margins.
        assert!(long.width <= 0.7 * PHONE.0, "{}", long.width);
        assert_eq!(long.left + long.width, PHONE.0 - z.margin);
        // A palette of four still has its cells their narrowest width.
        let four = open(palette());
        let inside = four.width - 2.0 * 6.0 - 3.0 * 2.0;
        assert!(inside / 4.0 >= z.cell, "{}", four.width);
        // A palette's cells are each wide enough for the longest label of
        // them (Inter's "Bookmarked" at a cell's 13px is 77.5) with room
        // either side, and the level grows past its widest for rows to hold
        // them, as far as the page less its margins.
        let marked = |labels: &[&str]| {
            Entry::palette(
                labels
                    .iter()
                    .enumerate()
                    .map(|(i, l)| Item::new(i, *l).icon(crate::icon::paths::COPY))
                    .collect(),
            )
        };
        let wide = open(vec![
            marked(&["Share", "Bookmarked", "Duplicate", "Trash"]),
            Item::new(9, "Page").into(),
        ]);
        let cell = (wide.width - 2.0 * 6.0 - 2.0 - 3.0 * 2.0) / 4.0;
        assert!(wide.width > z.max_width, "{}", wide.width);
        assert!(cell >= 77.5 + 2.0 * CELL_PAD, "{cell}");
        assert!(wide.width <= PHONE.0 - 2.0 * z.margin);
        assert_eq!(wide.left + wide.width, PHONE.0 - z.margin);
        // Five such cells are more than a phone holds: the page less its
        // margins, and the labels are cut short in their cells.
        let five = open(vec![marked(&[
            "Share",
            "Bookmarked",
            "Duplicate",
            "Trash",
            "Highlighted",
        ])]);
        assert_eq!(five.width, PHONE.0 - 2.0 * z.margin);
        // Words alone, in the menu's own face: three fit a compact menu.
        let plain = open(vec![Entry::palette(vec![
            Item::new(1, "Reflow"),
            Item::new(2, "Pages"),
            Item::new(3, "Source"),
        ])]);
        let cell = (plain.width - 2.0 * 6.0 - 2.0 - 2.0 * 2.0) / 3.0;
        assert!(cell >= 57.2 + 2.0 * CELL_PAD && plain.width <= z.max_width);
        // A page narrower than the limit: the page less its margins.
        let narrow = Menu::open(palette(), (0.0, 0.0), 0.0, (240.0, 600.0), z);
        assert_eq!(narrow.levels[0].width, 240.0 - 2.0 * z.margin);
        // A host's own limit.
        let wide = Sizes {
            max_width: 340.0,
            ..z
        };
        let m = Menu::open(
            vec![Entry::header(
                "The Harbour at Low Tide, in October, Before the Boats Came In",
            )],
            (0.0, 0.0),
            0.0,
            PHONE,
            wide,
        );
        assert_eq!(m.levels[0].width, 340.0);
    }

    /// Under a finger a menu is no taller than half the room the page has
    /// for it, and scrolls past that; it opens over its control where that
    /// much does not fit under it. A host may give it more.
    #[test]
    fn a_fingers_menu_is_no_taller_than_half_the_room_and_scrolls() {
        let z = Sizes::TOUCH;
        let many: Vec<Entry> = (0..30).map(|i| Item::new(i, "Row").into()).collect();
        let room = PHONE.1 - KEPT.0 - KEPT.1 - 2.0 * z.margin;
        let m = Menu::open_clear(many.clone(), (40.0, 150.0), 44.0, PHONE, KEPT, z);
        let l = &m.levels[0];
        assert_eq!(l.clip, Some(room / 2.0));
        assert_eq!(l.shown(), room / 2.0);
        assert_eq!(l.top, 150.0, "under its control");
        assert!(l.reach() > 100.0, "and the rest scrolls");
        // Near the bottom, half the room does not fit under the control:
        // over it.
        let m = Menu::open_clear(many.clone(), (40.0, 800.0), 44.0, PHONE, KEPT, z);
        let l = &m.levels[0];
        assert_eq!(l.top + l.shown(), 800.0 - 44.0);
        // One whose rows fit in half the room is not clipped.
        let few: Vec<Entry> = many.iter().take(6).cloned().collect();
        let m = Menu::open_clear(few, (40.0, 150.0), 44.0, PHONE, KEPT, z);
        assert_eq!(m.levels[0].clip, None);
        // The keyboard up, 336 of the page: half of what is left is three
        // rows, so five and half the next, which says it scrolls.
        let m = Menu::open_clear(many.clone(), (40.0, 100.0), 44.0, PHONE, (62.0, 336.0), z);
        let left = PHONE.1 - 62.0 - 336.0 - 2.0 * z.margin;
        assert!(left / 2.0 < 2.0 * z.pad + 5.5 * z.item);
        assert_eq!(m.levels[0].clip, Some(2.0 * z.pad + 5.5 * z.item));
        assert_eq!(m.levels[0].view(), 5.5 * z.item - 2.0);
        // But never more than the room: a phone on its side, its keyboard up.
        let m = Menu::open_clear(
            many.clone(),
            (40.0, 40.0),
            44.0,
            (874.0, 402.0),
            (0.0, 200.0),
            z,
        );
        assert_eq!(m.levels[0].clip, Some(402.0 - 200.0 - 2.0 * z.margin));
        // Six rows fit in five and a half's cap no better than in half the
        // room: they scroll; five are whole.
        let six: Vec<Entry> = many.iter().take(6).cloned().collect();
        let m = Menu::open_clear(six, (40.0, 100.0), 44.0, PHONE, (62.0, 336.0), z);
        assert!(m.levels[0].clip.is_some());
        let five: Vec<Entry> = many.iter().take(5).cloned().collect();
        let m = Menu::open_clear(five, (40.0, 100.0), 44.0, PHONE, (62.0, 336.0), z);
        assert_eq!(m.levels[0].clip, None);
        // A host that lets it take seven tenths.
        let more = Sizes { tall: 0.7, ..z };
        let m = Menu::open_clear(many.clone(), (40.0, 100.0), 44.0, PHONE, KEPT, more);
        assert_eq!(m.levels[0].clip, Some(room * 0.7));
        // A pointer's menu takes all the room, as it did.
        let r = Sizes::REGULAR;
        let m = Menu::open_clear(many, (40.0, 0.0), 0.0, (800.0, 400.0), (0.0, 0.0), r);
        assert_eq!(m.levels[0].clip, Some(400.0 - 2.0 * r.margin));
    }

    /// On a phone a submenu has no room beside its parent: it stands over
    /// it, from the row that opened it down, inside the page, as wide as the
    /// parent at least, and begins with that row's label, the way back, as
    /// Left and Escape are. A finger that opened it lifts on it and chooses
    /// nothing; a press on what shows of the parent goes back to the parent
    /// and chooses nothing. Where there is room beside, it stands there.
    #[test]
    fn a_submenu_with_no_room_beside_stands_over_its_parent() {
        let z = Sizes::TOUCH;
        let none = Modifiers::empty();
        // A menu with a row long enough to be most of a phone's width.
        let mut wide = entries();
        wide.push(Item::new(3, "Move to Another Folder…").into());
        let mut m = Menu::open_clear(wide, (200.0, 120.0), 44.0, PHONE, KEPT, z);
        // A finger: down on the row, which opens the submenu over it.
        m.hover(0, 3);
        m.press();
        m.finger_down(0, 300.0, 0.0);
        assert_eq!(m.levels.len(), 2);
        assert!(m.under(0) && !m.under(1));
        let (parent, sub) = (&m.levels[0], &m.levels[1]);
        assert!(sub.over);
        assert_eq!(sub.back.as_deref(), Some("Heading"));
        assert_eq!((sub.left, sub.width), (parent.left, parent.width));
        assert!(sub.left >= z.margin && sub.left + sub.width <= PHONE.0 - z.margin);
        let row = parent.row(3);
        assert_eq!(
            sub.top + z.pad,
            row.1,
            "its first row on the row that opened it"
        );
        assert_eq!(sub.source, Some(row), "and out of it");
        // The way back is a row tall, before its entries.
        assert_eq!(sub.height(), 2.0 * z.pad + 3.0 * z.item);
        assert_eq!(sub.row(0).1, row.1 + z.item);
        // The finger lifts where it came down, which is now the submenu:
        // nothing of the submenu is chosen.
        assert_eq!(m.release(1, 0), Outcome::Handled);
        assert_eq!(m.levels.len(), 2);
        // A tap in the submenu chooses from it.
        m.press();
        m.finger_down(1, 400.0, 0.0);
        assert_eq!(m.release(1, 1), Outcome::Pick(11));
        // The way back, pressed.
        m.back(1);
        assert_eq!(m.levels.len(), 1);
        assert!(!m.under(0));
        // The row again opens it, and Left and Escape go back as well, the
        // menu still open; Escape again closes the menu.
        m.press();
        m.finger_down(0, 300.0, 0.0);
        assert_eq!(m.release(0, 3), Outcome::Handled);
        assert_eq!(m.levels.len(), 2);
        assert_eq!(
            m.key(&Key::Named(NamedKey::ArrowLeft), none),
            Outcome::Handled
        );
        assert_eq!(m.levels.len(), 1);
        m.key(&Key::Named(NamedKey::ArrowRight), none);
        assert_eq!((m.levels.len(), m.levels[1].hot), (2, Some(0)));
        assert_eq!(m.key(&Key::Named(NamedKey::Escape), none), Outcome::Handled);
        assert_eq!(m.levels.len(), 1);
        assert_eq!(m.key(&Key::Named(NamedKey::Escape), none), Outcome::Close);
        // A press on what shows of the parent goes back to it, and its
        // lift chooses nothing; the next tap there does.
        m.key(&Key::Named(NamedKey::ArrowRight), none);
        assert_eq!(m.levels.len(), 2);
        m.press_under(0);
        m.press();
        m.finger_down(0, 150.0, 0.0);
        assert_eq!(m.levels.len(), 1);
        assert_eq!(m.release(0, 0), Outcome::Handled);
        m.press();
        m.finger_down(0, 150.0, 0.0);
        assert_eq!(m.release(0, 0), Outcome::Pick(1));

        // At the page's left edge there is room to the right of the parent.
        let mut m = Menu::open_clear(entries(), (0.0, 120.0), 44.0, PHONE, KEPT, z);
        m.hover(0, 3);
        let (parent, sub) = (&m.levels[0], &m.levels[1]);
        assert!(!sub.over);
        assert_eq!(sub.left, parent.left + parent.width - z.overlap);
        // And at its right edge, to the left.
        let mut m = Menu::open_clear(entries(), (400.0, 120.0), 44.0, PHONE, KEPT, z);
        m.hover(0, 3);
        let (parent, sub) = (&m.levels[0], &m.levels[1]);
        assert!(!sub.over);
        assert_eq!(sub.left, parent.left - sub.width + z.overlap);
        // Beside its parent it has no way back of its own, and Escape
        // closes the menu.
        assert_eq!(sub.back, None);
        assert!(!m.under(0));
        assert_eq!(m.key(&Key::Named(NamedKey::Escape), none), Outcome::Close);
    }

    /// A submenu of a parent that is scrolled opens by its row where the
    /// row is drawn, not where it would be unscrolled.
    #[test]
    fn a_scrolled_parents_submenu_opens_by_its_row() {
        let z = Sizes::TOUCH;
        let mut many: Vec<Entry> = (0..30).map(|i| Item::new(i, "Row").into()).collect();
        many.push(Entry::submenu("More", vec![Item::new(99, "Last").into()]));
        let mut m = Menu::open_clear(many, (0.0, 150.0), 44.0, PHONE, KEPT, z);
        m.wheel(0, crate::scroll::Hand::Notch, 1e6, 0.0);
        m.hover(0, 30);
        let (parent, sub) = (&m.levels[0], &m.levels[1]);
        let row = parent.row(30);
        assert!(row.1 >= parent.top && row.1 + row.3 <= parent.top + parent.shown() + 1.0);
        assert_eq!(sub.top, row.1 - z.pad);
    }

    #[test]
    fn the_arrows_skip_what_cannot_be_chosen_and_wrap() {
        let mut m = Menu::open(entries(), (0.0, 0.0), 0.0, PAGE, Sizes::REGULAR);
        let down = Key::Named(NamedKey::ArrowDown);
        let none = Modifiers::empty();
        m.key(&down, none);
        assert_eq!(m.levels[0].hot, Some(0));
        m.key(&down, none);
        // Past the disabled item and the separator.
        assert_eq!(m.levels[0].hot, Some(3));
        m.key(&down, none);
        assert_eq!(m.levels[0].hot, Some(0));
        m.key(&Key::Named(NamedKey::ArrowUp), none);
        assert_eq!(m.levels[0].hot, Some(3));
    }

    #[test]
    fn a_submenu_opens_beside_its_item_and_picks_from_there() {
        let mut m = Menu::open(entries(), (100.0, 50.0), 0.0, PAGE, Sizes::REGULAR);
        m.hover(0, 3);
        assert_eq!(m.levels.len(), 2);
        let (parent, sub) = (&m.levels[0], &m.levels[1]);
        assert_eq!(
            sub.left,
            parent.left + parent.width - Sizes::REGULAR.overlap
        );
        assert_eq!(sub.top, parent.top + parent.entry_top(3) - parent.sizes.pad);
        assert_eq!(m.release(1, 1), Outcome::Pick(11));
        // Back to the parent: the submenu closes.
        m.hover(0, 0);
        assert_eq!(m.levels.len(), 1);
    }

    #[test]
    fn the_keyboard_walks_into_a_submenu_and_out() {
        let mut m = Menu::open(entries(), (0.0, 0.0), 0.0, PAGE, Sizes::REGULAR);
        let none = Modifiers::empty();
        m.key(&Key::Character("h".into()), none);
        assert_eq!(m.levels[0].hot, Some(3));
        m.key(&Key::Named(NamedKey::ArrowRight), none);
        assert_eq!(m.levels.len(), 2);
        assert_eq!(m.levels[1].hot, Some(0));
        assert_eq!(m.key(&Key::Named(NamedKey::Enter), none), Outcome::Pick(10));
        m.key(&Key::Named(NamedKey::ArrowLeft), none);
        assert_eq!(m.levels.len(), 1);
        assert_eq!(m.key(&Key::Named(NamedKey::Escape), none), Outcome::Close);
    }

    #[test]
    fn the_release_that_ends_the_opening_press_picks_nothing() {
        let mut m = Menu::open(entries(), (0.0, 0.0), 0.0, PAGE, Sizes::REGULAR);
        assert_eq!(m.release(0, 0), Outcome::Handled);
        m.hover(0, 0);
        assert_eq!(m.release(0, 0), Outcome::Pick(1));
        // A disabled item never picks.
        assert_eq!(m.release(0, 1), Outcome::Handled);
    }

    fn palette() -> Vec<Entry> {
        vec![
            Entry::header("Notes.md"),
            Entry::palette(vec![
                Item::new(1, "Copy").icon(crate::icon::paths::COPY),
                Item::new(2, "Share")
                    .icon(crate::icon::paths::SHARE)
                    .enabled(false),
                Item::new(3, "Duplicate").icon(crate::icon::paths::COPY),
                Item::new(4, "Delete")
                    .icon(crate::icon::paths::TRASH)
                    .destructive(),
            ]),
            Entry::Separator,
            Item::new(5, "Rename…").into(),
            Entry::palette(vec![
                Item::new(6, "Reflow").checked(true),
                Item::new(7, "Pages").checked(false),
            ]),
        ]
    }

    #[test]
    fn a_palette_is_one_entry_a_palette_tall_and_as_wide_as_its_cells() {
        let z = Sizes::REGULAR;
        let l = Level::new(palette(), z);
        assert_eq!(
            l.height(),
            // The second palette is words alone: a row's height.
            2.0 * z.pad + 3.0 * z.item + z.palette + z.separator
        );
        assert!(l.width >= 4.0 * z.cell, "{}", l.width);
        // Words alone are a row's height.
        let plain = Level::new(
            vec![Entry::palette(vec![
                Item::new(1, "Reflow"),
                Item::new(2, "Pages"),
            ])],
            z,
        );
        assert_eq!(plain.height(), 2.0 * z.pad + z.item);
    }

    #[test]
    fn the_arrows_go_along_a_palette_and_down_out_of_it() {
        let mut m = Menu::open(palette(), (0.0, 0.0), 0.0, PAGE, Sizes::REGULAR);
        let none = Modifiers::empty();
        let key = |m: &mut Menu, k: NamedKey| m.key(&Key::Named(k), none);
        m.hot_first();
        assert_eq!((m.levels[0].hot, m.levels[0].cell), (Some(1), 0));
        key(&mut m, NamedKey::ArrowRight);
        // Past Share, which cannot be chosen.
        assert_eq!(m.levels[0].cell, 2);
        key(&mut m, NamedKey::ArrowRight);
        key(&mut m, NamedKey::ArrowRight);
        assert_eq!(m.levels[0].cell, 3, "it stops at the end");
        assert_eq!(key(&mut m, NamedKey::Enter), Outcome::Pick(4));
        key(&mut m, NamedKey::ArrowLeft);
        assert_eq!(m.levels[0].cell, 2);
        key(&mut m, NamedKey::ArrowDown);
        assert_eq!(m.levels[0].hot, Some(3));
        // Down into the next palette, as near the column as it has.
        m.levels[0].cell = 0;
        key(&mut m, NamedKey::ArrowUp);
        assert_eq!(m.levels[0].hot, Some(1));
        m.levels[0].cell = 3;
        key(&mut m, NamedKey::ArrowDown);
        key(&mut m, NamedKey::ArrowDown);
        assert_eq!((m.levels[0].hot, m.levels[0].cell), (Some(4), 1));
        assert_eq!(key(&mut m, NamedKey::Enter), Outcome::Pick(7));
        // A letter finds a palette's item too.
        m.key(&Key::Character("d".into()), none);
        assert_eq!((m.levels[0].hot, m.levels[0].cell), (Some(1), 2));
        m.key(&Key::Character("d".into()), none);
        assert_eq!((m.levels[0].hot, m.levels[0].cell), (Some(1), 3));
    }

    #[test]
    fn the_pointer_picks_a_palettes_cell_but_never_one_that_is_off() {
        let mut m = Menu::open(palette(), (0.0, 0.0), 0.0, PAGE, Sizes::REGULAR);
        m.hover_at(0, 1, 1);
        assert_eq!(m.levels[0].hot, None, "Share cannot be chosen");
        assert_eq!(m.release_at(0, 1, 1), Outcome::Handled);
        m.hover_at(0, 1, 2);
        assert_eq!((m.levels[0].hot, m.levels[0].cell), (Some(1), 2));
        assert_eq!(m.release_at(0, 1, 2), Outcome::Pick(3));
        assert_eq!(m.release_at(0, 4, 0), Outcome::Pick(6));
    }

    /// A dot of colour is a mark as an icon is: it takes an icon's room in
    /// a row, and a palette of dots is a palette's height, not a row of
    /// words.
    #[test]
    fn a_dot_takes_an_icons_place() {
        let z = Sizes::REGULAR;
        let plain = Entry::Item(Item::new(1, "A circle of some length, for its width"));
        let dotted =
            Entry::Item(Item::new(1, "A circle of some length, for its width").dot("#d2691e"));
        assert_eq!(dotted.width(z), plain.width(z) + ICON);
        let item = Item::new(1, "Family").dot("rgb(210, 105, 30)");
        assert_eq!(item.dot.as_deref(), Some("rgb(210, 105, 30)"));
        assert!(item.marked() && !Item::new(1, "Family").marked());
        let dots = Entry::palette(vec![
            Item::new(1, "Red").dot("red"),
            Item::new(2, "Blue").dot("blue"),
        ]);
        assert_eq!(dots.height(z), z.palette);
    }

    #[test]
    fn a_submenu_with_nothing_to_choose_is_disabled() {
        let s = Entry::submenu(
            "Table",
            vec![Item::new(1, "Delete Row").enabled(false).into()],
        );
        assert!(!s.enabled());
    }
}

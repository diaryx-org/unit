//! What unit writes for a person, in the words the system's menus take: a
//! shortcut as a key and its modifiers, an icon as an SF Symbol's name. No
//! platform's types are here, so it is tested on any.

use unit::icon::paths;

/// A shortcut's modifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub command: bool,
    pub shift: bool,
    pub option: bool,
    pub control: bool,
}

/// `⇧⌘S` as the key it names, as `NSMenuItem`'s key equivalent spells it (a
/// letter in lower case, Return and its like as the characters they type),
/// and its modifiers. `None` for what is not a key with a modifier: a menu
/// shows no shortcut rather than a wrong one.
pub fn shortcut(text: &str) -> Option<(char, Mods)> {
    let mut mods = Mods::default();
    let mut rest = text.trim();
    loop {
        let mut chars = rest.chars();
        match chars.next()? {
            '⌘' => mods.command = true,
            '⇧' => mods.shift = true,
            '⌥' => mods.option = true,
            '⌃' => mods.control = true,
            _ => break,
        }
        rest = chars.as_str();
    }
    if mods == Mods::default() {
        return None;
    }
    let mut chars = rest.chars();
    let key = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    let key = match key {
        '↩' | '⏎' => '\r',
        '⌫' => '\u{8}',
        '⌦' => '\u{7f}',
        '⎋' => '\u{1b}',
        '⇥' => '\t',
        // AppKit's function keys, `NSUpArrowFunctionKey` and the rest.
        '↑' => '\u{f700}',
        '↓' => '\u{f701}',
        '←' => '\u{f702}',
        '→' => '\u{f703}',
        c => c.to_lowercase().next()?,
    };
    Some((key, mods))
}

/// The SF Symbol that means what unit's icon `d` does, for the paths unit
/// ships. Every one is in SF Symbols 5, which iOS 17 and macOS 14 have.
pub fn symbol(d: &str) -> Option<&'static str> {
    SYMBOLS
        .iter()
        .find(|(path, _)| *path == d)
        .map(|(_, name)| *name)
}

const SYMBOLS: &[(&str, &str)] = &[
    (paths::CHEVRON_RIGHT, "chevron.right"),
    (paths::CHEVRON_LEFT, "chevron.left"),
    (paths::CHEVRON_DOWN, "chevron.down"),
    (paths::CHECK, "checkmark"),
    (paths::CLOSE, "xmark"),
    (paths::PLUS, "plus"),
    (paths::SIDEBAR, "sidebar.left"),
    (paths::SIDEBAR, "sidebar.left"),
    (paths::MORE, "ellipsis"),
    (paths::SEARCH, "magnifyingglass"),
    (paths::TRASH, "trash"),
    (paths::SHARE, "square.and.arrow.up"),
    (paths::COPY, "doc.on.doc"),
    (paths::SHIELD, "shield"),
    (paths::PENCIL, "pencil"),
    (paths::CHEVRON_UP, "chevron.up"),
    (paths::CHEVRON_UP_DOWN, "chevron.up.chevron.down"),
    (paths::ARROW_UP, "arrow.up"),
    (paths::ARROW_DOWN, "arrow.down"),
    (paths::ARROW_RIGHT, "arrow.right"),
    (paths::ARROW_UP_RIGHT, "arrow.up.right"),
    (paths::MINUS, "minus"),
    (paths::BOOKMARK, "bookmark"),
    (paths::GEAR, "gearshape"),
    (paths::PHOTO, "photo"),
    (paths::DOCUMENT, "doc"),
    (paths::LINK, "link"),
    (paths::UNDO, "arrow.uturn.backward"),
    (paths::REDO, "arrow.uturn.forward"),
    (paths::LIST, "list.bullet"),
    (paths::BUBBLE, "bubble"),
    (paths::ENVELOPE, "envelope"),
    (paths::BOLT, "bolt"),
    (paths::SPARKLE, "sparkle"),
    (paths::SHUFFLE, "shuffle"),
    (paths::EYE, "eye"),
    (paths::EYE_OFF, "eye.slash"),
    (paths::KEYBOARD_DOWN, "keyboard.chevron.compact.down"),
    (paths::PLAY, "play"),
    (paths::PAUSE, "pause"),
    (paths::STOP, "stop"),
    (paths::REPLAY, "arrow.counterclockwise"),
    (paths::FORWARD, "arrow.clockwise"),
    (paths::LIBRARY, "books.vertical"),
    (paths::BRUSH, "paintbrush"),
    (paths::HIGHLIGHTER, "highlighter"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_is_its_key_and_its_modifiers() {
        let command = Mods {
            command: true,
            ..Mods::default()
        };
        assert_eq!(shortcut("⌘B"), Some(('b', command)));
        let both = Mods {
            shift: true,
            ..command
        };
        assert_eq!(shortcut("⇧⌘S"), Some(('s', both)));
        assert_eq!(shortcut("⌘⌫"), Some(('\u{8}', command)));
        assert_eq!(shortcut("⌘,"), Some((',', command)));
    }

    /// What names no one key with a modifier shows none.
    #[test]
    fn what_is_not_a_shortcut_shows_none() {
        for text in ["", "⌘", "B", "Ctrl+B", "⌘F12", "Return"] {
            assert_eq!(shortcut(text), None, "{text:?}");
        }
    }

    /// An icon unit gains gets a symbol, or this says so.
    #[test]
    fn every_icon_unit_ships_has_a_symbol() {
        for (name, d) in paths::ALL {
            assert!(symbol(d).is_some(), "{name} has no symbol");
        }
        assert_eq!(symbol("M0 0h1"), None);
    }
}

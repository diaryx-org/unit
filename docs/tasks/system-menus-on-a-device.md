---
title: The system's menus on a device
part_of: '[Tasks](/docs/tasks/tasks.md)'
status: open
created: 2026-12-21
---
# The system's menus on a device

**Where.** `native/src/macos.rs` and `native/src/ios.rs`.

**What.** Both were written on Linux and compile and lint for
`aarch64-apple-darwin` and `aarch64-apple-ios`; neither has run. The tests
cover unit's half, with a presenter that only answers. On a Mac and an iPhone,
with `UNIT_THEME=platform UNIT_PRESENTS=system`, or the gallery's "Platform"
card:

- The menu opens at the pointer, or the finger, at a scale of 1 and of 2.
- A choice, one in a submenu, and closing with nothing chosen each come back
  to the page, and the page takes presses again afterwards.
- On a Mac, the page still draws while the menu's loop runs, and Blitz holds
  nothing borrowed when it does.
- On an iPhone, the finger that held the page does not also choose an item as
  it lifts, and the unseen button is gone once the menu is.

CI lints neither target: its runners are Linux, and the two need only
`rustup target add` for a clippy lane of `unit-native`.

**After that.** `MenuButton`, `Select`, dialogs and action sheets are unit's
wherever the page is; each could be presented the same way. A menu's row
heights come from the density and not the theme, so an `ios` menu's rows are
unit's touch rows.

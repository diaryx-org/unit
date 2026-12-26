---
title: A gooey look
part_of: '[Tasks](/docs/tasks/tasks.md)'
created: 2026-10-21
status: open
---
# A gooey look

**Where.** The branch `gooey-look` (5cb9a2c), taken out of `unit-styling`
again by 4cac29e: a `Look::Gooey` on `UnitRoot`, and a segmented control
that draws its choice through it.

**What it was.** `UnitRoot` puts an SVG filter in the page, a blur and then
an alpha edge (`feGaussianBlur` 4, `feColorMatrix` alpha ×20 −9), and a
segmented control draws its choice and a smaller drop through it, behind
its segments, at the choice's share of the width (the segments equal, a
grid of `1fr` columns). On a change the choice springs to the new segment
(`linear()`, 420 ms) and the drop follows (700 ms), stretching from it and
rejoining it. It drew on Blitz with diaryx-org/blitz's `leaf` (color
matrices and `--blitz-filter`, #10 and #11), smoothly, light and dark, at
both densities, with an SSR test and a Blitz layout test.

**Why it waits.** Tried in the gallery on 2026-10-21: smooth, but neither
familiar nor comparable to the libraries it was after, liquid-gooey's
Morph and Move or Apple's Liquid Glass. A drop chasing a pill is not what
those do: liquid-gooey's surface trails the moving element as one body
with a velocity stretch and a droplet tail, on springs it drives itself;
Liquid Glass melds glass shapes, refracting what is under them. Before
another try, a reference to match frame by frame, then the motion first.

**What is in place for it.** The renderer side stays: `vello-gpu`
draws a blur followed by color matrices, and an SVG `<filter>` named by
`--blitz-filter` (`FORK.md` in diaryx-org/blitz). Glass that melds needs
more: the merged shape as a backdrop's mask, which vello_gpu does not
draw.

**Since, 2026-12-11.** One pane refracts: `Glass` is frosted by
`backdrop-filter` and bent at its rim by the fork's `--blitz-glass`
(`Shape::glass_lens`), and `gallery/examples/shot.rs` draws the gallery
into a PNG to judge it by.

**And they meld.** `GlassGroup`'s panes are one body where they near
(`--blitz-glass-group`, `Shape::glass_meld`): the gallery's bar pours a
menu out of itself (since 2026-12-12 unit's own menu, below) and its dock
takes a button in, on the theme's own motion. `UNIT_SHOT_PRESS` and `UNIT_SHOT_AFTER` draw a moment part-way
through.

**And against a reference, 2026-12-11.** A recording of iOS 26's menu
opening from a bar's button, stepped frame by frame: the button lights and
swells under the finger, becomes a drop that falls from where it was with a
tail back to it, round and tall, its rows blurred, then swells past the
menu's size and settles; shut, the drop returns and joins the button as it
comes back. The gallery's glass menu was first drawn to match in a
stylesheet of its own (`gallery-pour`): keyframes that moved, scaled and
rounded one pane, in a group with its button.

**And it is unit's own menus', 2026-12-12.** Where a theme's floats are glass
(`Shape::glassy`, so `Theme::glass()` and any theme `.with_glass()`), and not
in a terminal's cells, every menu pours: one opened by a `MenuButton` or a
`Select` out of the button's own box, one opened by `Unit::open_menu` out of
a square of `above` over `at` (or, with no `above`, a row's height round the
point: a context menu), one opened by `Unit::open_menu_out_of` out of the box
it names, and a submenu out of its row. A level starts drawn as that box,
round at its ends (`--unit-pour-*` on the level, `unit-pour-out` in
`style.rs`), and swells into its place on the theme's own spring
(`--unit-ease`, `--unit-motion-enter`: `Motion::GLASS`'s is the recording's),
its rows a blur until it is there; shut, the drawing of it kept while it goes
(`unit-leaving`) draws back into the box (`unit-pour-in`) and is hidden when
it has. A page that asks for less motion has none of it, the durations being
0. While a level pours its rows take no pointer (`layer.rs`, `pouring`): it
is drawn over the row or the button just pressed. The gallery's Glass card
opens unit's menu from its button, and `gallery-pour` is gone.

**And a neck joins them.** The menu is in the page's overlay, so it cannot be
one `GlassGroup` with its button; the overlay holds a group of its own
instead. Each level is in a box the overlay's size (`unit-menu-body`) that is
a group of glass where menus pour, and while a level opened by a control
pours, the control's shape is in the group with it (`unit-menu-control`): a
pane with no tint and nothing in it, on the control's measured box with the
control's corners, or on the pane of glass that is the button's face where it
sits in one. Blitz draws the two as one body, so the menu leaves the button
by a neck and comes back to it by one; the shape is drawn away into its
middle as the menu parts from it (`unit-pour-part`), is not there while the
menu rests, and returns for the pour home (`unit-pour-join`). A body of glass
lights its own rim, and a browser has the level's edge as an inset shadow.
A menu out of a point or a row has no such shape. At rest the menu stands
`MENU_GAP` clear of the control, or of the pane or bar the control sits in,
so two panes of glass do not touch.

What that is not, beside the gallery's first: the menu rests under its
button (or over it) where a menu always has, not on top of it, so the real
button stays where it is and is seen again as the shape over it draws away;
the path is the straight one from the button's box to the menu's on the
theme's spring, where the gallery's keyframes dropped it 40px and brought it
back; and a pane of a body has one radius for its corners, so a level scaled
more one way than the other is a little squarer as a drop than its corners
ask (it starts just inside a pill for that).

**And the choice is a lens, 2026-12-21.** What was still open here: the
choice of a segmented control or a tab bar, a switch's knob and a slider's
thumb lift into one pane of glass over the control, which stretches with its
speed (`src/lens.rs`). Its springs and sizes are UiUi's
(github.com/ktiays/UiUi, MIT). It moves on springs unit steps itself, since a
CSS transition sent elsewhere part-way loses its speed. `UNIT_SHOT_HOLD`,
`UNIT_SHOT_DRAG` and a small `UNIT_SHOT_AFTER` draw it part-way.

What UiUi's has and this does not:

- Some of the material: a pane's shadow that takes the colour of what is under
  it, and a face whose lightest and darkest are held apart by the theme.
- A tab bar's resting pill: unit's tab at rest is its colour alone.

**And a frame clock, 2026-12-21.** A host that knows its window's frames gives
them to unit (`Unit::set_frames`), and what unit steps itself steps in each:
Blitz's `next_frame` (diaryx-org's fork) runs the step before the frame is
laid out, so it is drawn in that frame. In the gallery's window at 120 Hz the
lens stepped every 8 ms (2026-12-21), where the sleep gave 16 at best. An app
that gives no frames keeps the sleep.

**And more of the material, and the lens's labels, 2026-12-21.** `--blitz-glass`
takes three more numbers (diaryx-org's Blitz): a rim whose outermost line
shows what the glass is about to cover, the colour round a pane bleeding into
it, and a hairline that shows clear glass on a page as pale as its light.
What is under a pane is frosted more, and its darkest lifted, so that a label
over a dark cover is read. A place under the lens is a copy of its label in
the accent, up to 16% larger, and the label itself is cut away there
(`LensLabel`). And the lens is placed by a transform: Blitz lays out to whole
pixels, each edge by itself, and a lens placed by `left` and `width` went in
steps and trembled as it slowed.

**And UiUi's material, 2026-12-26.** `Shape::glass_lens` names one of the
materials Blitz draws (`regular`, by day or by night), and a lens is `control`
or `slider` at its lift: UiUi's own recipes, with the shadow that takes the
colour under it and the face held apart by the theme that this lacked. `Glass`
has a `clear` one. A tab bar of glass is UiUi's 62 high and 86 to a place, a
dialog under a finger its alert, and `Alert` one with as many buttons as it
has answers. The gallery's kit (`UNIT_PAGE=kit`, `gallery/src/kit.rs`) is the
page to compare by. What still differs: the blur has one strength mixed with
the sharp page, where UiUi's has several; and a browser draws CSS's frost alone.

None of it has been tried under a finger on a phone.

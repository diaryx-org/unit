---
title: unit on iOS
part_of: '[Tasks](/docs/tasks/tasks.md)'
status: open
created: 2026-10-20
---
# unit on iOS

**Where.** The gallery. diaryx-org/blitz's `examples/ios-a11y` runs a Blitz
page on the iOS simulator with AccessKit's iOS adapter and the fork's
`patches/winit-uikit`, and checks it with XCUITest: the way to run the
gallery there.

**What.** unit is built for a finger: it acts on pointer events and
`click`, which Blitz sends for a finger as for the mouse (it sends a finger
no mouse events); its touch density draws 44-point targets; a menu keeps
inside a phone's width. The gallery's tests tap with a finger's pointer id,
and a 390-point page was looked at on the Mac. None of it has run on a
phone. What may differ there:

- A **drag** on a slider may pan the page instead (a sheet's title bar
  sets `touch-action: none` for its drag; a slider does not yet): Blitz takes a finger's
  move as a pan unless something stops it, and unit's `touch-action` is not
  set.
- A **long press** opens a `ContextMenu` once the host gives unit a sleep
  (`Unit::set_timer`), as the gallery's tests do with a thread; that it
  fires on a phone, and is not taken for a scroll, is unchecked.
- The **soft keyboard** comes up for a real `<input>` only if Blitz on iOS
  asks for it when the field is focused.
- A **`CodeField`** gets a keyboard of letters, and no code from Messages
  or Mail on the QuickType bar. Safari reads its `inputmode` and
  `autocomplete="one-time-code"`; Blitz reads neither. winit-uikit's view
  is a `UIKeyInput` with no `keyboardType` or `textContentType`, and
  blitz-shell enables the IME with no `ImePurpose`. The fork's
  winit-uikit would need to answer `.numberPad` and `.oneTimeCode`, set
  by the focused input. Whether iOS offers a code to a view that is only
  a `UIKeyInput`, and not a `UITextInput`, is unchecked. A code that does
  arrive comes through `insertText:` as one string, and the field keeps
  its digits.
- **VoiceOver** reads the AccessKit tree, and presses through blitz-shell's
  click (both seen in `examples/ios-a11y`); that each control's state
  (ticked, pressed, a value) is read out is unchecked.

**In a phone's browser, 2026-12-11.** The gallery drawn by Blitz in a canvas
(`gallery/blitz`) was used on an iPhone, and then by emulated touches in
headless Chromium over the DevTools protocol, which is a way to try a
finger with no phone: taps, drags and holds at known places, the page
scrolled by the wheel so the places are the same each run (a device scale
of 1: at 2 the canvas kept a scale of 1 and every press landed elsewhere).

- A **drag** on a slider stopped after a few pixels, and a list scrolled in
  fits: the browser took each for a pan of the page and cancelled it. The
  page's canvas is `touch-action: none` now, and a slider drags and a list
  scrolls. The slider's own `touch-action: pan-y` was already right.
- The **soft keyboard** did not come up: the fork's winit-web raised one
  only for a request made inside a tap, and Blitz asks as the finger goes
  down. It keeps the request for when the finger lifts now, and a focused
  field pressed again asks again (diaryx-org/blitz). unit patches winit-web
  from the fork, which it did not.
- A **long press** and a **toast's buttons** work by touch there. What they
  did was said only at the page's head, out of sight on a phone: the
  gallery says it over the top of the window too.
- **Pictures** carried in their own addresses drew as nothing: the canvas
  build has no `net`, and takes `data-uri` now.
- A **bar** in a theme whose bars float (Glass) took the safe area inside
  itself, a pill twice its height: it stands clear of it instead.
- On the phone itself a slider still stopped: a finger drifts off a rail a
  few points tall, and Blitz sends its moves to whatever it is over, where
  a browser keeps them for what it went down on. A slider now takes the
  window's pointer once a press sets off along it, and Blitz lets a touch
  that sets off across a `pan-y` element drag for its whole length.
- The keyboard still did not come up there, though the hidden textarea took
  the focus in Chromium: the request is now answered in the finger's
  `touchend` rather than its `pointerup`. Unchecked on a phone as this is
  written.
- `UnitRoot` draws at the device's own density unless told
  (`Density::detected`).
- The keyboard does come up there, answered at the `touchend`.
- A box that scrolls itself lost its drag as the finger left it, and the
  page scrolled instead: Blitz decides what a touch may pan where it began,
  and the gallery's box keeps the window's pointer while it is dragged. Let
  go while moving, its lines go on and spring back from an end
  (`scroll::frames`, `scroll::now`, with the `Tracker` and `Glide` there
  were).
- Under a phone browser's own bars: a page in a Safari tab (iOS 26) is
  given the window between the bars, 393 by 695 of a screen 393 by 852, and
  no safe area; a canvas made taller is not drawn past it, nor is anything
  the browser draws itself, laid in the page or fixed to the window. Safari
  colors its bars from the page: the top from its background, the bottom
  from what is fixed to its foot. So the page behind the canvas takes the
  gallery's own background, by day and by night, as the gallery is shown.
  Added to the Home Screen the page does reach the edges; the safe area
  there is measured and told to unit, which is as yet only seen to draw
  edge to edge, not checked piece by piece. (The menu seen under a pane of
  glass was the gallery's own, declared before the pane.)

**Done when.** The gallery runs on an iPhone and an iPad simulator, each
component is used by touch and with VoiceOver, and what does not work has a
fix or a task.

//! Every component's styles. Colours, sizes, corners, edges and shadows are
//! the theme's custom properties (`theme.rs`) and nothing else, so a theme
//! restyles them all. What is still written here in pixels is what a
//! density decides, not a theme: a menu row's height, a checkbox's size.
//!
//! Written for what Blitz lays out as a browser does: flexbox, absolute
//! positions by `left`/`top`/`right`/`bottom`, attribute selectors, `:hover`
//! — not `inset` or `calc()`. Transitions and keyframes Blitz runs as a
//! browser does, on its own clock; every keyframe names both its ends,
//! which Blitz's Stylo needs to draw the frames between. A menu's rows and
//! separators have fixed heights, the ones `menu::Sizes` computes its
//! geometry by, for each density.

pub const CSS: &str = r#"
.unit-root { font-family: var(--unit-font); font-size: var(--unit-font-size);
             color: var(--unit-text); background: var(--unit-bg); outline: none;
             line-height: 1.35; }
/* unit's own elements and what is in them, not the page's: a host's editor
   under the root lays out by the box model it chose. */
.unit-root [class*="unit-"], .unit-root [class*="unit-"] *,
.unit-root [class*="unit-"]::before, .unit-root [class*="unit-"]::after { box-sizing: border-box; }
.unit-focused, [data-unit-focused] { outline: var(--unit-focus-ring) solid var(--unit-focus); outline-offset: 1px; }

/* The overlay */
.unit-layer { position: fixed; left: 0; top: 0; right: 0; bottom: 0; z-index: 100;
              pointer-events: none; white-space: nowrap; }
.unit-backdrop, .unit-menu, .unit-dialog, .unit-toast { pointer-events: auto; }
.unit-backdrop { position: absolute; left: 0; top: 0; right: 0; bottom: 0; }
.unit-backdrop.unit-scrim { background: var(--unit-scrim); }

/* Menus: rows and separators the heights menu::Sizes says */
.unit-menu { position: absolute; padding: 5px 0; font-size: 13px;
             background: var(--unit-float); color: var(--unit-text);
             border: var(--unit-float-edge) solid var(--unit-float-line); border-radius: var(--unit-radius-float);
             box-shadow: var(--unit-float-rim), var(--unit-float-shadow);
             -webkit-backdrop-filter: var(--unit-float-filter); backdrop-filter: var(--unit-float-filter);
             --blitz-glass: var(--unit-float-lens); }
.unit-item { display: flex; height: 24px; line-height: 24px; margin: 0 var(--unit-menu-inset); padding: 0 8px 0 0;
             border-radius: var(--unit-radius-small); }
.unit-item.hot { background: var(--unit-menu-hot); color: var(--unit-menu-hot-text); }
.unit-item.off { color: var(--unit-dim); }
.unit-item.danger { color: var(--unit-danger); }
.unit-item.danger.hot { background: var(--unit-menu-hot-danger); color: var(--unit-menu-hot-danger-text); }
.unit-item .unit-svg { flex: none; align-self: center; margin-right: 6px; }
/* A dot of colour in an icon's place: a 10px circle in the icon's box. */
.unit-item-dot { display: flex; flex: none; align-self: center; align-items: center; justify-content: center;
                 width: 16px; height: 16px; margin-right: 6px; }
.unit-item-dot > span { display: block; width: 10px; height: 10px; border-radius: 5px; }
.unit-cell .unit-item-dot { width: 18px; height: 18px; margin-right: 0; }
.unit-root[data-density="cell"] .unit-cell .unit-item-dot { display: none; }
.unit-tick { width: 20px; flex: none; text-align: center; }
/* A label longer than the menu is wide is cut short. */
.unit-label { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.unit-key { flex: none; padding-left: 18px; color: var(--unit-dim); }
.unit-item.hot .unit-key { color: inherit; }
/* A tick and a submenu's arrow are icons in a column of their own: no gap after them. */
.unit-tick .unit-svg, .unit-key .unit-svg { margin-right: 0; }
.unit-sep { height: 9px; padding: 4px 10px; }
.unit-item.unit-header { color: var(--unit-dim); font-size: 0.85em; font-weight: 600; }
/* A submenu with no room beside its parent stands over it, from the row that
   opened it down: it begins with that row's label, the way back, and the
   parent under it is dimmed. */
.unit-item.unit-menu-back { font-weight: 600; }
.unit-menu.unit-under > .unit-menu-rows { opacity: 0.55; }
.unit-rule { height: 1px; background: var(--unit-separator); }
/* A palette: items side by side, each an icon over a short label, the
   height menu::Sizes says. A ticked one wears the selection's colour. */
.unit-palette { display: flex; height: 44px; margin: 0 var(--unit-menu-inset); gap: 2px; }
.unit-cell { display: flex; flex: 1 1 0; min-width: 0; flex-direction: column; align-items: center;
             justify-content: center; gap: 3px; font-size: 11px; line-height: 1.2;
             border-radius: var(--unit-radius-small); }
.unit-cell.on { background: var(--unit-selection); color: var(--unit-text); }
.unit-cell.off { color: var(--unit-dim); }
.unit-cell.danger { color: var(--unit-danger); }
.unit-cell.hot { background: var(--unit-menu-hot); color: var(--unit-menu-hot-text); }
.unit-cell.danger.hot { background: var(--unit-menu-hot-danger); color: var(--unit-menu-hot-danger-text); }
/* A label too long for its cell is cut short inside it, with room either
   side: two labels never touch. */
.unit-cell-label { display: block; max-width: 100%; padding: 0 6px; white-space: nowrap;
                   overflow: hidden; text-overflow: ellipsis; }
.unit-root[data-density="touch"] .unit-palette { height: 64px; }
/* Words alone: an item's height, its cells a segmented choice. */
.unit-palette.plain { height: 24px; }
.unit-palette.plain .unit-cell { font-size: inherit; line-height: 1; }
.unit-root[data-density="touch"] .unit-palette.plain { height: 44px; }
.unit-root[data-density="touch"] .unit-cell { gap: 5px; font-size: 13px; }
.unit-root[data-density="cell"] .unit-palette { height: 24px; margin: 0; gap: 0; }
.unit-root[data-density="cell"] .unit-palette.plain { height: 24px; }
.unit-root[data-density="cell"] .unit-cell { flex-direction: row; font-size: inherit; line-height: 24px; }
.unit-root[data-density="cell"] .unit-cell .unit-svg { display: none; }
.unit-root[data-density="touch"] .unit-menu { padding: 6px 0; font-size: 17px; }
.unit-root[data-density="touch"] .unit-item { height: 44px; line-height: 44px; }
.unit-root[data-density="touch"] .unit-tick { width: 28px; }
.unit-root[data-density="touch"] .unit-sep { height: 13px; padding: 6px 12px; }
.unit-root[data-density="cell"] { line-height: 24px; }
.unit-root[data-density="cell"] .unit-menu { padding: 23px 0; font-size: inherit; border-radius: 0; box-shadow: none; }
.unit-root[data-density="cell"] .unit-item { height: 24px; line-height: 24px; margin: 0; padding: 0 10px 0 0; border-radius: 0; }
.unit-root[data-density="cell"] .unit-tick { width: 20px; }
.unit-root[data-density="cell"] .unit-key { padding-left: 20px; }
.unit-root[data-density="cell"] .unit-sep { height: 24px; padding: 11px 10px; }

/* The overlay's dialog */
.unit-dialog-place { position: absolute; left: 0; top: 0; right: 0; bottom: 0;
                     flex-direction: column; align-items: center; justify-content: center;
                     padding: 16px; }
.unit-root[data-density="cell"] .unit-dialog-place { justify-content: flex-start; }
/* A finger on a scrim scrolls nothing under it. */
.unit-backdrop, .unit-modal-place, .unit-menu { touch-action: none; }
/* A modal's content scrolls itself, and not on into the page when it ends. */
.unit-modal-scroll { overscroll-behavior: contain; touch-action: pan-x pan-y; }
.unit-dialog { width: 380px; max-width: 100%; padding: 16px 18px 14px; white-space: normal;
               background: var(--unit-float); color: var(--unit-text);
               border: var(--unit-float-edge) solid var(--unit-float-line); border-radius: var(--unit-radius-float);
               box-shadow: var(--unit-float-rim), var(--unit-float-shadow);
               -webkit-backdrop-filter: var(--unit-float-filter); backdrop-filter: var(--unit-float-filter);
             --blitz-glass: var(--unit-float-lens); }
.unit-dialog-title { font-family: var(--unit-heading-font); font-weight: var(--unit-heading-weight); margin-bottom: 6px; }
.unit-dialog-message { margin-bottom: 10px; }
.unit-dialog .unit-input { margin: 4px 0 14px; }
.unit-dialog-buttons { display: flex; gap: 8px; justify-content: flex-end; margin-top: 12px; }
/* An alert's buttons are one over another where there are more than two, or
   where their words do not fit side by side. */
.unit-alert { width: 320px; }
.unit-alert .unit-dialog-buttons { flex-wrap: wrap; }
.unit-alert .unit-dialog-buttons.unit-stacked { flex-direction: column; align-items: stretch; }
.unit-dialog-message.unit-alone { color: inherit; }
/* Of glass and under a finger, a dialog is iOS 26's alert: its words start at
   the left, and its buttons are capsules that share the width. */
.unit-root[data-glass][data-density="touch"] .unit-dialog { box-sizing: border-box; width: 320px; border-radius: 34px;
    padding: 22px calc(16px - var(--unit-float-edge)) calc(16px - var(--unit-float-edge)); }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-dialog-title { margin: 0 14px 6px; font-size: 17px; line-height: 22px; font-weight: 600; }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-dialog-message { margin: 0 14px; font-size: 15px; line-height: 20px; color: var(--unit-dim); }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-dialog-message.unit-alone { font-size: 17px; line-height: 22px; color: var(--unit-text); }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-input { margin: 14px 0 0; width: 100%; box-sizing: border-box; }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-dialog-buttons { justify-content: flex-start; gap: 8px; margin-top: 20px; }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-button { flex: 1 0 40%; box-sizing: border-box; height: 48px; padding: 0 12px;
    border-radius: 24px; font-size: 17px; font-weight: 500; white-space: nowrap; }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-button:not(.unit-primary) { background: var(--unit-glass-fill); }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-stacked > .unit-button { flex: none; }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-button.unit-primary { font-weight: 600; }
.unit-root[data-glass][data-density="touch"] .unit-dialog .unit-button.unit-danger { color: color-mix(in srgb, var(--unit-danger) 88%, var(--unit-text)); }
.unit-root[data-density="cell"] .unit-dialog { padding: 23px 20px; box-shadow: none; }
.unit-root[data-density="cell"] .unit-dialog-title { margin-bottom: 0; }
.unit-root[data-density="cell"] .unit-dialog-message { margin: 24px 0 0; }
.unit-root[data-density="cell"] .unit-dialog .unit-input { margin: 24px 0 0; }
.unit-root[data-density="cell"] .unit-dialog-buttons { gap: 20px; margin-top: 24px; }
.unit-field { line-height: var(--unit-control-height); white-space: pre; overflow: hidden; }
.unit-field.all { background: var(--unit-selection); }
.unit-caret { display: inline-block; width: 1px; height: 16px; vertical-align: middle;
              background: var(--unit-text); }
.unit-field.all .unit-caret { width: 0; }
.unit-placeholder { color: var(--unit-dim); }

/* The overlay's action sheet */
.unit-actions-place { position: absolute; left: 0; top: 0; right: 0; bottom: 0;
                      flex-direction: column; justify-content: flex-end; align-items: center;
                      padding: 16px 8px 8px; pointer-events: none; }
.unit-actions { display: flex; flex-direction: column; gap: 8px; width: 100%; max-width: 480px;
                white-space: normal; pointer-events: auto; }
.unit-actions-group { display: flex; flex-direction: column; overflow: hidden;
                      background: var(--unit-float); border-radius: var(--unit-radius-float);
                      border: var(--unit-float-edge) solid var(--unit-float-line);
                      box-shadow: var(--unit-float-rim), var(--unit-float-shadow);
                      -webkit-backdrop-filter: var(--unit-float-filter); backdrop-filter: var(--unit-float-filter);
             --blitz-glass: var(--unit-float-lens); }
.unit-actions-head { padding: 12px 16px; text-align: center; color: var(--unit-dim);
                     font-size: 0.85em; border-bottom: 1px solid var(--unit-separator); }
.unit-actions-title { font-weight: 700; }
.unit-action, .unit-actions-cancel { display: flex; align-items: center; justify-content: center;
                gap: 8px; min-height: 44px; padding: 0 16px; margin: 0; width: 100%;
                font-family: inherit; font-size: inherit; color: var(--unit-accent);
                background: transparent; border: none; border-top: 1px solid var(--unit-separator); }
.unit-actions-head + .unit-action, .unit-actions-group > .unit-action:first-child { border-top: none; }
.unit-action.danger { color: var(--unit-danger); }
.unit-action.off { color: var(--unit-dim); }
.unit-action:hover, .unit-actions-cancel:hover { background: var(--unit-control-hover); }
.unit-actions-cancel { font-weight: 700; background: var(--unit-float);
                       border: var(--unit-float-edge) solid var(--unit-float-line); border-radius: var(--unit-radius-float);
                       box-shadow: var(--unit-float-rim), var(--unit-float-shadow);
                       -webkit-backdrop-filter: var(--unit-float-filter); backdrop-filter: var(--unit-float-filter);
             --blitz-glass: var(--unit-float-lens); }
.unit-action.hot, .unit-actions-cancel.hot { background: var(--unit-accent); color: var(--unit-accent-text); }
.unit-action.danger.hot { background: var(--unit-danger-face); color: var(--unit-accent-text); }
.unit-root[data-density="cell"] .unit-actions-place { justify-content: flex-start; padding: 72px 20px 24px; }
.unit-root[data-density="cell"] .unit-actions { gap: 24px; }
.unit-root[data-density="cell"] .unit-actions-group { border-radius: 0; padding-bottom: 23px; }
.unit-root[data-density="cell"] .unit-actions-head { padding: 23px 20px 24px; font-size: inherit; border-bottom: 0; }
.unit-root[data-density="cell"] .unit-action, .unit-root[data-density="cell"] .unit-actions-cancel {
    min-height: 24px; height: 24px; border-top: 0; border-radius: 0; }

/* Toasts */
.unit-toasts { position: absolute; left: 0; right: 0; bottom: 16px; display: flex;
               flex-direction: column; align-items: center; gap: 8px; }
.unit-toast { display: flex; align-items: center; gap: 8px; padding: 6px 6px 6px 14px;
              max-width: 90%; white-space: normal;
              background: var(--unit-float); color: var(--unit-text);
              border: var(--unit-float-edge) solid var(--unit-float-line); border-radius: var(--unit-radius-float);
              box-shadow: var(--unit-float-rim), var(--unit-float-shadow);
              -webkit-backdrop-filter: var(--unit-float-filter); backdrop-filter: var(--unit-float-filter);
             --blitz-glass: var(--unit-float-lens); }
.unit-toast-message { flex: 1; }
/* A toast's tone is its edge, drawn whether or not the theme draws edges. */
.unit-toast.unit-success { border: 1px solid var(--unit-success); }
.unit-toast.unit-warning { border: 1px solid var(--unit-warning); }
.unit-toast.unit-danger { border: 1px solid var(--unit-danger); }

/* Buttons */
.unit-button { display: inline-flex; align-items: center; justify-content: center; gap: 6px;
               height: var(--unit-control-height); padding: 0 12px; margin: 0;
               font-family: inherit; font-size: inherit; line-height: 1; white-space: nowrap;
               color: var(--unit-text); background: var(--unit-control);
               border: var(--unit-edge) solid var(--unit-border); border-radius: var(--unit-radius);
               box-shadow: var(--unit-control-shadow); }
/* Hover, on what is not disabled: `:where()` adds nothing to a selector's
   weight, so a face below still wins over the hover above it. */
.unit-button:hover:where(:not([disabled])) { background: var(--unit-control-hover); }
.unit-button.unit-primary { background: var(--unit-accent); color: var(--unit-accent-text);
                            border-color: var(--unit-accent); }
.unit-button.unit-danger { background: var(--unit-danger-face); color: var(--unit-accent-text);
                           border-color: var(--unit-danger-face); }
/* A face in the accent's or the danger's colour keeps it under the pointer,
   let a little of what is behind through: whatever colours the theme gives. */
.unit-button.unit-primary:hover:where(:not([disabled])),
.unit-button.unit-danger:hover:where(:not([disabled])) { opacity: 0.86; }
.unit-button.unit-ghost { background: transparent; border-color: transparent; box-shadow: none; }
.unit-button.unit-ghost:hover:where(:not([disabled])) { background: var(--unit-control-hover); }
/* Words in the accent and nothing round them, as a link in a line is: Show
   All, Learn More. Underlined under the pointer. */
.unit-button.unit-link { padding: 0 2px; color: var(--unit-accent);
                         background: transparent; border-color: transparent; box-shadow: none; }
.unit-button.unit-link:hover:where(:not([disabled])) { background: transparent; text-decoration: underline; }
.unit-button.unit-icon { width: var(--unit-control-height); padding: 0; flex: none; }
.unit-svg { flex: none; }
.unit-ink-dim { color: var(--unit-dim); }
.unit-ink-accent { color: var(--unit-accent); }
.unit-ink-accent-text { color: var(--unit-accent-text); }
.unit-ink-danger { color: var(--unit-danger); }
.unit-button[disabled] { color: var(--unit-dim); box-shadow: none; }
.unit-file-button { position: relative; display: inline-flex; vertical-align: middle; }
.unit-file-button > .unit-button { pointer-events: none; }
.unit-file-button:hover > .unit-button:where(:not(.unit-face-disabled)) { background: var(--unit-control-hover); }
.unit-file-button:hover > .unit-button.unit-primary:where(:not(.unit-face-disabled)) { background: var(--unit-accent); opacity: 0.86; }
.unit-file-button:hover > .unit-button.unit-danger:where(:not(.unit-face-disabled)) { background: var(--unit-danger-face); opacity: 0.86; }
.unit-file-button:hover > .unit-button.unit-ghost:where(:not(.unit-face-disabled)) { background: var(--unit-control-hover); }
.unit-button.unit-face-disabled { color: var(--unit-dim); box-shadow: none; }
/* The renderer's own file input, unseen over the face: a press lands on it.
   Blitz draws its own parts inside it, which are hidden. */
.unit-file-input { position: absolute; left: 0; top: 0; right: 0; bottom: 0; width: 100%; height: 100%;
                   margin: 0; padding: 0; border: 0; opacity: 0; cursor: pointer; font-size: 0; }
.unit-file-input:disabled { cursor: default; }
.unit-file-input > * { display: none; }
/* A toggle is often one glyph, B or I: never narrower than it is tall. */
.unit-toggle { min-width: var(--unit-control-height); }
.unit-toggle.on { background: var(--unit-selection); border-color: var(--unit-accent); }
.unit-toggle.on:hover:where(:not([disabled])) { background: var(--unit-selection); opacity: 0.86; }
.unit-select { justify-content: space-between; padding: 0 8px 0 10px; min-width: 120px; }
.unit-select-label { flex: 1; text-align: left; padding-right: 10px; }
.unit-select-arrows { color: var(--unit-dim); }

/* Checkbox, switch, radios, segments */
.unit-check, .unit-switch { display: flex; align-items: center; gap: 8px;
                            min-height: var(--unit-control-height); }
.unit-check-box { display: flex; align-items: center; justify-content: center; flex: none;
                  width: 16px; height: 16px; font-size: 12px; line-height: 1;
                  color: var(--unit-accent-text); background: var(--unit-field);
                  border: var(--unit-field-edge) solid var(--unit-border); border-radius: var(--unit-radius-small);
                  box-shadow: var(--unit-control-shadow); }
.unit-check.on .unit-check-box { background: var(--unit-accent); border-color: var(--unit-accent); }
.unit-check.off, .unit-switch.off, .unit-slider.off { color: var(--unit-dim); }
.unit-switch-label { flex: 1; min-width: 0; overflow-wrap: anywhere; }
.unit-switch-track { display: flex; position: relative; flex: none; padding: 2px;
                     width: var(--unit-switch-width); height: var(--unit-switch-height);
                     background: var(--unit-border); border-radius: var(--unit-pill); }
.unit-switch.on .unit-switch-track { background: var(--unit-switch-on); }
/* The knob slides across rather than jumping. */
.unit-switch.on .unit-switch-knob { transform: translateX(var(--unit-switch-travel)); }
.unit-switch-knob { width: var(--unit-switch-knob); height: var(--unit-switch-knob-height); border-radius: var(--unit-pill); background: #ffffff;
                    box-shadow: var(--unit-raised-shadow); }
/* The lens (lens.rs): what stands in for a knob, a thumb or a chosen face
   while it is pressed or on its way. The face it was is behind the labels
   and the glass over them, both unseen until then, and the control's own
   face unseen meanwhile. A browser draws the glass without its bend. */
.unit-lens, .unit-lens-face { position: absolute; left: 0; top: 50%; width: 1px; height: 1px;
                              visibility: hidden; pointer-events: none; }
.unit-lens.lit, .unit-lens-face.lit { visibility: visible; }
/* What the lens shows of a label, in the place of it. */
.unit-lens-copy { display: flex; position: absolute; left: 0; top: 0; right: 0; bottom: 0; pointer-events: none; }
.unit-segment > .unit-lens-copy { padding: 2px 0; }
.unit-lens-knob { background: #ffffff; box-shadow: var(--unit-raised-shadow); }
.unit-lens-segment { background: var(--unit-raised); box-shadow: var(--unit-raised-shadow); }
.unit-switch.lit .unit-switch-knob, .unit-slider-thumb.lit { visibility: hidden; }
.unit-segmented.lit .unit-segment.on .unit-segment-face,
.unit-segmented.lit .unit-segment:hover .unit-segment-face,
.unit-lens-copy .unit-segment-face { background: transparent; box-shadow: none; }
/* Until a drag begins the page may still scroll under the finger. */
.unit-switch, .unit-segmented { touch-action: pan-y; }
.unit-drag-field { position: fixed; left: 0; top: 0; right: 0; bottom: 0; z-index: 1000;
                   touch-action: none; pointer-events: none; }
.unit-drag-field.on { pointer-events: auto; }
/* A navigation stack. Its places are clipped only while they slide, and have
   no transform at rest: what is in one may then reach past it. */
.unit-nav { position: relative; width: 100%; height: 100%; }
.unit-nav.moving { overflow: hidden; }
/* Sideways, a finger is the stack's; up and down, the page's. */
.unit-nav.swipes { touch-action: pan-y; }
.unit-nav-place { position: absolute; left: 0; top: 0; right: 0; bottom: 0; background: var(--unit-bg); }
/* Not `display: none`, under which Blitz forgets how far a thing was scrolled. */
.unit-nav-place.kept { visibility: hidden; }
.unit-nav-place[aria-hidden] { pointer-events: none; }
.unit-nav-place.over { box-shadow: 0 0 12px rgba(0, 0, 0, 0.04); }
.unit-nav-dim { display: none; position: absolute; left: 0; top: 0; right: 0; bottom: 0; z-index: 1000;
                background: #000000; pointer-events: none; }
.unit-nav-place.under > .unit-nav-dim { display: block; }
.unit-radios { display: flex; flex-direction: column; gap: 4px; }
.unit-radios.unit-row { flex-direction: row; gap: 14px; }
.unit-radio { display: flex; align-items: center; gap: 8px; min-height: var(--unit-control-height); }
.unit-radio-ring { display: flex; align-items: center; justify-content: center; flex: none;
                   width: 16px; height: 16px; border-radius: 8px;
                   background: var(--unit-field); border: var(--unit-field-edge) solid var(--unit-border);
                   box-shadow: var(--unit-control-shadow); }
.unit-radio.on .unit-radio-ring { background: var(--unit-accent); border-color: var(--unit-accent); }
.unit-radio-dot { width: 6px; height: 6px; border-radius: 3px; background: transparent; }
.unit-radio.on .unit-radio-dot { background: var(--unit-accent-text); }
.unit-root[data-density="touch"] .unit-check-box,
.unit-root[data-density="touch"] .unit-radio-ring { width: 24px; height: 24px; border-radius: 12px; }
.unit-root[data-density="touch"] .unit-check-box { border-radius: var(--unit-radius-small); font-size: 16px; }
.unit-root[data-density="touch"] .unit-radio-dot { width: 10px; height: 10px; border-radius: 5px; }
.unit-segmented { display: inline-flex; position: relative; align-self: flex-start; max-width: 100%;
                  height: var(--unit-control-height); padding: 0 2px; gap: 2px;
                  background: var(--unit-track); border-radius: var(--unit-radius); }
/* A segment is the groove's whole height, which a press lands in; its face is
   drawn 2px in from the groove's edge. */
.unit-segment { display: flex; position: relative; min-width: 0; padding: 2px 0; }
.unit-segment-face { display: block; flex: 1; min-width: 0; padding: 0 10px; border-radius: var(--unit-radius-small);
                     line-height: calc(var(--unit-control-height) - 4px); text-align: center;
                     white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.unit-segment:hover .unit-segment-face { background: var(--unit-control-hover); }
.unit-segment.on .unit-segment-face { background: var(--unit-raised);
                                      box-shadow: var(--unit-raised-shadow); }

/* Swatches: colour circles, the chosen one ringed off from its neighbours */
.unit-swatches { display: flex; flex-wrap: wrap; gap: 8px; align-items: center;
                 border-radius: var(--unit-radius); }
.unit-swatch { width: 24px; height: 24px; border-radius: 12px; border: 2px solid;
               box-sizing: border-box; flex: none; }
.unit-swatch.on { outline: 2px solid var(--unit-accent); outline-offset: 2px; }
/* Under the pointer, the ring the chosen one has, in an edge's colour. */
.unit-swatches:not([aria-disabled]) .unit-swatch:not(.on):hover { outline: 2px solid var(--unit-border);
                                                                   outline-offset: 2px; }
.unit-swatch-action:hover { background: var(--unit-control-hover); }
.unit-swatch-action { display: flex; align-items: center; justify-content: center;
                      background: transparent; border: 1px solid var(--unit-border);
                      color: var(--unit-dim); font-size: 12px; font-weight: 600; }
.unit-root[data-density="touch"] .unit-swatch { width: 28px; height: 28px; border-radius: 14px; border-width: 3px; }
.unit-root[data-density="touch"] .unit-swatch-action { border-width: 1px; font-size: 14px; }

/* Stepper: − and + joined in one groove, as a segmented control's */
.unit-stepper { display: inline-flex; align-items: center; flex: none;
                height: var(--unit-control-height); padding: 2px; background: var(--unit-track);
                border-radius: var(--unit-radius); }
.unit-step { display: flex; align-items: center; justify-content: center; width: 32px;
             align-self: stretch; border-radius: var(--unit-radius-small); }
.unit-step:hover { background: var(--unit-control-hover); }
.unit-step.off { color: var(--unit-dim); opacity: 0.5; }
.unit-stepper-rule { width: 1px; align-self: stretch; margin: 6px 0; background: var(--unit-border); }
.unit-root[data-density="touch"] .unit-stepper { height: 32px; }
.unit-root[data-density="touch"] .unit-step { width: 46px; }

/* Slider: the thumb's and the stops' room inside its own box */
.unit-scrollbar:hover .unit-scrollbar-thumb { opacity: 0.85 !important; }
.unit-slider { position: relative; height: var(--unit-control-height); min-width: 120px; width: 100%;
               touch-action: pan-y; }
.unit-slider-rail { position: absolute; left: var(--unit-thumb-inset); right: var(--unit-thumb-inset); top: 0; bottom: 0; }
.unit-slider-line { position: absolute; left: 0; right: 0; top: 50%;
                    height: 4px; margin-top: -2px; border-radius: 2px;
                    background: var(--unit-track); }
.unit-slider-fill { position: absolute; left: 0; top: 50%; height: 4px; margin-top: -2px;
                    border-radius: 2px; background: var(--unit-accent); }
.unit-slider-thumb { position: absolute; top: 50%; width: var(--unit-thumb-width); height: var(--unit-thumb-height);
                     margin: calc(var(--unit-thumb-height) / -2) 0 0 calc(var(--unit-thumb-width) / -2);
                     border-radius: var(--unit-pill); background: #ffffff;
                     border: 1px solid var(--unit-separator); box-shadow: var(--unit-raised-shadow); }
.unit-slider-stops { position: absolute; left: var(--unit-thumb-inset); right: var(--unit-thumb-inset); top: 0; bottom: 0; display: flex; }
.unit-slider-stop { flex-basis: 0; height: 100%; }

/* Text */
.unit-text-field { display: flex; flex-direction: column; gap: 4px; }
.unit-field-label { font-weight: 500; }
.unit-input { display: block; width: 100%; height: var(--unit-control-height); padding: 0 8px; margin: 0;
              font-family: inherit; font-size: inherit; color: var(--unit-text);
              background: var(--unit-field); border: var(--unit-field-edge) solid var(--unit-border);
              border-radius: var(--unit-radius); box-shadow: var(--unit-control-shadow); }
.unit-textarea { height: auto; padding: 6px 8px; }

/* A one-time code: a cell for each digit, the field over them unseen, so a
   press anywhere on the cells lands in it */
.unit-code { position: relative; display: flex; align-self: flex-start; max-width: 100%; }
/* The cells give way together on a page too narrow for them: a 320-point
   phone's card holds six at their touch width only just not. */
.unit-code-cells { display: flex; gap: 8px; min-width: 0; }
.unit-code-cell { display: flex; align-items: center; justify-content: center; flex: 0 1 auto;
                  min-width: 0; width: 36px; height: 44px; font-size: 1.4em; font-weight: 500;
                  color: var(--unit-text); background: var(--unit-field);
                  border: var(--unit-field-edge) solid var(--unit-border); border-radius: var(--unit-radius);
                  box-shadow: var(--unit-control-shadow); }
.unit-code-cell.on { border-color: var(--unit-accent); outline: 2px solid var(--unit-focus); outline-offset: 0; }
.unit-code-cell .unit-caret { height: 1.1em; }
.unit-code.invalid .unit-code-cell { border-color: var(--unit-danger); }
.unit-code.invalid .unit-code-cell.on { outline-color: var(--unit-danger); }
.unit-code.off .unit-code-cell { color: var(--unit-dim); box-shadow: none; }
.unit-code-input { position: absolute; left: 0; top: 0; width: 100%; height: 100%;
                   padding: 0; margin: 0; border: none; font-size: 16px; opacity: 0;
                   background: transparent; }
.unit-root[data-density="touch"] .unit-code-cell { width: 42px; height: 52px; font-size: 1.5em; }
.unit-heading { margin: 0 0 6px; font-family: var(--unit-heading-font); font-weight: var(--unit-heading-weight); }
.unit-text { margin: 0 0 6px; }
.unit-text.dim, .unit-note { color: var(--unit-dim); }
.unit-note { font-size: 0.92em; margin-top: 4px; }

/* Choosing among: chips, tabs, a list, a disclosure */
.unit-chips { display: flex; align-self: stretch; flex-wrap: wrap; gap: 6px; }
.unit-chip { min-height: var(--unit-control-height); padding: 3px 10px; margin: 0; font-family: inherit; font-size: inherit;
             color: var(--unit-text); background: var(--unit-control);
             border: var(--unit-edge) solid var(--unit-border); border-radius: var(--unit-pill); white-space: nowrap;
             max-width: 100%; overflow: hidden; text-overflow: ellipsis;
             box-shadow: var(--unit-control-shadow); }
.unit-chip:hover { background: var(--unit-control-hover); }
.unit-chip.on { background: var(--unit-accent); color: var(--unit-accent-text);
                border-color: var(--unit-accent); }
/* The lit chip stays lit under the pointer, as a Primary button does. */
.unit-chip.on:hover { opacity: 0.86; }
/* A finger's chip is a control's height, as tall as a button beside it. */
.unit-root[data-density="touch"] .unit-chip { padding: 0 14px; min-height: var(--unit-control-height); }
.unit-chip.unit-marked { display: inline-flex; align-items: center; gap: 6px; }
.unit-chip-dot { width: 8px; height: 8px; border-radius: 4px; flex: none; }
.unit-chip-badge { font-size: 0.8em; padding: 0 6px; border-radius: var(--unit-pill);
                   background: var(--unit-control-hover); color: var(--unit-dim); }
.unit-chip.on .unit-chip-badge { background: transparent; color: inherit; }
.unit-tablist { display: flex; gap: 4px; border-bottom: 1px solid var(--unit-separator); }
/* A tab too long for the row gives way, its label cut short. */
.unit-tab { display: block; flex: 0 1 auto; min-width: 0; height: var(--unit-control-height);
            line-height: calc(var(--unit-control-height) - 2px); padding: 0 12px;
            white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
            color: var(--unit-dim); border-bottom: 2px solid transparent; }
.unit-tab:hover { color: var(--unit-text); }
.unit-tab.on { color: var(--unit-text); font-weight: 500; border-bottom-color: var(--unit-accent); }
.unit-tabpanel { padding-top: 12px; }
.unit-listbox { display: flex; flex-direction: column; padding: 4px; overflow: auto;
                background: var(--unit-control); border: var(--unit-edge) solid var(--unit-border);
                border-radius: var(--unit-radius); }
.unit-option { display: flex; align-items: center; min-height: var(--unit-control-height);
               padding: 0 8px; border-radius: var(--unit-radius-small); }
.unit-option:hover { background: var(--unit-control-hover); }
.unit-option.on { background: var(--unit-accent); color: var(--unit-accent-text); }
.unit-disclosure-title { display: flex; align-items: center; gap: 6px; width: 100%;
                         height: var(--unit-control-height); padding: 0; margin: 0; text-align: left;
                         font-family: inherit; font-size: inherit; font-weight: 600;
                         color: var(--unit-text); background: transparent; border: none; }
.unit-disclosure-arrow { width: 12px; color: var(--unit-dim); }
.unit-disclosure-body { padding: 4px 0 8px 18px; }

/* Rows in groups */
.unit-section { display: flex; flex-direction: column; gap: 6px; }
.unit-section-title { padding: 0 14px; font-size: 0.85em; color: var(--unit-dim); }
.unit-section-footer { padding: 0 14px; font-size: 0.85em; color: var(--unit-dim); }
.unit-section-body { display: flex; flex-direction: column; overflow: hidden;
                     background: var(--unit-surface); border: var(--unit-surface-edge) solid var(--unit-separator);
                     border-radius: var(--unit-radius-large); box-shadow: var(--unit-surface-shadow); }
.unit-section-body > * { border-top: 1px solid var(--unit-separator); }
.unit-section-body > *:first-child { border-top: none; }
.unit-section-body > *:not(.unit-row):not(.unit-row-pair):not(.unit-segmented) { padding: 6px 14px; }
/* A segmented control is a control's height, its groove its own padding:
   set in as a row's content is, across the group, its segments shared out. */
.unit-section-body > .unit-segmented { align-self: stretch; margin: 6px 14px;
                                       border-top: none; }
.unit-section-body > .unit-segmented::before { content: ""; position: absolute; left: -14px; right: -14px;
                                               top: -7px; height: 1px; background: var(--unit-separator); }
.unit-section-body > .unit-segmented:first-child::before { display: none; }
.unit-section-body > .unit-segmented > .unit-segment { flex: 1 1 0; justify-content: center; }
.unit-row-pair { display: flex; align-items: center; }
.unit-row-pair > .unit-row { flex: 1; min-width: 0; }
.unit-row-beside { display: flex; flex: none; padding-right: 10px; }
.unit-row { display: flex; align-items: center; gap: 10px; min-height: var(--unit-control-height);
            padding: 6px 14px; }
.unit-row.press:hover { background: var(--unit-control-hover); }
.unit-row.danger { color: var(--unit-danger); }
.unit-row.off { color: var(--unit-dim); }
.unit-row-text { display: flex; flex-direction: column; flex: 1; min-width: 0; }
.unit-row-subtitle { font-size: 0.85em; color: var(--unit-dim); }
.unit-row-subtitle.unit-success { color: var(--unit-success); }
.unit-row-subtitle.unit-warning { color: var(--unit-warning); }
.unit-row-subtitle.unit-danger { color: var(--unit-danger); }
.unit-row-note { font-size: 0.85em; color: var(--unit-dim); margin-top: 2px; }
.unit-row-indent { flex: none; margin-right: -10px; }
.unit-row-detail { flex: none; color: var(--unit-dim); }
.unit-row-trailing { display: flex; justify-content: flex-end; flex: 0 1 55%; }
.unit-row-blank { width: 16px; flex: none; }
.unit-text-field.unit-inline { flex: 1; }
.unit-field-action { display: flex; align-items: center; gap: 8px; }
.unit-field-action > .unit-input { flex: 1; min-width: 0; }
.unit-field-action > .unit-button { flex: none; }
.unit-field-action > .unit-input.unit-inline { text-align: left; }
.unit-input.unit-inline { padding: 0; text-align: right; background: transparent;
                          border-color: transparent; box-shadow: none; }

/* Bars and a tree */
/* A bar is a surface ruled off from the page, or, in a theme whose floats are
   glass, a pane of it in from the page's edges. */
.unit-navbar { background: var(--unit-bar); border-bottom: var(--unit-bar-edge) solid var(--unit-separator);
               padding-top: calc(var(--unit-safe-top) * var(--unit-bar-fills));
               margin: var(--unit-bar-inset);
               margin-top: calc(var(--unit-bar-inset) + var(--unit-safe-top) * (1 - var(--unit-bar-fills))); border-radius: var(--unit-bar-radius); box-shadow: var(--unit-bar-rim), var(--unit-bar-shadow);
               -webkit-backdrop-filter: var(--unit-bar-filter); backdrop-filter: var(--unit-bar-filter);
               --blitz-glass: var(--unit-bar-lens); }
.unit-navbar-row { display: flex; align-items: center; min-height: 44px; }
/* The sides share what the title leaves them, so a title between equal
   sides is centred; neither gives way below what it holds, so the title
   shortens instead. */
.unit-navbar-side { display: flex; align-items: center; flex: 1 0 0; }
.unit-navbar-end { justify-content: flex-end; }
.unit-navbar-title { flex: 0 1 auto; min-width: 0; text-align: center; font-family: var(--unit-heading-font);
                     font-weight: var(--unit-heading-weight); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.unit-button.unit-navbar-title { display: flex; }
.unit-navbar-title > span { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
/* Back's word is a column that asks for its width and needs none, so the
   side's least is the chevron's; and it is shown whole or not at all: where
   it does not fit, the line breaks after an empty box before it, and the
   word goes onto a second line that is cut off, leaving the chevron. The
   empty box is a pixel wide: parley (0.13) takes no break after nothing
   that has width, where a browser does. */
.unit-button.unit-back { display: inline-grid; grid-template-columns: auto minmax(0, max-content);
                         color: var(--unit-accent); padding-left: 2px; min-width: var(--unit-control-height);
                         flex: 0 1 auto; }
.unit-back-label { display: block; min-width: 0; height: 1.35em; line-height: 1.35; white-space: normal;
                   overflow: hidden; }
.unit-back-label > span { display: inline-block; white-space: nowrap; vertical-align: top; }
.unit-back-label > span:first-child { width: 1px; }
.unit-tabbar { display: flex; position: relative; padding-top: var(--unit-bar-edge);
               padding-bottom: calc(var(--unit-safe-bottom) * var(--unit-bar-fills));
               margin: var(--unit-bar-inset);
               margin-bottom: calc(var(--unit-bar-inset) + var(--unit-safe-bottom) * (1 - var(--unit-bar-fills))); }
.unit-tabbar-pane { position: absolute; left: 0; top: 0; right: 0; bottom: 0;
                    background: var(--unit-bar); border-top: var(--unit-bar-edge) solid var(--unit-separator);
                    border-radius: var(--unit-bar-radius); box-shadow: var(--unit-bar-rim), var(--unit-bar-shadow);
                    -webkit-backdrop-filter: var(--unit-bar-filter); backdrop-filter: var(--unit-bar-filter);
                    --blitz-glass: var(--unit-bar-lens); }
.unit-tabbar-tabs { display: flex; position: relative; flex: 1; min-width: 0; touch-action: none; }
.unit-tabbar-trailing { display: flex; position: relative; align-items: center; flex: none; padding: 0 12px; }
.unit-tabbar-item { display: flex; position: relative; flex: 1 1 0; min-height: 49px; color: var(--unit-dim); }
.unit-tabbar-face { display: flex; flex: 1; min-width: 0; flex-direction: column; align-items: center; justify-content: center;
                    gap: 2px; }
.unit-tabbar-item.on { color: var(--unit-accent); }
.unit-tabbar-label { font-size: 10px; }
.unit-tabbar-lit { color: var(--unit-accent); }
.unit-tabbar-unlit { color: var(--unit-dim); }
/* Of glass it is iOS 26's: 62 pixels high and as long as its places need, 86
   to each, in the middle of what it is in. */
.unit-root[data-glass] .unit-tabbar-item { min-height: 62px; }
.unit-root[data-glass] .unit-tabbar-tabs { padding: 0 4px; }
.unit-root[data-glass] .unit-tabbar-item:not(.on), .unit-root[data-glass] .unit-tabbar-left,
.unit-root[data-glass] .unit-tabbar-unlit { color: var(--unit-text); }
.unit-root[data-glass] .unit-tabbar-label { font-weight: 500; }
.unit-root[data-glass] .unit-tabbar-item.on .unit-tabbar-label { font-weight: 600; }
.unit-root[data-glass] .unit-tabbar-hugs { width: calc(16px + 86px * var(--unit-tabs)); max-width: calc(100% - 2 * var(--unit-bar-inset));
                                           box-sizing: border-box; margin-left: auto; margin-right: auto; }
/* Unless it is a window's own, edge to edge. */
.unit-root[data-glass] .unit-frame-flat .unit-tabbar-item { min-height: 49px; }
.unit-root[data-glass] .unit-frame-flat .unit-tabbar-hugs { width: auto; max-width: none; margin: 0; }
.unit-tree { display: flex; flex-direction: column; }
.unit-tree-row { display: flex; align-items: center; gap: 6px; min-height: var(--unit-control-height);
                 padding-right: 8px; border-radius: var(--unit-radius); white-space: nowrap; }
.unit-tree-row:hover { background: var(--unit-control-hover); }
.unit-tree-row.on { background: var(--unit-accent); color: var(--unit-accent-text); }
.unit-tree-arrow { display: flex; align-items: center; justify-content: center; width: 14px; flex: none; }
.unit-tree-label { flex: 1; overflow: hidden; }
.unit-tree-lead { display: flex; align-items: center; flex: none; }
.unit-tree-detail { flex: none; color: var(--unit-dim); font-size: 0.85em; padding-right: 6px; }
.unit-tree-row.on .unit-tree-detail { color: inherit; opacity: 0.8; }

/* A window's frame: a sidebar beside the page, and bars over it. */
.unit-frame { position: absolute; left: 0; top: 0; right: 0; bottom: 0; background: var(--unit-bg); }
.unit-frame-page { position: absolute; top: 0; right: 0; bottom: 0; }
.unit-frame-scroll { position: absolute; left: 0; top: 0; right: 0; bottom: 0; overflow-x: hidden; overflow-y: auto; }
.unit-frame-top { position: absolute; left: 0; top: 0; right: 0; z-index: 3; }
.unit-frame-foot { position: absolute; left: 0; right: 0; z-index: 3; }
.unit-frame-dock { position: absolute; left: 0; right: 0; bottom: 0; z-index: 3; }
.unit-frame-side { position: absolute; left: 0; top: 0; bottom: 0; z-index: 4; }
/* Under a pointer, and in a theme with no glass, a bar is part of the
   window: opaque, edge to edge, and ruled off. */
.unit-frame-flat { --unit-bar: var(--unit-bg); --unit-bar-inset: 0px; --unit-bar-fills: 1; --unit-bar-edge: 1px;
                   --unit-bar-radius: 0px; --unit-bar-shadow: none; --unit-bar-rim: 0 0 transparent; --unit-bar-filter: none; --unit-bar-lens: none; }
/* A phone held sideways: a dock no wider than it is upright. */
.unit-frame-sideways .unit-frame-dock { display: flex; justify-content: center; }
.unit-frame-sideways .unit-frame-dock > * { flex: 0 1 480px; }
.unit-sidebar { position: absolute; left: 0; top: 0; right: 0; bottom: 0; box-sizing: border-box; display: flex;
                flex-direction: column; background: var(--unit-bg); border-right: 1px solid var(--unit-separator); }
.unit-sidebar-head { flex: none; padding: 7px 8px; }
.unit-sidebar-list { flex: 1; min-height: 0; overflow-x: hidden; overflow-y: auto; padding: 4px 8px 16px; }
.unit-sidebar-foot { flex: none; padding: 8px; border-top: 1px solid var(--unit-separator); }
.unit-sidebar .unit-row { border-radius: var(--unit-radius); }
.unit-sidebar .unit-row[aria-current="page"] { background: var(--unit-control); }
.unit-dock { display: flex; align-items: center; gap: 10px; box-sizing: border-box; position: relative;
             margin: var(--unit-bar-inset); margin-bottom: calc(var(--unit-bar-inset) + var(--unit-safe-bottom)); }
.unit-dock-items { flex: 1; min-width: 0; height: 54px; box-sizing: border-box; display: flex; align-items: center;
                   padding: 0 6px; background: var(--unit-bar); border-radius: var(--unit-bar-radius);
                   box-shadow: var(--unit-bar-rim), var(--unit-bar-shadow);
                   -webkit-backdrop-filter: var(--unit-bar-filter); backdrop-filter: var(--unit-bar-filter);
                   --blitz-glass: var(--unit-bar-lens); }
.unit-dock-item { flex: 1 1 0; min-width: 0; height: 54px; display: flex; align-items: center; justify-content: center;
                  border-radius: var(--unit-bar-radius); cursor: pointer; }
.unit-dock-item:hover { background: var(--unit-control-hover); }
.unit-dock-button { flex: none; width: 54px; height: 54px; border-radius: 27px; display: flex; align-items: center;
                    justify-content: center; cursor: pointer; background: var(--unit-accent); }
.unit-dock-button:hover { opacity: 0.88; }
/* Edge to edge, the dock is one bar with the button in it. */
.unit-frame-flat .unit-dock { margin: 0; padding-bottom: var(--unit-safe-bottom); background: var(--unit-bar);
                              border-top: 1px solid var(--unit-separator); }
.unit-frame-flat .unit-dock-button { width: 44px; height: 44px; margin-right: 8px; }
.unit-toolbar { box-sizing: border-box; background: var(--unit-bar); border-bottom: var(--unit-bar-edge) solid var(--unit-separator);
                padding-top: calc(var(--unit-safe-top) * var(--unit-bar-fills));
                margin: var(--unit-bar-inset);
                margin-top: calc(var(--unit-bar-inset) + var(--unit-safe-top) * (1 - var(--unit-bar-fills)));
                border-radius: var(--unit-bar-radius); box-shadow: var(--unit-bar-rim), var(--unit-bar-shadow); white-space: nowrap;
                -webkit-backdrop-filter: var(--unit-bar-filter); backdrop-filter: var(--unit-bar-filter);
                --blitz-glass: var(--unit-bar-lens); }
/* Along the foot the safe area is under what it stands on. */
.unit-frame-foot .unit-toolbar { padding-top: 0; margin-top: var(--unit-bar-inset); border-bottom: none;
                                 border-top: var(--unit-bar-edge) solid var(--unit-separator); }
.unit-toolbar-row { display: flex; align-items: center; gap: 2px; height: 44px; padding: 0 8px; box-sizing: border-box; }
.unit-toolbar-tools { flex: 1 1 0; min-width: 0; display: flex; align-items: center; gap: 2px; overflow: hidden; }
.unit-toolbar-end { flex: none; display: flex; align-items: center; gap: 2px; }
.unit-toolbar-gap { flex: none; width: 10px; }
.unit-toolbar .unit-button { flex: none; padding: 0 8px; background: transparent; border-color: transparent; box-shadow: none; }
.unit-toolbar .unit-button.unit-icon { padding: 0; }
.unit-toolbar .unit-button:hover:where(:not([disabled])) { background: var(--unit-control-hover); }
.unit-toolbar .unit-button[aria-pressed="true"] { background: var(--unit-control); color: var(--unit-accent); }
[data-density="touch"] .unit-toolbar-tools { overflow-x: auto; }

/* A modal of the page's own */
.unit-modal-place { position: fixed; left: 0; top: 0; right: 0; bottom: 0; z-index: 90;
                    flex-direction: column; align-items: center; justify-content: center;
                    padding: 16px; background: var(--unit-scrim); }
.unit-modal-place.unit-sheet-place { justify-content: flex-end; padding: 0; }
.unit-modal { display: flex; flex-direction: column;
              max-width: 100%; max-height: 100%; overflow: hidden; padding: 14px 16px 0;
              background: var(--unit-float); color: var(--unit-text);
              border: var(--unit-float-edge) solid var(--unit-float-line); border-radius: var(--unit-radius-float);
              box-shadow: var(--unit-float-rim), var(--unit-float-shadow);
              -webkit-backdrop-filter: var(--unit-float-filter); backdrop-filter: var(--unit-float-filter);
             --blitz-glass: var(--unit-float-lens); }
.unit-modal.unit-sheet { width: 100%; border-bottom-left-radius: 0; border-bottom-right-radius: 0; }
/* What scrolls, under a title bar that stays: out to the panel's edges, so
   that nothing drawn just outside its content (a focus ring) is cut off. */
.unit-modal-scroll { flex: 0 1 auto; min-height: 0; overflow: auto;
                     margin: -4px -16px 0; padding: 4px 16px 14px; }
.unit-modal-head, .unit-sheet-grabber { flex: none; }
.unit-modal-head { display: flex; align-items: center; justify-content: space-between;
                   gap: 8px; margin-bottom: 8px; }
.unit-modal-head .unit-dialog-title { margin: 0; }
.unit-sheet .unit-modal-head, .unit-sheet-grabber { touch-action: none; }
.unit-sheet-grabber { display: flex; justify-content: center; padding: 0 0 8px; margin-top: -6px; }
.unit-sheet-grabber-bar { width: 36px; height: 5px; border-radius: var(--unit-pill); background: var(--unit-track); }
.unit-modal-head.unit-phone-bar .unit-dialog-title { flex: 1; text-align: center; }
.unit-modal-side { display: flex; flex: 1 1 0; }
.unit-modal-side.unit-modal-end { justify-content: flex-end; }
.unit-modal-head.unit-phone-bar .unit-dialog-title { flex: 2 1 0; }
.unit-button.unit-done { font-weight: 700; color: var(--unit-accent); }

/* Layout and feedback */
.unit-stack { display: flex; }
.unit-spacer { flex: 1; }
.unit-card { display: flex; flex-direction: column; gap: var(--unit-gap);
             padding: 14px 16px; background: var(--unit-surface);
             border: var(--unit-surface-edge) solid var(--unit-separator); border-radius: var(--unit-radius-large);
             box-shadow: var(--unit-surface-shadow); }
/* A rim (--unit-glass-rim, and a float's and a bar's) is the light on glass
   as a browser draws it, in shadows; Blitz's material lights its own and
   draws none of the element's. Beside a shadow that is `none` the list is not
   one CSS takes, and nothing is drawn: a bar ruled off has no rim either. */
/* A pane of glass: the page under it frosted by the backdrop filter, and bent
   at the rim where the renderer draws that (Blitz, by --blitz-glass, which a
   browser ignores). */
.unit-glass { background: var(--unit-glass);
              border: var(--unit-float-edge) solid var(--unit-glass-line); border-radius: var(--unit-radius-large);
              box-shadow: var(--unit-glass-rim), var(--unit-float-shadow);
              -webkit-backdrop-filter: var(--unit-glass-filter); backdrop-filter: var(--unit-glass-filter);
              --blitz-glass: var(--unit-glass-lens); }
.unit-glass-pill { border-radius: var(--unit-pill); }
.unit-glass-clear { background: var(--unit-glass-clear);
                    -webkit-backdrop-filter: var(--unit-glass-clear-filter); backdrop-filter: var(--unit-glass-clear-filter);
                    --blitz-glass: var(--unit-glass-clear-lens); }
/* A pane that is pressed lights, and swells a little, while it is held. */
.unit-glass-lights { transition: background-color var(--unit-motion-quick) var(--unit-ease),
                                 transform var(--unit-motion-quick) var(--unit-ease); }
.unit-glass-lights:active { background: var(--unit-glass-lit); --blitz-glass: var(--unit-glass-lens-lit); transform: scale(1.12); }
/* Panes that flow into one another where they near: Blitz draws a group's
   panes as one body of glass (--blitz-glass-group), a browser each as it is. */
.unit-glass-group { position: relative; --blitz-glass-group: var(--unit-glass-meld); }
.unit-card-title { margin: 0 0 2px; font-family: var(--unit-heading-font); font-size: 1.08em; font-weight: 600; }
.unit-divider { height: 1px; background: var(--unit-separator); margin: 4px 0; }
.unit-form-row { display: flex; align-items: flex-start; gap: var(--unit-gap); }
.unit-form-label { flex: none; width: 34%; padding-top: 4px; text-align: right; }
.unit-form-control { flex: 1; }
.unit-root[data-density="touch"] .unit-form-row { flex-direction: column; align-items: stretch; gap: 4px; }
.unit-root[data-density="touch"] .unit-form-label { width: auto; text-align: left; }
.unit-badge { display: inline-block; padding: 1px 7px; font-size: 0.85em; font-weight: 500;
              border-radius: var(--unit-pill); background: var(--unit-track); border: 1px solid var(--unit-track); }
/* A badge's tone is a fill under the accent's text: white, or dark where a
   theme's dark tones are light. */
.unit-badge.unit-success { background: var(--unit-success-face); border-color: var(--unit-success-face); color: var(--unit-accent-text); }
.unit-badge.unit-warning { background: var(--unit-warning-face); border-color: var(--unit-warning-face); color: var(--unit-accent-text); }
.unit-badge.unit-danger { background: var(--unit-danger-face); border-color: var(--unit-danger-face); color: var(--unit-accent-text); }
.unit-progress { height: 6px; overflow: hidden; border-radius: var(--unit-pill); background: var(--unit-track); }
.unit-progress-fill { height: 100%; background: var(--unit-accent); }
.unit-callout { display: flex; align-items: flex-start; gap: 8px;
                padding: 10px 12px; border-radius: var(--unit-radius);
                border: 1px solid var(--unit-separator); background: var(--unit-bg); }
.unit-callout.unit-success { border-color: var(--unit-success); }
.unit-callout.unit-warning { border-color: var(--unit-warning); }
.unit-callout.unit-danger { border-color: var(--unit-danger); }
.unit-callout-title { font-weight: 700; margin-bottom: 4px; }
.unit-callout-body { flex: 1; min-width: 0; }
.unit-callout .unit-button { margin: -4px 0; }

/* Collections: a grid of tiles, a table of rows. What is chosen is drawn in
   the selection's colour with the text's, which reads in both appearances. */
.unit-tilegrid { display: flex; flex-wrap: wrap; align-content: flex-start; gap: 8px; padding: 4px;
                 border-radius: var(--unit-radius); }
.unit-tilegrid.fill { display: grid; }
.unit-tilegrid-heading { flex: 0 0 100%; grid-column: 1 / -1; padding: 10px 2px 2px;
                         font-weight: 600; color: var(--unit-text); }
.unit-tilegrid-heading:first-child { padding-top: 0; }
.unit-tile { display: flex; flex-direction: column; flex: none; border-radius: var(--unit-radius); }
.unit-tilegrid.fill .unit-tile { min-width: 0; }
.unit-tilegrid.fill .unit-tile-face { width: 100%; }
.unit-tile-action { position: absolute; right: 4px; top: 4px;
                    background: var(--unit-surface); box-shadow: var(--unit-raised-shadow); }
.unit-tile-face { display: flex; align-items: center; justify-content: center; position: relative;
                  overflow: hidden; border-radius: var(--unit-radius); background: var(--unit-track);
                  border: 2px solid transparent; }
.unit-tile:hover .unit-tile-face { background: var(--unit-control-hover); }
.unit-tile-image { position: absolute; left: 0; top: 0; width: 100%; height: 100%; object-fit: cover; }
.unit-tile.on .unit-tile-face { border-color: var(--unit-accent); }
.unit-tilegrid[data-unit-focused] .unit-tile.cursor .unit-tile-face { outline: 2px solid var(--unit-focus);
                                                                       outline-offset: 1px; }
.unit-tile-text { display: flex; flex-direction: column; align-items: center; padding-top: 6px; min-width: 0; }
.unit-tile-label { display: block; max-width: 100%; height: 18px; line-height: 18px; padding: 0 5px;
                   border-radius: var(--unit-radius-small); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.unit-tile-detail { display: block; max-width: 100%; height: 16px; line-height: 16px; font-size: 11px;
                    color: var(--unit-dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.unit-tile.on .unit-tile-label { background: var(--unit-selection); color: var(--unit-text); }
.unit-root[data-density="touch"] .unit-tile-label { height: 22px; line-height: 22px; }
.unit-root[data-density="touch"] .unit-tile-detail { height: 20px; line-height: 20px; font-size: 14px; }
.unit-table { display: flex; flex-direction: column; overflow: hidden; border-radius: var(--unit-radius);
              border: var(--unit-surface-edge) solid var(--unit-separator); background: var(--unit-surface);
              box-shadow: var(--unit-surface-shadow); }
.unit-thead { display: flex; align-items: center; border-bottom: 1px solid var(--unit-separator);
              min-height: var(--unit-control-height); }
.unit-th { display: flex; align-items: center; padding: 0 8px; font-size: 0.92em; font-weight: 600;
           color: var(--unit-dim); white-space: nowrap; overflow: hidden; }
.unit-th.end { justify-content: flex-end; }
.unit-th .unit-button.unit-th-button { padding: 0 4px; margin: 0 -4px; font-weight: 600; color: var(--unit-dim);
                                       min-width: 0; max-width: 100%; gap: 4px; }
.unit-th-title { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.unit-tr { display: flex; align-items: center; }
.unit-tr:nth-child(odd) { background: var(--unit-bg); }
.unit-tr:hover { background: var(--unit-control-hover); }
.unit-tr.on { background: var(--unit-selection); }
.unit-table[data-unit-focused] .unit-tr.cursor { outline: 2px solid var(--unit-focus); outline-offset: -2px; }
.unit-td { display: flex; align-items: center; gap: 6px; padding: 0 8px; white-space: nowrap; overflow: hidden; }
.unit-td.end { justify-content: flex-end; color: var(--unit-dim); }
.unit-tr.on .unit-td { color: var(--unit-text); }
.unit-td-text { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.unit-root[data-density="touch"] .unit-secondary { display: none; }

/* A path, a search, nothing to show */
.unit-breadcrumbs { overflow-x: auto; }
.unit-crumbs { display: flex; align-items: center; gap: 2px; white-space: nowrap; }
.unit-crumb { display: flex; align-items: center; gap: 2px; flex: none; }
.unit-button.unit-crumb-button { padding: 0 6px; min-width: var(--unit-control-height); }
.unit-crumb-here { padding: 0 6px; font-weight: 600; }
.unit-search { position: relative; display: flex; align-items: center; }
.unit-search .unit-input { padding-left: 28px; padding-right: var(--unit-control-height); }
.unit-search-icon { position: absolute; left: 9px; top: 0; bottom: 0; display: flex; align-items: center;
                    pointer-events: none; }
.unit-search .unit-button.unit-icon { position: absolute; right: 0; top: 0; }
.unit-empty { display: flex; flex-direction: column; align-items: center; gap: 6px;
              padding: 24px 16px; text-align: center; }
.unit-empty-title { font-weight: 600; font-size: 1.08em; }
.unit-empty-message { color: var(--unit-dim); max-width: 320px; }
.unit-empty .unit-button { margin-top: 6px; }

/* A photo over the whole window, on black in either appearance: the photo
   fills the window inside its safe area, the count and the caption laid
   over it, as a phone's photo viewer lays them */
.unit-viewer { position: fixed; left: 0; top: 0; right: 0; bottom: 0; z-index: 95;
               background: #000000; overflow: hidden;
               --unit-text: #f5f5f7; --unit-dim: #aeaeb2; --unit-control-hover: rgba(255, 255, 255, 0.16);
               --unit-focus: #5b97ff; color: var(--unit-text); }
.unit-viewer-stage { position: absolute; overflow: hidden; touch-action: none; user-select: none; }
.unit-viewer-page { position: absolute; top: 0; bottom: 0; }
.unit-viewer-photo { position: absolute; }
.unit-viewer-photo .unit-viewer-image { display: block; width: 100%; height: 100%; }
/* Flying out of its thumbnail or back into it, the photo fills the box it
   is in, cropped as a thumbnail is, until its box is its own shape. */
.unit-viewer-photo.unit-flying { overflow: hidden; }
.unit-viewer-photo.unit-flying .unit-viewer-image { object-fit: cover; }
.unit-viewer-image.unit-viewer-whole { position: absolute; left: 0; top: 0; width: 100%; height: 100%;
                                       object-fit: contain; }
.unit-viewer-bar { position: absolute; left: 0; top: 0; right: 0; display: flex; align-items: center;
                   justify-content: space-between; gap: 8px; padding-bottom: 14px;
                   background: linear-gradient(rgba(0, 0, 0, 0.6), rgba(0, 0, 0, 0)); }
.unit-viewer-count { color: var(--unit-text); }
.unit-viewer-actions { display: flex; align-items: center; gap: 4px; }
.unit-viewer .unit-button.unit-viewer-prev, .unit-viewer .unit-button.unit-viewer-next {
    position: absolute; top: 50%; margin-top: -22px; width: 44px; height: 44px;
    background: rgba(0, 0, 0, 0.55); border-radius: 22px; }
.unit-viewer-prev { left: 8px; }
.unit-viewer-next { right: 8px; }
.unit-viewer-caption { position: absolute; left: 0; right: 0; bottom: 0; padding: 22px 16px 14px;
                       text-align: center; color: var(--unit-text);
                       background: linear-gradient(rgba(0, 0, 0, 0), rgba(0, 0, 0, 0.6)); }

/* What a finger holds or drags is not text to select: a long press opens
   a menu, and on iOS Safari would otherwise select the words under it and
   show the system's callout. */
.unit-hold, .unit-context, .unit-tile, .unit-tr, .unit-slider, .unit-switch, .unit-segmented,
.unit-chip, .unit-button, .unit-stepper,
/* Nor are the words on a control, a bar or a menu, or the names of things. A
   dialog's message, a toast's, a note and a page's own words still are. */
.unit-check, .unit-radio, .unit-swatches, .unit-listbox, .unit-tablist, .unit-crumbs, .unit-disclosure-title,
.unit-row.press, .unit-tree-row, .unit-thead, .unit-tilegrid-heading,
.unit-navbar, .unit-tabbar, .unit-toolbar, .unit-dock, .unit-modal-head, .unit-viewer-bar,
.unit-menu, .unit-actions-place, .unit-dialog-title,
.unit-section-title, .unit-card-title, .unit-form-label, .unit-field-label, .unit-badge {
    -webkit-user-select: none; user-select: none; -webkit-touch-callout: none; }
/* A field in one of them is still for writing in: Safari's takes no typing
   where it inherits that. */
.unit-root input, .unit-root textarea { -webkit-user-select: text; user-select: text; }

/* Motion: every duration and curve is the theme's (`Motion`), and 0 where
   the page asks for less motion or is drawn in a terminal's cells, so
   nothing here moves there. Blitz runs these as a browser does.

   A small change in place eases between its two looks. A menu's row lights
   at once, as a system's does. */
.unit-button, .unit-chip, .unit-tab, .unit-option, .unit-tree-row, .unit-row, .unit-segment-face,
.unit-step, .unit-check-box, .unit-radio-ring, .unit-radio-dot, .unit-switch-track, .unit-input,
.unit-code-cell, .unit-tile-face, .unit-tr, .unit-swatch, .unit-swatch-action, .unit-toggle {
    transition: background-color var(--unit-motion-quick) var(--unit-ease),
                color var(--unit-motion-quick) var(--unit-ease),
                border-color var(--unit-motion-quick) var(--unit-ease),
                box-shadow var(--unit-motion-quick) var(--unit-ease),
                opacity var(--unit-motion-quick) var(--unit-ease); }
.unit-switch-knob { transition: transform var(--unit-motion-quick) var(--unit-ease); }
.unit-progress-fill { transition: width var(--unit-motion-enter) var(--unit-ease); }

/* What appears grows into place from where it opened; a sheet and a toast
   rise. Each is always in the page and shown by its display, which starts
   its keyframes again each time it is shown. */
.unit-menu { animation: unit-pour var(--unit-motion-enter) var(--unit-ease); transform-origin: top left; }
.unit-dialog { animation: unit-enter var(--unit-motion-enter) var(--unit-ease); }
/* Nothing a float is in fades as a whole: a float of glass shows what is
   under the nearest thing that does, and would show nothing behind it until
   the fade ended. So a modal's place darkens, and an action sheet's groups
   rise each for itself. */
.unit-backdrop.unit-scrim { animation: unit-fade var(--unit-motion-enter) var(--unit-ease); }
.unit-modal-place { animation: unit-dim var(--unit-motion-enter) var(--unit-ease); }
.unit-actions-group, .unit-actions-cancel, .unit-toast, .unit-modal.unit-sheet {
    animation: unit-rise var(--unit-motion-enter) var(--unit-ease); }
.unit-modal { animation: unit-enter var(--unit-motion-enter) var(--unit-ease); }

/* What goes: a menu just closed and a toast dismissed, drawn going until
   their motion ends, where no pointer reaches them. */
.unit-menu.unit-leaving { animation: unit-draw-back var(--unit-motion-exit) var(--unit-ease-exit) forwards;
                          pointer-events: none; }
.unit-toast.unit-leaving { animation: unit-sink var(--unit-motion-exit) var(--unit-ease-exit) forwards;
                           pointer-events: none; }

/* A menu of glass pours: it leaves the control that opened it as a drop the
   control's size, round, and swells into its place on the theme's own
   spring, its rows coming clear as it does; shut, it draws back into the
   control. Where it starts is the level's own (--unit-pour-*, layer.rs): the
   move and the scale that draw it as the control's box, from its top left
   corner, and the corners that make that box round. The whole of it is
   drawn from the first frame: glass that fades shows nothing through it. */
.unit-menu.unit-pours { animation: unit-pour-out var(--unit-motion-enter) var(--unit-ease); }
/* Each level is in a box of its own the size of the overlay, which where
   menus pour is a group of glass (as .unit-glass-group): the level, and
   while it pours the shape of the control it opened out of, are one body,
   joined by a neck where they near. The body lights its own rim; a browser,
   which draws no body, has the level's rim as shadows inside it. */
.unit-menu-body { position: absolute; left: 0; top: 0; right: 0; bottom: 0; pointer-events: none; }
.unit-menu-body.unit-pours { --blitz-glass-group: var(--unit-glass-meld); }
.unit-menu.unit-pours { border-color: transparent;
                        box-shadow: var(--unit-float-rim), var(--unit-float-shadow); }
/* The control's shape: glass with no tint, on the control itself, there
   while the level leaves it and drawn away into its middle once it has; and
   back, for the level to return to. */
.unit-menu-control { position: absolute; display: none; pointer-events: none; background: transparent;
                     visibility: hidden; animation: unit-pour-part var(--unit-motion-enter) linear; }
.unit-menu-body.unit-leaving > .unit-menu-control { animation: unit-pour-join var(--unit-motion-exit) linear; }
@keyframes unit-pour-part {
    0% { visibility: visible; transform: scale(1); }
    12% { visibility: visible; transform: scale(1); }
    40% { visibility: visible; transform: scale(0.001); }
    100% { visibility: visible; transform: scale(0.001); }
}
@keyframes unit-pour-join {
    0% { visibility: visible; transform: scale(0.001); }
    40% { visibility: visible; transform: scale(0.001); }
    100% { visibility: visible; transform: scale(1); }
}
.unit-menu.unit-pours > .unit-menu-rows { animation: unit-pour-rows var(--unit-motion-enter) linear; }
/* Gone when its motion ends, whenever the page takes the drawing away. */
.unit-menu.unit-pours.unit-leaving { visibility: hidden;
                                     animation: unit-pour-in var(--unit-motion-exit) var(--unit-ease-exit); }
.unit-menu.unit-pours.unit-leaving > .unit-menu-rows {
    opacity: 0; animation: unit-pour-rows-in var(--unit-motion-exit) linear; }
@keyframes unit-pour-out {
    from { transform: translate(var(--unit-pour-x), var(--unit-pour-y)) scale(var(--unit-pour-sx), var(--unit-pour-sy));
           border-radius: var(--unit-pour-rx) / var(--unit-pour-ry); }
    to { transform: translate(0px, 0px) scale(1, 1);
         border-radius: var(--unit-radius-float) / var(--unit-radius-float); }
}
@keyframes unit-pour-in {
    from { visibility: visible; transform: translate(0px, 0px) scale(1, 1);
           border-radius: var(--unit-radius-float) / var(--unit-radius-float); }
    to { visibility: visible;
         transform: translate(var(--unit-pour-x), var(--unit-pour-y)) scale(var(--unit-pour-sx), var(--unit-pour-sy));
         border-radius: var(--unit-pour-rx) / var(--unit-pour-ry); }
}
/* The rows are a blur in the drop, and clear by the time it is the menu's
   size, a third of the way through its spring. */
@keyframes unit-pour-rows {
    0% { opacity: 0; filter: blur(8px); }
    12% { opacity: 0.15; filter: blur(8px); }
    24% { opacity: 0.6; filter: blur(4px); }
    36% { opacity: 1; filter: blur(0px); }
    100% { opacity: 1; filter: blur(0px); }
}
@keyframes unit-pour-rows-in {
    0% { opacity: 1; filter: blur(0px); }
    30% { opacity: 0.2; filter: blur(6px); }
    45% { opacity: 0; filter: blur(8px); }
    100% { opacity: 0; filter: blur(8px); }
}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::Sizes;

    /// A menu's geometry is computed from `Sizes`, so its rows must be drawn
    /// that tall.
    #[test]
    fn menu_rows_are_the_heights_their_geometry_assumes() {
        let r = Sizes::REGULAR;
        assert!(CSS.contains(&format!(
            ".unit-item {{ display: flex; height: {}px",
            r.item
        )));
        assert!(CSS.contains(&format!(".unit-sep {{ height: {}px", r.separator)));
        assert!(CSS.contains(&format!(
            ".unit-palette {{ display: flex; height: {}px",
            r.palette
        )));
        assert!(CSS.contains(&format!(
            ".unit-menu {{ position: absolute; padding: {}px 0",
            r.pad
        )));
        let t = Sizes::TOUCH;
        assert!(CSS.contains(&format!(".unit-item {{ height: {}px", t.item)));
        assert!(CSS.contains(&format!(".unit-sep {{ height: {}px", t.separator)));
        assert!(CSS.contains(&format!(".unit-palette {{ height: {}px", t.palette)));
        assert!(CSS.contains(&format!(".unit-menu {{ padding: {}px 0", t.pad)));
        let c = Sizes::CELL;
        let cell = |rule: &str| format!(".unit-root[data-density=\"cell\"] {rule}");
        assert!(CSS.contains(&cell(&format!(".unit-item {{ height: {}px", c.item))));
        assert!(CSS.contains(&cell(&format!(".unit-sep {{ height: {}px", c.separator))));
        assert!(CSS.contains(&cell(&format!(".unit-palette {{ height: {}px", c.palette))));
        // The cell density's pad is its padding and its 1px border.
        assert!(CSS.contains(&cell(&format!(
            ".unit-menu {{ padding: {}px 0",
            c.pad - 1.0
        ))));
    }
}

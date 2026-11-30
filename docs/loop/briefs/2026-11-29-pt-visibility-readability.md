# pt-BR Texture Sets visibility readability — bounded UI audit kill

- Status: LANDED `cd9dac29`; independent review `deleg_48120f1e` SHIP; targeted CI `46336472702` SUCCESS.
- Lock: `razul-pt-visibility-readability`.
- Scope: `crates/umber-app/src/main.rs` only, plus one focused pt-BR kittest.

## Finding

The English Assets, Bakes, and Export working frames showed no fresh clipping. The same real-frame audit in pt-BR exposed a localization-specific defect in the Texture Sets visibility row: the rightmost `Inverter` button renders as `Inver!` at the default 960-point working width. The row uses `ui.horizontal` with three buttons (`main.rs:3767-3784`). Longer pt-BR labels make the third button exceed or internally clip against the panel.

This is a fresh, non-duplicate finding. The landed Remove and channel-add fixes touched different rows; the English visibility row was not defective.

## Target

- The visibility row wraps instead of clipping in pt-BR.
- `Mostrar todos`, `Ocultar todos`, and `Inverter` remain fully visible at a 260-point panel width.
- No behavior changes to Show all, Hide all, Invert, set visibility, or localization strings.

## RED-GREEN plan

1. `pt_br_invert_stays_inside_narrow_panel` runs the real `texture_sets_panel_ui` with a small PaintState at 260 points under pt-BR and asserts the Inverter button's full rectangle stays inside the panel. It must fail before the layout change.
2. Change only the visibility row to `horizontal_wrapped`.
3. Run the focused test GREEN, the existing channel-manage tests, the complete app battery, strict app clippy, independent review, a rendered pt-BR after-capture, and targeted Ubuntu/Windows CI.

## Non-goals

No changes to the landed Remove rows, channel-add controls, tile summaries, visibility behavior, i18n strings, data model, or release process.

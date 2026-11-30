# Channel-add readability — bounded UI audit kill

- Status: LANDED `3f7e16b9`; independent review `deleg_ff45a74c` SHIP; targeted CI `46325823295` SUCCESS.
- Lock: `razul-channel-add-readability`.
- Scope: `crates/umber-app/src/main.rs` only, plus two focused kittests after the rendered after-check exposed the kind-label clipping.

## Finding

The preceding Texture Sets audit fixed the per-channel Remove rows and tile labels. The remaining add-row in `channel_manage_ui` still uses `ui.horizontal` with a fixed 120-point channel-name editor, a kind combo, and the Add channel button (`main.rs:4076-4098`). At the same 260-point panel width used by the closed Remove regression, this row can push the Add button past the right edge.

This is a fresh, non-duplicate remainder of the fixed-width clipping class, not a reopening of the landed Remove-button or tile-count work.

## Target

- The add-row wraps instead of clipping.
- The channel-name editor uses available width up to the existing 120-point cap with a 60-point floor, consistent with the landed Remove rows.
- No behavior changes to channel addition, duplicate validation, kind selection, or localization.

## RED-GREEN plan

1. `add_channel_button_stays_inside_narrow_panel` uses the real `channel_manage_ui` kittest at 260 points and asserts the Add channel button's full rectangle stays inside the panel. It must fail before the layout change.
2. Change only the add-row layout to `horizontal_wrapped` with the same responsive editor-width calculation.
3. Run the focused test GREEN, the existing channel-manage tests, the complete app battery, strict app clippy, independent review, a real after-capture, and targeted Ubuntu/Windows CI.

## Non-goals

No changes to the landed Remove rows, tile summaries, channel behavior, i18n strings, data model, or release process.

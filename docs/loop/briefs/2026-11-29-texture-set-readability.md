# Texture Sets readability — bounded UI audit kill

- Status: LANDED `ed5dab6c`; re-review `deleg_c41461fd` SHIP; targeted CI `46310533963` SUCCESS.
- Lock: `razul-texture-set-readability`.
- Scope: `crates/umber-app/src/main.rs`, the two i18n catalogs, and focused kittests only.

## Evidence from the current UI

The current debug build was run on the existing Wayland compositor with an isolated profile. A real two-material FBX loaded through the control channel. OCR of the actual 1296×729 frame and high-scale crops showed:

- Every non-baseColor channel row's `Remove` button rendered as `Remo` at the default 960-point working width. `channel_manage_ui` uses `ui.horizontal` with a fixed 120-point rename editor, then the kind label, then the Remove button (`main.rs:4004-4035`). The combined row is wider than the available panel.
- Set rows render `{name} ({width}×{height}, {tiles})` (`main.rs:3730-3751`), producing `TextureSet (4096×4096, 0)` and `cube_2mat_ascii7400 (4096×4096, 1)`. The second set and its count are present, but the bare number gives no indication that it is a tile count.

These are new findings, not the already-landed atlas, font, layout-floor, or accessibility fixes.

## Target

- Channel rows wrap instead of clipping. The rename editor uses available width up to the existing 120-point cap, with a 60-point floor; `horizontal_wrapped` keeps the full Remove button visible even when the row must wrap.
- Set rows label the tile count explicitly in English and pt-BR: `1 tile`, `{ $count } tiles`, with matching localized strings.
- No behavior changes to channel editing, set switching, visibility, resolution, paint, or persistence.

## RED-GREEN plan

1. `remove_stays_fully_visible_at_narrow_panel_width` uses the existing real `channel_manage_ui` kittest at 260 points and asserts every Remove button's rect stays inside the panel. It must fail before the layout change.
2. `texture_set_summary_names_tile_count` asserts exact `1 tile` and `2 tiles` summaries. It must fail before the summary helper exists.
3. Implement only the row layout and summary changes, then run both tests GREEN, the complete app battery, strict app clippy, independent review, and targeted Ubuntu/Windows CI.

## Non-goals

No docking/theme redesign, channel behavior change, new panel, texture-set data-model change, or release action.

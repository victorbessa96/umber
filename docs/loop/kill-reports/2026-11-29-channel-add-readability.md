# Channel-add readability

- Lock: `razul-channel-add-readability`.
- Design: `156b8a9f`.
- Independent review `deleg_ff45a74c`: **SHIP, zero findings**.
- Implementation `3f7e16b9` is committed and pushed to origin/master. Targeted CI `46325823295` completed **SUCCESS** on Ubuntu and Windows; both new regressions executed and passed on each platform.

## Outcome

The channel-add controls now use two wrapped groups: name label plus responsive 60–120 point editor on the first line, then the kind ComboBox and Add channel button on the second. The kind ComboBox has a 100-point label area so `Data (linear)` is not internally clipped.

No channel addition, duplicate validation, kind selection, or localization behavior changed.

## RED-GREEN evidence

- `add_channel_button_stays_inside_narrow_panel` failed before the fix with the Add button at `[[326.6 205.5] - [406.3 223.5]]` in a 260-point panel. After wrapping and the responsive editor width, it passed with full rectangle containment.
- The first after-catch showed that the button-only assertion was insufficient: the kind label still rendered as `Data (line`.
- `add_channel_kind_has_room_for_full_label` initially selected the wrong same-labeled widget, then used the last ComboBox by role. It failed at `[[202.6 205.5] - [302.6 223.5]]` after the kind width was set to 100 points, proving the single-line row still overflowed. Splitting name entry and kind/add into two wrapped groups made both regressions pass.

## Rendered after-evidence

A one-off `Harness::render()` capture at 260×400 was saved outside the repository and OCR-checked. The final frame shows full `Data (linear)` and `Add channel`. The temporary capture test was removed before the final battery, leaving only the two behavior-focused regressions.

## Verification

- Complete `umber-app`: **943 bin tests passed, 0 failed**, plus every integration target with zero failures.
- Strict `cargo clippy -p umber-app --all-targets -- -D warnings`: clean.
- `rustfmt --edition 2021 --check crates/umber-app/src/main.rs`: clean.
- Layers: GREEN, 16 crates. Parity: current. Scorecard: **3,375 tests**. Diff-check: clean.

## Honest boundaries

- Independent review `deleg_ff45a74c`: **SHIP, zero findings**.
- Commit/push: `3f7e16b9` is origin-verified. Targeted Ubuntu/Windows CI `46325823295` is **SUCCESS**, with both new regressions executed on each platform.
- No channel behavior, data model, or release action is included.

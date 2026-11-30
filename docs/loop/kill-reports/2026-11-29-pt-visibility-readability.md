# pt-BR Texture Sets visibility readability

- Lock: `razul-pt-visibility-readability`.
- Design: `390319c6`.
- Independent review `deleg_48120f1e`: **SHIP, zero findings**.
- Implementation `cd9dac29` is committed and pushed to origin/master. Targeted CI `46336472702` completed **SUCCESS** on Ubuntu and Windows; the new regression executed and passed on each platform.

## Outcome

The Texture Sets visibility row now uses `horizontal_wrapped`. In pt-BR, `Mostrar todos` and `Ocultar todos` stay on the first line and `Inverter` wraps fully onto the next line instead of clipping.

No Show all, Hide all, Invert, set-visibility, or localization behavior changed.

## RED-GREEN evidence

- The first rectangle-only regression passed under stock fonts and therefore did not prove the live-font defect. Installing `umber_gui::umber_fonts()` reproduced the real metrics: Inverter ended at `[[209.0 50.0] - [264.3 68.0]]` in a 260-point panel.
- After `horizontal_wrapped`, the same real-font regression passed with Inverter fully inside the panel on the next line.

## Rendered after-evidence

A one-off `Harness::render()` capture with the real Umber fonts was saved outside the repository and OCR-checked. The final frame shows full `Mostrar todos`, `Ocultar todos`, and `Inverter`. The temporary capture and debug print were removed before the final battery, leaving only the behavior-focused regression.

## Verification

- Complete `umber-app`: **944 bin tests passed, 0 failed**, plus every integration target with zero failures.
- Strict `cargo clippy -p umber-app --all-targets -- -D warnings`: clean.
- `rustfmt --edition 2021 --check crates/umber-app/src/main.rs`: clean.
- Layers: GREEN, 16 crates. Parity: current. Scorecard: **3,376 tests**. Diff-check: clean.

## Honest boundaries

- Independent review `deleg_48120f1e`: **SHIP, zero findings**.
- Commit/push: `cd9dac29` is origin-verified. Targeted Ubuntu/Windows CI `46336472702` is **SUCCESS**, with the new regression executed on each platform.
- No visibility behavior, data model, or release action is included.

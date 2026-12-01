# Brief: control screenshot delivery and desktop harness

## Reproduced failures

- `scripts/desktop_checks.py` on the physical desktop: checks 1 and 3 did not paint; check 4 returned `ui_timeout after 30s` on both Vulkan and GL.
- A single `viewport.screenshot` request timed out on the physical desktop. A second request or an unrelated UI-changing command produced the egui Screenshot event. Two sequential probes alternated timeout/success, proving the pending request was not being completed without another update.
- The same check 4 passed on Xvfb, so verification must cover both environments rather than declare a universal backend failure.
- The old harness painted at the whole-window center with plain LMB. `viewport.rs` requires Ctrl/Cmd+primary for 3D painting, while `UvView` accepts plain primary. A real seeded-profile UV-view plain drag set `dirty=True` and saved a nonblank 4096x4096 sidecar with 1354 colors.
- Fresh profiles show Quick Setup, which is orthogonal to checks 1-4 and must not intercept their pointer input.

## Implementation

1. While a screenshot reply is pending, re-arm `ViewportCommand::Screenshot` on each subsequent UI pass until `egui::Event::Screenshot` completes it. Keep the existing single pending sender, timeout, and wire shape unchanged.
2. Seed only the smoke profile's `preferences` file before launch so checks 1-4 exercise their named behavior rather than the separate first-run flow.
3. Drive the actual active `UvView` rect from `ui.inspect`, scaled into the real window geometry. Use plain primary drag, which the UV-view production path accepts, and remove `xdotool --sync` from the motion chain.

## Verification

- RED is already recorded from the real failing commands above.
- Re-run the complete desktop check script on the physical desktop and Xvfb. Checks 1-4 must produce observed results; do not rewrite failures as passes without evidence.
- Run full umber-app tests, strict clippy, fmt/layers/scorecard, independent review, targeted CI, and origin read-back.
- Preserve scratch dirs and exact logs as dogfood evidence. No physical pen or external-artist claim is implied.

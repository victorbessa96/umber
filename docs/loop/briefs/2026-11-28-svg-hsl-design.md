# SVG CSS HSL functional colors — bounded design

- Status: LANDED `1f337de7`; independent review `deleg_b453f539` SHIP; targeted CI `46193656608` SUCCESS.
- Lock: `razul-svg-hsl`.
- Base: K8i functional RGB/RGBA parser and tests in `crates/umber-core/src/svg.rs:2467-2624`.
- Normative source: CSS Color Module Level 3 §4.2.4 HSL color values, including hue wraparound and the `hslToRgb` reference algorithm.

## What exists

`parse_svg_color` accepts `none`, hex, CSS2 `rgb()` and `rgba()`. RGB supports integer or percentage triples, exact component validation, gamut clipping, alpha parsing, opacity composition, and canonical hex+opacity export. HSL/HSLA currently fall through to the typed unsupported-paint error.

## Target

Add bounded `hsl(h,s,l)` and `hsla(h,s,l,a)` support through the same fill/stroke parser, with no model, raster, app, schema, or export-shape change.

- Hue is a signed finite number, including fractions and arbitrarily large magnitudes. Normalize with `((h % 360) + 360) % 360` so `-120 == 240` and `480 == 120`.
- Saturation and lightness are required percentages, parsed by the shared finite signed-decimal validator and clipped to `0..=100`.
- Convert using the W3C reference algorithm: `a = sat * min(light, 1-light)`, `k = (n + hue/30) mod 12`, `f(n) = light - a * max(-1, min(k-3, 9-k, 1))`, returning `[f(0), f(8), f(4)]`.
- Convert normalized channels to bytes with nearest-byte rounding, matching percentage RGB behavior.
- `hsla` uses the existing `parse_alpha_component`, preserving numeric/percentage alpha and existing fill/stroke opacity multiplication.
- Invalid arity, missing `%` on saturation/lightness, non-finite values, non-numeric text, `deg`, CSS4 space/slash syntax, and exponent notation fail through the existing typed unsupported-paint error.

## Implementation shape

- `parse_functional_hsl(raw) -> Option<[u8;3]>`.
- `parse_functional_hsla(raw) -> Option<([u8;3],f32)>`.
- `parse_svg_color` tries `rgba`, `hsla`, `hsl`, then `rgb`; the existing hex/none arms are unchanged.
- Reuse the existing numeric and alpha validators; no new dependencies.

## Acceptance tests

1. `functional_hsl_matches_css_reference_colors` — red, lime, dark/light green, cyan, magenta, and hue wrap `-120 == 240`, `480 == 120`.
2. `functional_hsl_handles_fractional_lightness_and_saturation` — exact `[191,64,64]` for `hsl(0,50%,50%)`.
3. `functional_hsla_composes_alpha_and_opacity` — `hsla(120,100%,50%,0.5)` with opacity `0.5` yields alpha `0.25`.
4. `functional_hsl_clips_percentages_and_rejects_bad_syntax` — clipped out-of-range values and typed refusals for missing `%`, `deg`, CSS4 space/slash, NaN/inf, and exponents.
5. `functional_hsl_round_trips_through_editable_import_export` — a real grouped SVG import exports canonical uppercase hex plus opacity, with fill and stroke covered.

Every new behavior starts with a focused RED test. Existing RGB/RGBA, grouped import, raster, and full core suites must remain green.

## Verification

- Focused RED/GREEN commands with real nonzero counts.
- `rustfmt --edition 2021 --check crates/umber-core/src/svg.rs`.
- Strict `cargo clippy -p umber-core --all-targets -- -D warnings` and full `cargo test -p umber-core` under `/tmp/umber-cargo.lock`.
- Layers, scorecard, parity, diff-check, independent bounded review, kill report, queue row 636, safe-push, and targeted two-platform CI.

## Non-goals

No CSS4 space/slash syntax, exponent notation, `deg`/other angle units, named colors, `currentColor`, HSL export spelling preservation, model changes, app/UI changes, or release action.

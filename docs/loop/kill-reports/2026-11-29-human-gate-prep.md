# Human-gate preparation — dogfood, pt-BR review, Windows signing

- Lock: `razul-release-prep`.
- Scope: autonomous preparation only. No human walkthrough, translation-quality verdict, purchase, signing, or release action was performed.

## Dogfood preparation

- Live fixture `crates/umber-mesh/tests/assets/cube_2mat_ascii7400.fbx` exists and contains exactly two material records: `Material::Body` and `Material::Hilt`.
- `gh release view v0.1.0-alpha.1 --json assets` returned the published artifacts.
- Downloaded `sha256.sum` matches the prep brief for `source.tar.gz`, both app archives, and both CLI archives. The alpha app installer, CLI installer, PowerShell installer, checksum file, and dist manifest hashes also match the release metadata.
- The prepared manual walkthrough remains `docs/loop/briefs/2026-11-17-dogfood-walkthrough-prep.md`. Its post-alpha D2–D5/displacement rows still require a newer explicit build. No dogfood result was manufactured.

## Native-speaker pt-BR preparation

- Packet: `docs/loop/briefs/2026-11-29-native-speaker-review-packet.md`.
- Scope `bc4d642f` → `85bc2c38`: **97 added keys, 0 changed keys**, grouped across **28 feature commits** with full Fluent `parent.attribute` paths.
- Placeholder parity is **97/97**. Machine key and placeholder checks are not a translation-quality verdict; every row remains unchecked for a human native speaker.

## Windows signing preparation

- Memo: `docs/research/2026-11-29-windows-signing-options.md`.
- Recommended order: apply for SignPath's sponsored open-source program first; if unsuitable, use SSL.com IV + eSigner Tier 1 as the individual-maintainer CI fallback at **$309/year before taxes** ($129 certificate + $180 signing service).
- OV is optional only for a real organization identity. EV is not justified for Umber's user-mode application and does not provide an immediate SmartScreen-reputation shortcut.
- The route choice, account creation, payment, certificate application, and release signing remain open to Bessa.

## Gates deliberately not advanced

- WinInk WndProc/HWND/Wintab and real-pen validation stay externally gated on a Windows session and pen.
- Desktop checks 1–4, sampled-4K real-hardware measurement, rendering upgrades, and ABR v8/v11 attestation remain gated.
- Dynamic-material full sub-stacks, custom WGSL, projection calls, masks/PSD v2, OccluderScope set-list picker, picker extras, staged `.spp` fidelity, AI texturing delivery, snapshot promotion, U5 docking migration, and other vector boundaries remain product decisions.
- Production publication, Beta/RC/final tags, upstream PRs, and permanent non-goals remain untouched.

## Verification

- Dogfood fixture and release metadata: real tool output, not a historical claim.
- Native packet: generated from actual `git show` and `git log -S` evidence, not memory.
- Signing memo: current official SignPath and SSL.com pages fetched 2026-11-29.
- Release CI preflight: separately recorded in `2026-11-29-release-preflight.md`.

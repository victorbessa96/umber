# Umber completion work map, 2026-11-30

This supersedes `next-steps-2026-11-23.md` as the active work map. Historical landed evidence remains valid; this file tracks the final v0.1 completion campaign commissioned by Bessa on 2026-11-30 with full autonomous permissions.

Detailed implementation contract: `docs/specs/v0.1-completion-plan-2026-11-30.md`.
Persistent hunt contract: `~/.hermes/state/active-hunts/umber-v0-1-completion.constraints.md`.
Base at planning: `d6d87e41a9f0c5460b111ab98036611a50d88f5d` == `origin/master`.

## A. Docs truthing, executable now

- [ ] **A1: Acceptance census.** Map every SPEC acceptance criterion and release gate to current source, CI, QA, HW evidence, or an exact remaining action. Output: `docs/loop/kill-reports/2026-11-30-v0-1-acceptance-census.md`.
- [ ] **A2: Plan and ledger.** Land this map, the implementation plan, and the persistent SDD ledger; verify docs gates and origin convergence.
- [ ] **A3: Continuous truth sync.** Update requirements, parity, ROADMAP, STATE, queue, release checklist, DECISIONS, and CHANGELOG only from verified evidence as waves land.

## B. Ungated engineering, ordered by dependency

- [ ] **B1: Live Windows Ink hook.** Implement the non-owning WndProc/HWND subclass observer, FIFO event handoff including barrel edges, duplicate-install protection, safe headless behavior, and exact teardown. Physical pen evidence is tracked separately in D1.
- [ ] **B2: Wintab32 backend.** Implement bounded polling, packet normalization, runtime selection, unavailable-driver fallback, sequence handling, and Ink/Wintab duplicate-stroke prevention. Physical device evidence is tracked separately in D1.
- [ ] **B3: Autonomous real dogfood.** Build the current candidate and execute the two-material journey through fresh launch, import, both texture sets, paint/fill, undo/redo, supported D2-D5 bakes, save/reopen, and export with screenshots and SHA-256 manifests. This is an autonomous observed dogfood, not a fabricated Bessa session.
- [ ] **B4: Desktop checks.** Execute checks 1-3 and revalidate check 5 against the real application. Check 4 remains D1 until a physical Windows pen exists.
- [ ] **B5: Dogfood and UI fixes.** Fix every reproduced release-blocking defect with a brief, RED regression, implementation, battery, independent review, targeted CI, and origin verification.
- [ ] **B6: P1-P12 product resolutions.** Decide from dogfood evidence, record in DECISIONS.md, and implement required changes with regression coverage.
- [ ] **B7: pt-BR technical quality pass.** Review all 97 prepared keys plus new completion-wave strings, correct confirmed issues, and verify placeholders/catalogs/real-font UI. Independent model review is not represented as a human native-speaker verdict.
- [ ] **B8: Signing pipeline.** Implement SignPath-ready VERSIONINFO and release workflow wiring, unsigned development behavior, and non-publishing validation. No purchase or secret material in artifacts.
- [ ] **B9: Harness fixes and measured regressions.** Fix any benchmark, performance, input-to-photon, packaging, or acceptance-harness defect discovered by the real measurements.
- [ ] **B10: OpenPBR fixed-material conformance.** Build the missing SPEC QA suite, render the fixed corpus through MaterialX and Umber, compare with declared tolerances, and disposition every divergence. Parameter unit tests alone do not close it.

## C. Runtime and hardware validation

- [ ] **C1: Sampled-4K performance.** Run the 1M-triangle scene with the 4K set actually bound and sampled on a named real GPU. Record raw logs, GPU/driver, candidate SHA, and P95 against 16.7 ms.
- [ ] **C2: Input-to-photon.** Run every available real instrument for stylus/input latency and 200 Hz behavior. Name any instrument or hardware that remains unavailable.
- [ ] **C3: Full preflight.** Run complete application, GPU, packaging, Flatpak/AppImage, installer, checksum, license, and payload-integrity checks on the exact intended candidate.
- [ ] **C4: Artifact read-back.** Download release-candidate artifacts and verify type, payload, version metadata, licenses, and SHA-256 rather than trusting upload success.

## D. Physical and external-human gates, prepared but never fabricated

- [ ] **D1: Real Windows pen.** Validate tip, inverted eraser, barrel edge, pressure, tilt, proximity, and latency on a real Windows pen session. CI and passive decode do not close this item.
- [ ] **D2: Real XI2 device.** Validate open/poll/valuator/hotplug behavior on the physical Linux tablet path. Unit-injected streams do not close this item.
- [ ] **D3: Human native-speaker verdict.** Obtain a human Brazilian Portuguese quality verdict after the final string freeze. B7 completes all autonomous corrections and evidence.
- [ ] **D4: Two external artists.** Recruit and run two real external-artist full-asset dogfoods, log their feedback, and disposition every issue. The cohort kit and candidate are prepared autonomously; no synthetic artist result is allowed.
- [ ] **D5: Signing account and certificate.** Complete provider application/approval and certificate issuance where external accounts permit. No automated payment flow.

## E. Upstream and release

- [ ] **E1: Required upstream changes.** Reconcile stylus/winit drafts against final code, complete validation, and read back any published submission and CI state.
- [ ] **E2: Final integration review.** Independent reviewer covers the exact candidate and full evidence matrix; every finding has a disposition on final bytes.
- [ ] **E3: Beta.** Enter only after dogfood has no open P0 and protocol, project-schema, and string freezes are active.
- [ ] **E4: RC.** Critical fixes only, then the required one-week no-new-critical interval.
- [ ] **E5: Final v0.1.0.** Dry-run version/tag filters, publish only if all measured entry gates are green, and read back every artifact and the release object.
- [ ] **E6: Production Flatpak/AppImage publication.** Pin to the exact final tag, verify payloads and metadata, and read back the published channel/artifacts.

## F. Closed scope decisions, not missing v0.1 work

The following stay deferred or forbidden under the ratified SPEC and current next-steps record: custom user WGSL, full dynamic-material sub-stacks, rendering upgrade lanes, staged `.spp` fidelity R1-R4, AI inference, broader projection/vector follow-ups, `.spp` writing, `.sbsar` execution, fake interchange, mesh modeling/sculpting, cloud accounts, telemetry, and the path-tool ribbon UI.

## Execution record

- 2026-11-30: Campaign commissioned. Base `d6d87e41` verified against origin. Worktree and kill-lock registry were clear; no Umber cargo/rustc process was active. Plan lock `razul-v0-1-completion-plan` registered before the first doc edit. Next: land plan, complete acceptance census, and open isolated WinInk and dogfood lanes.

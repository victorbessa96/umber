# Release preflight — 85bc2c38

- Lock: `razul-release-prep`.
- Scope: non-publishing application and packaging preflight only. No version bump, tag, signing, or production publication was performed.

## Verdict

`scripts/release-ci.sh` completed exit 0 on origin/master `85bc2c38`.

### Application matrix

Run `46275352647`: **SUCCESS**.

- change classifier: success.
- layering gate: success.
- `fmt + clippy + test (ubuntu-24.04)`: success.
- `fmt + clippy + test (windows-latest)`: success.

### Packaging

Run `46281132313`: **SUCCESS**.

- lint packaging files (no SDK): success.
- Flatpak bundle x86_64: success.
- AppImage x86_64: success.

The script's final line is `application + packaging GREEN on 85bc2c38; safe to tag.` That is a technical preflight result only. The Beta/RC/final phase call and tag remain Bessa's release decision.

## Evidence

- Application: https://github.com/victorbessa96/umber/actions/runs/46275352647
- Packaging: https://github.com/victorbessa96/umber/actions/runs/46281132313
- Local receipt: `~/.hermes/cache/scratch/release-preflight-85bc2c38.log`, including both run IDs and every job verdict.

## Boundaries

This does not close dogfood, native-speaker review, Windows signing, real-pen or desktop checks, sampled-4K hardware measurement, product decisions, or production Flatpak/AppImage publication.

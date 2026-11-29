# Windows signing options — C2-22 decision memo

- Status: DECISION PREPARED 2026-11-29; **Bessa's route choice remains open**.
- Scope: future Windows releases only. `v0.1.0-alpha.1` stays deliberately unsigned with SHA-256 checksums.
- No account, purchase, certificate request, signing key, or release action was performed.

## Recommendation

1. **Apply first for SignPath's sponsored open-source signing.** Umber is a public GPL project with an automated GitHub Actions release path, matching the stated shape of SignPath's program. Acceptance is not guaranteed and must not be claimed before a real response.
2. **If that application is unavailable or unsuitable, use SSL.com IV + eSigner Tier 1 for an individual-maintainer CI route.** The current listed price is $129/year for the IV certificate plus $180/year for Tier 1, totaling **$309/year before any taxes**, with 240 signings/year and one credential. If Bessa prefers local manual signing over CI, price a hardware-token route separately instead of paying for eSigner.
3. **Use OV only if an organization identity is explicitly wanted and available.** Current SSL.com OV pricing is also $129/year before the signing service, but it requires organization validation. EV is not justified for Umber's user-mode application: no kernel driver is involved, and SSL.com's own documentation notes that EV no longer grants immediate SmartScreen reputation.

Every future signed artifact should be timestamped. A new certificate does not instantly create SmartScreen reputation; unsigned-alpha users still need the documented checksum path.

## Option comparison

| Route | Current official terms | Fit for Umber | Boundary |
|---|---|---|---|
| **SignPath sponsored open source** | SignPath says open-source projects can apply for a free code-signing certificate through the SignPath Foundation. The build must be fully automated and integrated with SignPath.io, so the signed binary derives directly from repository source. | Best first application: public source and automated GitHub Actions already exist. | Application and policy approval are external gates. Foundation-controlled signing policy is not equivalent to a personal or company certificate. |
| **SSL.com IV + eSigner Tier 1** | IV certificate $129/year; eSigner Tier 1 $180/year, 240 signings/year, one credential. Cloud HSM, no USB token. | Best paid individual-maintainer CI fallback. No registered business is required for IV. | Paid subscription and vendor onboarding. Certificate and eSigner are separate purchases. |
| **SSL.com OV + eSigner Tier 1** | OV certificate $129/year; same eSigner pricing. Verified organization name. | Appropriate only if a real organization should be displayed. | Organization validation required. No reason to pay this identity premium for a personal name. |
| **Hardware-token signing** | SSL.com lists YubiKey options and hardware-backed private keys; eSigner is optional. | Useful if Bessa prefers manual, local release signing without a cloud signing subscription. | Token custody and manual release process are real operational costs. Do not order hardware before the route is chosen. |
| **EV / Sole Proprietor EV** | SSL.com lists EV at $349/year and Sole Proprietor EV at $359/year before signing service. | Not needed for Umber's ordinary user-mode binaries. | No kernel-driver requirement and no immediate SmartScreen-reputation shortcut. |
| **Remain unsigned** | Existing alpha already uses SHA-256 checksums and honest SmartScreen instructions. | Acceptable interim state while the route is decided. | Does not provide publisher identity or tamper-evident Authenticode verification. |

## Evidence

Fetched 2026-11-29 from official pages:

- SignPath open-source program: https://about.signpath.io/product/open-source — free certificate application through the SignPath Foundation; fully automated build integrated with SignPath.io required.
- SignPath paid pricing: https://about.signpath.io/product/pricing — listed paid editions start at $500/year, so the sponsored open-source program is the relevant route to evaluate first.
- SSL.com OV: https://www.ssl.com/products/software-integrity/code-signing/ov/ — $129/year certificate, organization validation, organization name, hardware-backed key, timestamp guidance, and SmartScreen-reputation caveats.
- SSL.com eSigner: https://www.ssl.com/products/software-integrity/signing-service/ — IV $129/year, EV $349/year, Sole Proprietor EV $359/year; Tier 1 $180/year with 240 signings/year and one credential; cloud-HSM signing and CI integration.

## Implementation after Bessa chooses

- **SignPath route:** document the approved project, signing policy, GitHub Actions integration, secret names without values, artifact verification, and timestamp behavior. Test signing stays separate from release signing until the actual policy permits it.
- **SSL.com route:** document the chosen certificate identity, eSigner/token choice, CI secret names without values, signtool/CSC invocation, timestamp URL, and signed-artifact verification. Never write credentials into the repository or logs.
- **Unsigned route:** keep checksums and SmartScreen instructions current and do not imply publisher verification.

The decision itself, account creation, payment, certificate application, and release signing remain outside this memo.

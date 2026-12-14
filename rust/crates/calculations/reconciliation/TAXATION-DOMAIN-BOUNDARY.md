# Taxation domain boundary — revision 29

Source: `rust/crates/domains/taxation/TAXATION-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`, blob `5bdce5413d029717917a7c29f3d563e775143573`. Continuation retrieval reached EOF (109758 characters returned); review based on extracted ownership and mathematical passages, not exhaustive file equivalence.

Evidence: the design assigns mathematical authority to Calculations, identifies reusable mathematical algorithms, tax-inclusive/exclusive calculations, legally applicable rounding, and delegation of transfer-pricing valuation models. Its historical findings about two-decimal rounding and sequential persistence are design evidence, not verified current code defects.

| Capability | Proposed numerical disposition | Domain boundary |
|---|---|---|
| Inclusive/exclusive tax | One pure kernel; delegate Money arithmetic | Taxation supplies rate and applicability |
| Progressive bands | Candidate pure piecewise kernel with supplied ordered bands | Taxation selects legal bands and exemptions |
| Withholding | Reuse rate/base kernel where equivalent | Taxation determines obligation |
| Current/deferred tax | Candidate numerical composition; delegate valuation and discounting | Accounting recognition and Taxation legal basis |
| Capital gains and group tax | Preserve numerical functions pending equivalence | Taxation selects reliefs, group rules and basis |
| Transfer pricing | Delegate generic valuation/statistics | Taxation selects permitted method |
| Returns and tax risk | No submission, compliance or risk policy in pure kernel | Taxation and Risk own decisions |

## Numerical contract
Inputs carry explicit currency, taxable base, rates, band boundaries, rounding stage and mode, and policy version supplied by caller. No hidden jurisdiction defaults, universal cents rounding, fabricated missing rates, network access, persistence, or mutable state. Distinguish zero rate from missing rate; reject invalid denominators and ambiguous band boundaries. Use canonical Money and rate types; preserve precision until explicit rounding boundary. Return deterministic results and structured errors, not tax determinations. Batch numerical evaluation has no persistence semantics; caller owns atomicity and recovery.

## Verification gates
Test inclusive/exclusive inverse relationships within declared rounding tolerance, zero rates, boundary bands, negative adjustments under supplied rules, conservation of rounded allocations, missing inputs, mixed currencies, overflow, deterministic replay and legacy API parity. Compare tax and tax_reporting kernels before consolidation; preserve both until consumer and equivalence evidence exists. OVL-061,062,078,116,154,210 remain open. No source edits or deletion authorised.

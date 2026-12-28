# Collective numerical correctness qualification

Batch 65. Extends EXACT-NUMERIC-SEMANTICS.md and EXACT-ALLOCATION-CORRECTION.md; neither is replaced. All contracts proposed; no executable qualification.

## Contracts

### NC-01 — Exact decimal

Requirement: Money remains canonical; normalize value equality separately from source lexeme; checked coefficient and scale.

Acceptance: 1.00 equals 1; 9007199254740993 survives text roundtrip.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-02 — Rational

Requirement: Reduced signed numerator and positive denominator; cross-cancel before multiplication; never create a second monetary type.

Acceptance: 2/6 equals 1/3; denominator zero rejected.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-03 — Division

Requirement: Explicit exact rational or decimal approximation request; zero divisor typed failure; precision context mandatory for nonterminating quotient.

Acceptance: 1/8 exact; 1/3 enclosed; 1/0 fails.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-04 — Rounding

Requirement: Explicit mode and signed tie handling; return residual; no intermediate rounding unless policy requires it.

Acceptance: Half-even -2.5 -> -2; half-away -> -3.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-05 — Quantization

Requirement: Separate internal precision, six-decimal wire policy and dated currency settlement quantum; preserve residual and policy version.

Acceptance: Quantum 0.05: 1.03 -> 1.05 with residual -0.02 under nearest.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-06 — Precision propagation

Requirement: Exact operations remain exact; approximate results carry enclosing intervals; interval division rejects denominator interval containing zero.

Acceptance: [1,2] times [-3,4] encloses [-6,8].

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-07 — Representation exhaustion

Requirement: Checked scale arithmetic and conversions; distinguish representation exhaustion from mathematical domain error; no sentinel zero or NaN.

Acceptance: Scale addition beyond representation fails before allocation.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-08 — Resource admission

Requirement: Estimate coefficient growth, scale alignment, output length and iteration cost; caller supplies budget; runtime owns scheduling.

Acceptance: Huge exponent with insufficient budget returns typed exhaustion without partial success.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-09 — Approximation

Requirement: Version algorithm, domain and error target; distinguish certified enclosure from heuristic estimate; fail when target cannot be met.

Acceptance: sqrt(2) enclosure contains root and meets requested width.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-10 — Invariants

Requirement: Exact sum partition invariance, allocation conservation, unit dimension compatibility and valid probability bounds.

Acceptance: Allocation of -2 across three equal weights sums to -2 and terminates.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-11 — Determinism

Requirement: Pin algorithm, rounding, reference versions and reduction ordering where approximate; no ambient clock or locale.

Acceptance: Identical inputs and evidence reproduce exact canonical output across targets.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

### NC-12 — Compatibility

Requirement: Consumer adapters explicitly declare loss and legacy semantics; no implicit conversion into authoritative monetary paths.

Acceptance: Legacy float input cannot silently become an authoritative exact amount.

Failure: reject or return typed failure without publishing an authoritative result. Evidence: independent oracle, boundary cases, consumer compatibility and pinned algorithm version.

## Existing source evidence (previously inspected Batch 63)
Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3; money.rs blob b16044469561c837cd6dde8ab67bf3f6600dca05. `over` returns zero for zero divisor and rounds to scale 34, not 34 significant digits as its comment suggests. `ratio_pct` also returns zero on zero denominator. `from_json` converts numeric values through f64 with zero fallback; Deserialize follows a different numeric path. `to_fixed` can request very large output; `pow` can expand coefficients; allocation defect is tracked in Batch 64. These are static observations, not test results. Preserve legacy behaviour only behind explicit compatibility interfaces; prohibit it in new authoritative paths.

## Specialist ownership and acceptance
| Owner | Qualification |
|---|---|
| Common root | NC-01–12 foundational contracts; exact arithmetic and checked conversions |
| Currency | Dated quantum and denomination; no independent decimal engine |
| Units | Exact rational conversion and dimension checks; affine conversions explicit |
| Financial mathematics | Solver residual and convergence evidence; no silent root selection |
| Statistics | Stable reductions, probability bounds and estimator uncertainty distinct from numerical error |
| Actuarial | Survival monotonicity, probability mass and projection precision; assumptions versioned |
| Valuation | Propagate input and numerical uncertainty separately; preserve model and market evidence |
| Market data | Preserve source precision and observation provenance; no fabricated digits |
| Contracts and instruments | Explicit payoff and settlement rounding; delegate arithmetic |
| Economic events and commodities | Exact quantities and unit compatibility; preserve source evidence |
| Calendar, jurisdiction, standards, classification, internationalisation | Supply conventions or presentation only; never silently change numerical value |
| Ledger Core | Authoritative posting and replay; unchanged by this batch |

## Release gates
W01 foundational checked arithmetic before specialist adoption; W05 mathematical oracle qualification; W07 model-specific propagation; W08 consumer migration; W09 cross-target replay. Every test records inputs, policy, algorithm version, expected exact value or enclosure, actual result and resource outcome. No D4 promotion from document coverage. No new file dependency edges admitted. Existing 487 candidate file contracts remain unchanged pending exact interface ownership review.


## Batch 101 numerical prerequisite refinement

See `assurance/NUMERICAL-PREREQUISITE-CLOSURE.md` under Common for 32 individual numerical anchor dispositions, concrete candidate providers, source evidence and counterexamples. No executable closure or dependency admission; FC-320 and FC-334 require additional algorithm ownership decisions. Existing statuses retained.

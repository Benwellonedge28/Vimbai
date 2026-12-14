# Revision 76 — Assurance internal reconciliation

Baseline: existing Assurance design inventory, Common Statistics design comparison, Audit domain boundary (revision 38), Advisory internal reconciliation (revision 75). Design comparison only; no source equivalence claimed.

## Existing paths
| Path | Proposed disposition | Gate |
|---|---|---|
| src/due_diligence.rs | Audit/Finance; delegate reusable mathematics | Preserve every consumer and numerical output |
| src/evidence.rs | Audit evidence; Statistics estimation | Evidence custody outside pure mathematics |
| src/going_concern.rs | Audit/Accounting judgment; Finance and Financial Mathematics numerical inputs | No numerical result asserts going concern |
| src/governance.rs | Audit/Compliance | No governance policy in Calculations |
| src/lib.rs | Compatibility facade | No removal until consumer parity |
| Cargo.toml | Preserve package | Dependency and migration verification |

## Candidate paths
| Path | Disposition |
|---|---|
| materiality/mod.rs | Audit policy |
| materiality/benchmarks.rs | Audit selects benchmark; Common arithmetic |
| materiality/performance_materiality.rs | Audit selects factor; Common arithmetic |
| sampling/mod.rs | Statistics generic algorithms; Audit method selection |
| sampling/monetary_unit.rs | Conditional specialist candidate; compare canonical sampling and Advisory |
| sampling/attribute.rs | Statistics |
| sampling/stratified.rs | Statistics |
| misstatement/mod.rs | Audit assessment |
| misstatement/projection.rs | Statistics estimator; conditional specialist composition |
| misstatement/aggregation.rs | Common exact arithmetic; Audit population semantics |
| uncertainty/mod.rs | Statistics |
| uncertainty/confidence_bounds.rs | Statistics |
| tests/sampling_vectors.rs | Preserve and migrate regression vectors |
| tests/materiality_vectors.rs | Preserve numerical and Audit policy tests |

## Acceptance vectors and safeguards
- Supplied benchmark 1,000,000 and factor 0.02 gives 20,000; supplied performance factor 0.75 gives 15,000. Neither factor is a default or an audit conclusion.
- Attribute sample 3 deviations / 100 observations = 0.03 observed rate, not a confidence bound. Empty sample undefined. Confidence level, sidedness and estimator explicitly supplied; 95% one-sided normal quantile approximately 1.64485, two-sided central interval quantile approximately 1.95996. Delegate quantiles and verify method applicability; no universal confidence factor.
- Illustrative ratio projection: sample book value 10,000, misstatement 200, population book value 100,000 gives 2,000 under supplied ratio estimator. Zero sample book value invalid; signed and absolute misstatement not interchangeable. Not a monetary-unit sampling upper bound.
- Stratified allocation of 100 sample slots at supplied weights 0.6 and 0.4 gives 60 and 40; integer residuals deterministic, sum conserved, capacity respected, infeasible requests rejected. Do not independently select strata or sampling policy.
- Monetary-unit sampling must specify population, positive/zero/negative treatment, selection method, seed or supplied selections, confidence method, expected and tolerable misstatement, certainty items, and projection method. No inverted sample-size formula or ignored expected deviation. No arbitrary population truncation. Validate against canonical reference vectors before migration.
- Exact Money and explicit currency, rounding, population snapshot and estimator version. Approximate statistical results carry uncertainty and must not silently become exact money. Missing API blocks migration; no local fallback.

## Internal duplication and release gates
Compare Advisory audit/substantive testing with Assurance sampling and Audit domain. One canonical estimator per mathematical method, no duplicate confidence bounds or normal distribution. Audit owns materiality, sample selection policy, evidence and conclusions. Common Statistics owns generic estimators. Residual monetary-unit or projection compositions require proof of unique reusable mathematical responsibility; none admitted here. Preserve old interfaces and behavior until approved corrections, source comparison, canonical API availability, consumer migration, regression and feature parity are evidenced. No source or Common modifications. OVL-051,058,069,075,076,116,210 remain open.

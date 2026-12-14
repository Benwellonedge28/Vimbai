# Batch 107 — Statistical and actuarial interface closure

Design refinement only. Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3; freshly inspected complete common/src/normal.rs, blob 659c69aa78b9b26481d995fbf38203db360ca914. The existing CDF computes 0.5*(1+erf(x/sqrt(2))), losing small negative tails through cancellation. The test at -6 permits zero. erf uses fixed iteration and threshold policies; its comment claims compensation but the loop simply adds terms. Black-Scholes functions share this module and lack explicit domain validation; payload_text conflates absent and invalid strings. Preserve consolidation, migrate distributions to Statistics, pricing to Valuation and payload decoding to Wire or approved boundary. No fresh actuarial consumer source inspected.

## Individual dispositions (proposed, not verified)

- FC-327 `src/statistics/aggregation/scenarios.rs`: Scenario weights must be nonnegative, explicitly normalized or rejected; retain scenario identity.

- FC-329 `src/statistics/descriptive/moments.rs`: Exact sums and central moments where representable; distinguish population and sample denominators; empty and singleton cases typed.

- FC-330 `src/statistics/distributions/continuous.rs`: Separate CDF, survival and log-tail interfaces; validate parameters and report approximation bounds.

- FC-331 `src/statistics/distributions/discrete.rs`: Validate support and mass conservation; distinguish truncation from complete mass.

- FC-334 `src/statistics/estimation/regression.rs`: Rank deficiency and conditioning explicit; generic linear algebra owner remains open.

- FC-336 `src/statistics/forecasting/time_series.rs`: Preserve time ordering, missing observations and training cutoff; no future leakage.

- FC-339 `src/statistics/probability/weights.rs`: Probability in [0,1]; exact normalization and residual evidence; no silent clipping.

- FC-341 `src/statistics/ranking/quantiles.rs`: Quantile convention and interpolation version required; empty sample undefined.

- FC-343 `src/statistics/sampling/reproducibility.rs`: Record generator algorithm, seed, stream partition and draw order; reproducible independent of scheduling under declared policy.

- FC-344 `src/statistics/uncertainty/intervals.rs`: Distinguish confidence, prediction and numerical enclosure; coverage and assumptions explicit.

- FC-346 `src/actuarial/annuities/life_contingent.rs`: Life-contingent annuity timing and survival basis explicit; delegate discounting.

- FC-348 `src/actuarial/assumptions/editions.rs`: Immutable assumption edition with effective and recorded cutoffs; no implicit latest.

- FC-350 `src/actuarial/cash_flows/contingencies.rs`: Signed contingent cash flows with event probability and timing; no recognition or posting.

- FC-352 `src/actuarial/experience/assumption_changes.rs`: Separate actual zero from missing experience; reconcile assumption changes against pinned prior basis.

- FC-355 `src/actuarial/life_tables/validation.rs`: Validate ages, probabilities, exposure basis and decrement convention; reject inconsistent rows.

- FC-358 `src/actuarial/models/projection.rs`: Projection pins table, model, assumptions and financial curve; incomplete resource outcome not final.

- FC-359 `src/actuarial/results/assurance.rs`: Return model evidence, approximation bounds and completeness; not an audit opinion.

- FC-362 `src/actuarial/survival/transitions.rs`: Competing decrement probabilities must share basis; transition rows conserve mass; survival product exact where possible.

## Ownership and failure
Statistics owns generic distributions, estimation and sampling; Actuarial owns life-contingent assumptions and projections; Financial Mathematics owns discounting; Money owns exact amounts; Valuation owns measurement; domains own administration; Accounting owns recognition; Ledger Core owns commitment. Generic linear algebra ownership remains unresolved. Missing tables, invalid probabilities, ambiguous decrement bases, nonconvergence and exhausted budgets return typed incomplete or invalid outcomes, never zero or a posting instruction. Historical replay pins input data, model, seed, algorithm and assumption edition. No new edges admitted.

## Executed reference checks
121 two-period survival conservation cases with probabilities 0 through 1 in tenths; 66 competing decrement pairs with total at most 1; seven positive normal survival checks at z=0,1,2,4,6,8,10 using Python erfc. Total 194 assertions groups passed. These are reference identities, not Rust tests or accuracy certification. At z=10 the reference survival is approximately 7.619853e-24; computing 1-CDF in binary64 can yield zero. Proposed additional vectors: empty sample undefined, singleton sample variance undefined, constant correlation undefined, non-PSD covariance rejected, missing life table unavailable, actual zero preserved, invalid decrement sum 1.1 rejected, resource exhaustion incomplete, deterministic simulation replay. No readiness promotion.

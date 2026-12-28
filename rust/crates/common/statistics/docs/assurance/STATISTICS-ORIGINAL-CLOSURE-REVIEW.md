# Batch 91 — Statistics original closure review

Status: proposed design qualification, not implementation or D4 certification.

## Evidence
Repository Benwellonedge28/Vimbai, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh retrieval of rust/crates/common/statistics/STATISTICS-DESIGN.md, blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3; opening 15,000 characters reviewed. Historical consumer findings refer to cd3725ea420d7ba3d669d08861957dec7d56bc80 and were not independently rechecked this batch.

## Ownership and migration
Statistics owns general distributions, estimation, regression, sampling, forecasting, simulation, survival analysis and mergeable statistical summaries. Actuarial owns mortality and pension assumptions; Valuation owns pricing models; Financial Mathematics owns financial rates; Risk owns confidence policy and exposure interpretation; Runtime owns distributed execution; Accounting owns recognition. No Ledger Core changes. Extract probability functions from normal.rs through compatibility adapters; pricing remains with Valuation and JSON decoding with boundary adapters. Reconcile market_risk/var.rs historical fixed diversification and ignored correlations/confidence through validated covariance and explicit quantile contracts. Generic numerical solver allocation remains pending. No new dependency edges admitted.

## Numerical and distributed contract
Declare sample versus population estimators, missing-data policy, weighting, quantile convention, confidence level, numerical representation and method edition. Empty samples, undefined ratios, invalid probabilities, nonfinite inputs and singular models must return typed outcomes. Validate covariance symmetry and positive semidefiniteness under declared tolerance; never silently repair matrices. Use stable centered or compensated accumulation, mergeable count/mean/second-moment summaries with checked counts, and deterministic partition ordering or declared error bounds. Simulation pins generator algorithm, seed, stream partition, model and draw count; statistical randomness is not cryptographic entropy. Preserve dataset identity, cutoff, exclusions and provenance. Runtime supplies cancellation and resource budgets; partial results explicitly marked incomplete, never authoritative. Forecasts and confidence intervals are conditional on assumptions, not guarantees. Protect sensitive inputs through existing security and storage boundaries.

## Proposed acceptance vectors (not executed)
| ID | Input | Expected |
|---|---|---|
| STQ-01 | [1,2,3] | mean 2, population variance 2/3, sample variance 1 |
| STQ-02 | empty sample | undefined, not zero |
| STQ-03 | singleton sample variance | undefined |
| STQ-04 | [1,missing,3] | explicit missing policy; exclusion gives mean 2 and count 2 |
| STQ-05 | normal CDF at 0 | 0.5 within declared tolerance |
| STQ-06 | normal survival at 10 | positive approximately 7.619853e-24; avoid subtraction cancellation |
| STQ-07 | constant variable correlation | undefined |
| STQ-08 | correlation matrix [[1,2],[2,1]] | reject invalid matrix |
| STQ-09 | equal unit exposures, variances 1, correlation 0 versus 1 | portfolio variance 2 versus 4 |
| STQ-10 | standard normal quantiles 0.95 and 0.99 | approximately 1.644854 and 2.326348 |
| STQ-11 | merge [1,2] and [3,4] | count 4, mean 2.5, population variance 1.25 |
| STQ-12 | simulation replay or exhausted budget | same declared stream on replay; typed incomplete on exhaustion |

## Register continuity and admission
Existing OVL, CO, DA and FC registers unchanged. Bind vectors individually after path and prerequisite verification. See specifications/statistics/STATISTICAL-MODELS.md and ESTIMATION-AND-REPLAY-CONTRACT.md. Full clause comparison, fresh consumer audit, dependency approval and executable qualification pending. No source changes.

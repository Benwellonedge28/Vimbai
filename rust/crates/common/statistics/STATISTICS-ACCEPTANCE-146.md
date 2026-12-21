# Ownership

This file owns acceptance for the 940 mapped Statistics file-level designs at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Proposed cases are NotRun.

# Does not own

This file does not own cryptanalysis, reidentification, medical or biological forecasting, individual eligibility decisions, portfolio execution, or production approval.

# Invariants

The pinned [Common normal helper](../src/normal.rs) centralizes existing standard-normal and option-related code for current consumers. Preserve this behavior and integrate approved numeric libraries without creating duplicate public primitives or unqualified scope. Statistics is design-only at this pin.

# Integration

```text
Scoped synthetic fixture and independent data/method versions
   ↓
Statistics compatibility and acceptance
   ↓
future implementation and verification
```

Sequence exact data/versions and simple summaries before inference and fitted models, then seeded execution and streaming, then compatibility and release validation.

# Scalability

No semantic limit is imposed on legitimate dataset sizes. Evaluate streaming/resource boundaries independently from the meaning of a complete result.

# Determinism

Use pinned synthetic data, exact units, numeric/backend versions, seeded nonsecurity scenarios and explicit tolerances.

# Resource safety

Use safe Rust and authorized isolated fixtures, no confidential data transfer, physical-process operation or live decision.

# Errors

Record Passed, Failed, Blocked and NotRun as separate runtime evidence. Baseline tests and documentation checks are not proposed-case execution.

# Serialization

Fixtures carry scoped data and method IDs, dates, units, weight basis, rounding/tolerance and versioned qualification.

# Testing

## Handoff qualification

D146-A: three eligible observations and one missing; preserve source IDs and never treat missing as zero.

Pinned owner: `rust/crates/common/statistics/STATISTICS-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D146-A

**Typed samples, observations and provenance (NotRun).** Use approved synthetic series [1, Missing, 3, 5] with explicit exclusion of missing and common unit U. Count three eligible, one missing and preserve stable observation IDs. Do not treat missing as zero, and do not silently mix records in a different unit or restricted Book. A trained transform must retain its exact training split and be independently replayable.

## D146-B

**Exact descriptive results and distribution domains (NotRun).** For eligible [1,3,5] of the same unit, mean and median are 3, sample variance 4 and population variance 8/3, with the latter superscript unit and exactness/status represented. An empty series is undefined. A Bernoulli p outside [0,1] is rejected rather than clipped. An approximate tail result cannot claim exact completeness or accuracy.

## D146-C

**Dependence, designed inference and qualifications (NotRun).** Given a qualified approved paired synthetic sample with one missing counterpart, disclose three complete pairs out of four and preserve the original sample. Report applicable tie/degree-of-freedom method and uncertainty rather than assuming complete coverage or claiming a causal effect. A p-value is not probability the null is true.

## D146-D

**Approved numerical fits and singularity (NotRun).** Fit a declared synthetic business regression with identical feature columns: report rank deficiency or named supported regularization, never arbitrary unique coefficients. An eligible registered real covariance decomposition records residual and numerical bounds. No generalized solver or cryptographic activity is part of this Statistics handoff.

## D146-E

**Reproducible simulation and sampling (NotRun).** A qualified nonsecurity bootstrap run with explicit seed, partition and model editions repeats the same reference draws for its pinned backend. A partial or cancelled run retains checkpoint/coverage, not a complete confidence interval. A differing seed or plan is a separate result. Sensitive keys and unapproved individual data are not eligible inputs.

## D146-F

**Known-as-of forecasts (NotRun).** Forecast origin t2 may only use observations qualified at t2. Adding actual value 99 at t3 changes evaluation/working views as appropriate but cannot affect the historical t2 forecast. A transformation fitted on a held-out period blocks qualification. Report forecast versus actual, incomplete horizon and unavailable predictor separately.

## D146-G

**Streaming, duplicate partitions and approximate accuracy (NotRun).** Partition same scoped eligible [1,3,5] into P1 [1,3] and P2 [5]. Recombine once to reproduce mean 3 and declared variance; replay original P1 must not change the result. A conflicting partition reuse or watermark gap remains unresolved and cannot look complete. Sketch approximations include selected accuracy and compatibility bounds.

## D146-H

**Compatibility, disclosure and independent verification (NotRun).** Keep Common's existing standard-normal call shape and documented use by current consumers. At a new numerical boundary preserve legacy output separately from approved unit/domain/tolerance compatibility. Same count/sum with one row mapped to a restricted Book fails cutover; suppression cannot expose the protected value through diagnostics. Benchmarks check seeded parity before comparing measured budgets.

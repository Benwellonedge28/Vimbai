<!-- Reliability estimation scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the reliability estimation contract for Statistics `reliability`. The pinned owner design declares `src/reliability/reliability_estimation.rs` at line 1262.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Declare approved input history and no operational guarantees. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified civilian administrative component histories
   ↓
Reliability estimation scoped evidence
   ↓
Reliability descriptive results
~~~

# Scalability

No semantic limit is imposed on legitimate reliability data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `mode`, `time_basis`, `model`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Original run follows 12 components for a fixed interval, 8 persist and 4 fail with complete follow-up. Preserve the synthetic estimated surviving fraction 2/3 separately from a later run with incomplete observations.

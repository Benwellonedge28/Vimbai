<!-- Tail diagnostics scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the tail diagnostics contract for Statistics `extreme_values`. The pinned owner design declares `src/extreme_values/tail_diagnostics.rs` at line 1114.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Report data scarcity and fit caveats. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified aggregate financial tails
   ↓
Tail diagnostics scoped evidence
   ↓
Tail statistical results
~~~

# Scalability

No semantic limit is imposed on legitimate extreme values data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved time scale, known-as-of cutoff, model version and stable observation ID. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Bind checkpoint and fit to historical edition; reject unavailable predictors and prevent training from evaluation data.

# Errors

Use typed FutureLeakage / Gap / BasisMismatch / LowCoverage outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `model_ref`, `threshold`, `horizon`, `tail`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** When only two extremes qualify under a fixture minimum of three, retain observed values but mark tail-fit diagnostics unqualified. Do not manufacture a tail conclusion from sample size alone.

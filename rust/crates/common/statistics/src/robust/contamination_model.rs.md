<!-- Contamination model scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the contamination model contract for Statistics `robust`. The pinned owner design declares `src/robust/contamination_model.rs` at line 1139.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Use approved statistical stress input distinct from source observation. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified data and estimator tuning
   ↓
Contamination model scoped evidence
   ↓
Robust statistics
~~~

# Scalability

No semantic limit is imposed on legitimate robust data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `method_ref`, `contamination`, `basis`, `result`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** For a five-row sample with one artificially labelled contaminant, preserve both complete-sample and stipulated contaminated views with their distinct denominators. Absent contaminant metadata is unresolved, not a zero rate.

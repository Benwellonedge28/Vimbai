<!-- Robust location scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the robust location contract for Statistics `robust`. The pinned owner design declares `src/robust/robust_location.rs` at line 1134.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Compare qualified location method and declared scope. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified data and estimator tuning
   ↓
Robust location scoped evidence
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

**Proposed; NotRun.** For values 1,2,3,4,100 use synthetic median-based robust location to obtain 3. Keep the estimator identity and distinguish it from arithmetic mean 22.2.

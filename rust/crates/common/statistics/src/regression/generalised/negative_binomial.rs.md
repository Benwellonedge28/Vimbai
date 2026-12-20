<!-- Negative binomial scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the negative binomial contract for Statistics `regression/generalised`. The pinned owner design declares `src/regression/generalised/negative_binomial.rs` at line 853.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Pin count/dispersion parameterization and eligibility. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Authorized statistical fit inputs
   ↓
Negative binomial scoped evidence
   ↓
GLM outputs
~~~

# Scalability

No semantic limit is imposed on legitimate regression/generalised data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved dataset/model version, feature order and explicitly qualified real numerical method. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use established statistical fitting libraries with bounded real numeric objectives and error evidence; no arbitrary encoded problems.

# Errors

Use typed Singular / Infeasible / NonConverged / UnsupportedMethod outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `fit_ref`, `family`, `link`, `features`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** A synthetic count response containing a fractional value is outside this integer count observation contract; refuse that input without silently rounding it. Valid observed zero counts remain valid entries.

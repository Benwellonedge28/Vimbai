<!-- Statistical model id scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the statistical model id contract for Statistics `identity`. The pinned owner design declares `src/identity/statistical_model_id.rs` at line 431.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Identify exact independent registered model scope. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Qualified source references
   ↓
Statistical model id scoped evidence
   ↓
Stable statistical identities
~~~

# Scalability

No semantic limit is imposed on legitimate identity data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by authorized dataset, effective cutoff and stable scoped observation key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded views and safe numeric/range checks; keep raw confidential data out of diagnostics.

# Errors

Use typed WrongScope / InvalidDomain / MissingObservation / PrecisionLoss outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `namespace`, `scoped_id`, `revision`, `provenance`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Results for model version A and B match numerically for a synthetic input. Preserve distinct model identities and provenance; the same value does not select an official model version.

<!-- Gini coefficient scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the gini coefficient contract for Statistics `inequality`. The pinned owner design declares `src/inequality/gini_coefficient.rs` at line 1216.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Declare treatment of zero/negative values and finite correction if used. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved aggregate de-identified economic records
   ↓
Gini coefficient scoped evidence
   ↓
Distributional measures
~~~

# Scalability

No semantic limit is imposed on legitimate inequality data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `dataset_ref`, `weights`, `measure`, `base`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** For three identical positive observations return zero inequality. A vector with no qualified observations stays unavailable, and is not mistaken for the equal-value example.

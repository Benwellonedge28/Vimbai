<!-- Ewma scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the ewma contract for Statistics `quality_control/control_charts`. The pinned owner design declares `src/quality_control/control_charts/ewma.rs` at line 1279.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Specify smoothing weight, initialization and compatible datum. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Scoped authorized administrative measurements
   ↓
Ewma scoped evidence
   ↓
Statistical monitoring graphs
~~~

# Scalability

No semantic limit is imposed on legitimate quality control/control charts data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `chart_ref`, `observation_ref`, `limits`, `coverage`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Use first observed value 4, next value 8, and explicit weight one half. With first observation as initial state the next statistic is 6; retain observation order and don't backfill a missing value with 0.

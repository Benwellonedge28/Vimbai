<!-- Standard deviation chart scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the standard deviation chart contract for Statistics `quality_control/control_charts`. The pinned owner design declares `src/quality_control/control_charts/standard_deviation_chart.rs` at line 1275.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Separate subgroup estimator and qualifying sample. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Scoped authorized administrative measurements
   ↓
Standard deviation chart scoped evidence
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

**Proposed; NotRun.** A subgroup [4,4,4] has observed dispersion zero. A subgroup with zero qualifying samples has no dispersion estimate and cannot appear as a second stable zero.

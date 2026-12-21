<!-- Cusum scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the cusum contract for Statistics `quality_control/control_charts`. The pinned owner design declares `src/quality_control/control_charts/cusum.rs` at line 1278.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Pin reference, thresholds and reset policy. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Scoped authorized administrative measurements
   ↓
Cusum scoped evidence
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

**Proposed; NotRun.** Track observed readings 10,12,14 relative to target 10 using zero reference allowance in a synthetic display fixture. Positive sum after third reading is 6 within that convention; missing read is not a target value.

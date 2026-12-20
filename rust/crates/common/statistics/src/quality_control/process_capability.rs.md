<!-- Process capability scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the process capability contract for Statistics `quality_control`. The pinned owner design declares `src/quality_control/process_capability.rs` at line 1267.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Pin approved bounds and distribution assumptions; no certification. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Authorized non-safety-critical business/civilian observations
   ↓
Process capability scoped evidence
   ↓
Descriptive quality statistics
~~~

# Scalability

No semantic limit is imposed on legitimate quality control data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by snapshot revision, original partition ID and declared stable merge tree. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Use bounded streaming/parallel work and make approximation and stopped states visible; maintain original partition outcome identity.

# Errors

Use typed DuplicatePartition / IncompatibleSketch / IncompleteCoverage / BudgetExhausted outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `process_ref`, `measure`, `basis`, `coverage`, `diagnostic`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Synthetic process has fixed observed value and zero estimated dispersion with provided specification limits. Report undefined ratio or an explicitly supported degenerate case, not finite fabricated capability.

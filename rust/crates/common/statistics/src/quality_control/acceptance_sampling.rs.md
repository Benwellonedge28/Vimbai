<!-- Acceptance sampling scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the acceptance sampling contract for Statistics `quality_control`. The pinned owner design declares `src/quality_control/acceptance_sampling.rs` at line 1269.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Calculate eligible statistical summary; no operational or safety acceptance. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Authorized non-safety-critical business/civilian observations
   ↓
Acceptance sampling scoped evidence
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

**Proposed; NotRun.** Stated synthetic batch plan samples 5 of 40 items and permits one observed defect. Two defects return rejection for this plan; missing fifth inspection leaves incomplete, not a four-item pass.

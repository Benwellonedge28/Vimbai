<!-- Allocation policy; planned design only, no implementation claimed. -->

# Ownership

This file owns Allocation policy read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Specify eligible measures, unknown coverage and declared constraints; no implicit trading authority.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Allocation policy
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** **Migration, query and reproducibility (NotRun).** With unchanged row counts and quantities, reassign one legacy holding to a wrong issue ID; reject cutover even if valuation totals match. Keep legacy wire values but qualify exact values only from explicit evidence. Authorization revocation interrupts resumed page without silently changing its population. Benchmark seeds, vintages and full expected results independently of elapsed time. Additional module case: Allocation policy: Keep totals unchanged but mislink the source issue or revoke access before another page. Expected: Specify eligible measures, unknown coverage and declared constraints; no implicit trading authority. No independently authoritative financial effect is emitted.

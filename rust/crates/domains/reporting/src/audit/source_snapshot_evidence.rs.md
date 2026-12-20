<!-- Source snapshot owner lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns source snapshot owner lineage at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Swapped equal-value journal IDs fail report reconciliation.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Source snapshot owner lineage
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped source snapshot evidence entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing source snapshot owner lineage.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteSourceSnapshotEvidenceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Swapped equal-value journal IDs fail report reconciliation. Confirm no external send or owner mutation.

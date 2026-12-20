<!-- Dataset lineage consistency; planned design only, no implementation claimed. -->

# Ownership

This file owns dataset lineage consistency at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

A tenant-crossed row blocks qualification even when checksum verifies.

# Integration

~~~text
Qualified data owner evidence
   ↓
Dataset lineage consistency
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped consistency entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing dataset lineage consistency.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteConsistencyEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: A tenant-crossed row blocks qualification even when checksum verifies. Confirm no external send or owner mutation.

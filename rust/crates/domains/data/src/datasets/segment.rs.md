<!-- Manifest segment lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns manifest segment lineage at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Track actual segment owner rather than filling provenance from dataset title.

# Integration

~~~text
Qualified data owner evidence
   ↓
Manifest segment lineage
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped segment entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing manifest segment lineage.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteSegmentEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Track actual segment owner rather than filling provenance from dataset title. Confirm no external send or owner mutation.

<!-- Snapshot evidence anchor; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot evidence anchor at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Protect original snapshot and block qualification if any row points to foreign tenant.

# Integration

~~~text
Qualified data owner evidence
   ↓
Snapshot evidence anchor
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped snapshot entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing snapshot evidence anchor.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteSnapshotEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Protect original snapshot and block qualification if any row points to foreign tenant. Confirm no external send or owner mutation.

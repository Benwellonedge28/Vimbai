<!-- Cache-to-snapshot identity; planned design only, no implementation claimed. -->

# Ownership

This file owns cache-to-snapshot identity at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

An identical digest cannot make incomplete source snapshot complete.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Cache-to-snapshot identity
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped snapshot cache binding entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing cache-to-snapshot identity.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteSnapshotCacheBindingEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: An identical digest cannot make incomplete source snapshot complete. Confirm no external send or owner mutation.

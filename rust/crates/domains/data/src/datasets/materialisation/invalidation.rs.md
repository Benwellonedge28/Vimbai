<!-- Projection invalidation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns projection invalidation evidence at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Revocation blocks cached metadata before the next protected read.

# Integration

~~~text
Qualified data owner evidence
   ↓
Projection invalidation evidence
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped invalidation entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing projection invalidation evidence.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteInvalidationEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Revocation blocks cached metadata before the next protected read. Confirm no external send or owner mutation.

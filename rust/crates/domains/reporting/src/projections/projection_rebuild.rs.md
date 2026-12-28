<!-- Rebuild verification status; planned design only, no implementation claimed. -->

# Ownership

This file owns rebuild verification status at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Event9 with missing8 is incomplete even after requested repair.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Rebuild verification status
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped projection rebuild entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing rebuild verification status.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteProjectionRebuildEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Event9 with missing8 is incomplete even after requested repair. Confirm no external send or owner mutation.

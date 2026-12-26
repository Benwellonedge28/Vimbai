<!-- Incremental rollup view; planned design only, no implementation claimed. -->

# Ownership

This file owns incremental rollup view at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Duplicate event7 applies once and old issued edition remains immutable.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Incremental rollup view
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped incremental projection entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing incremental rollup view.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteIncrementalProjectionEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Duplicate event7 applies once and old issued edition remains immutable. Confirm no external send or owner mutation.

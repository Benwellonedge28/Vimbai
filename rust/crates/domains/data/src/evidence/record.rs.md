<!-- Record ID preservation; planned design only, no implementation claimed. -->

# Ownership

This file owns record id preservation at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Equal dataset names cannot cross-link existing stable IDs.

# Integration

~~~text
Qualified data owner evidence
   ↓
Record ID preservation
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped record entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing record id preservation.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteRecordEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Equal dataset names cannot cross-link existing stable IDs. Confirm no external send or owner mutation.

<!-- Run measurement typing; planned design only, no implementation claimed. -->

# Ownership

This file owns run measurement typing at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Record observed zero separately from missing measurements.

# Integration

~~~text
Qualified data owner evidence
   ↓
Run measurement typing
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped measurements entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing run measurement typing.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteMeasurementsEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Record observed zero separately from missing measurements. Confirm no external send or owner mutation.

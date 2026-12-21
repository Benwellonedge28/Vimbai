<!-- Authorized fields projection; planned design only, no implementation claimed. -->

# Ownership

This file owns authorized fields projection at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

No report metadata from cached unauthorized dataset rows.

# Integration

~~~text
Qualified data owner evidence
   ↓
Authorized fields projection
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped projection entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing authorized fields projection.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteProjectionEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: No report metadata from cached unauthorized dataset rows. Confirm no external send or owner mutation.

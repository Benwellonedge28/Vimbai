<!-- Dataset descriptor identity; planned design only, no implementation claimed. -->

# Ownership

This file owns dataset descriptor identity at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Stable dataset IDs cannot be derived from labels.

# Integration

~~~text
Qualified data owner evidence
   ↓
Dataset descriptor identity
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped definition entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing dataset descriptor identity.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteDefinitionEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Stable dataset IDs cannot be derived from labels. Confirm no external send or owner mutation.

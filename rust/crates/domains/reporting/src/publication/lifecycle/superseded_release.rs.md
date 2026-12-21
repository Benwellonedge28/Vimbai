<!-- Edition succession evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns edition succession evidence at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

R2 only supersedes after independent admissible issuance proof.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Edition succession evidence
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped superseded release entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing edition succession evidence.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteSupersededReleaseEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: R2 only supersedes after independent admissible issuance proof. Confirm no external send or owner mutation.

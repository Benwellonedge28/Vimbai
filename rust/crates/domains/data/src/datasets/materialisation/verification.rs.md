<!-- Materialised view verification; planned design only, no implementation claimed. -->

# Ownership

This file owns materialised view verification at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Cross-tenant records invalidate verified status despite exact aggregate.

# Integration

~~~text
Qualified data owner evidence
   ↓
Materialised view verification
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped verification entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing materialised view verification.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteVerificationEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Cross-tenant records invalidate verified status despite exact aggregate. Confirm no external send or owner mutation.

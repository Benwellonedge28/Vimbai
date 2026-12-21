<!-- Cache freshness revalidation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns cache freshness revalidation evidence at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Old content and row count suppressed after revoked recipient access.

# Integration

~~~text
Qualified data owner evidence
   ↓
Cache freshness revalidation evidence
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped freshness entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing cache freshness revalidation evidence.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteFreshnessEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Old content and row count suppressed after revoked recipient access. Confirm no external send or owner mutation.

<!-- Projected metadata visibility check; planned design only, no implementation claimed. -->

# Ownership

This file owns projected metadata visibility check at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Revoked read scope cannot obtain cached row count.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Projected metadata visibility check
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped projection validation entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing projected metadata visibility check.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteProjectionValidationEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Revoked read scope cannot obtain cached row count. Confirm no external send or owner mutation.

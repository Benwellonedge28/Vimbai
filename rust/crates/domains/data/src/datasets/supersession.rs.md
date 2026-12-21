<!-- Snapshot successor eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns snapshot successor eligibility at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

An invalid successor cannot overwrite previous qualified edition.

# Integration

~~~text
Qualified data owner evidence
   ↓
Snapshot successor eligibility
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped supersession entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing snapshot successor eligibility.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteSupersessionEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: An invalid successor cannot overwrite previous qualified edition. Confirm no external send or owner mutation.

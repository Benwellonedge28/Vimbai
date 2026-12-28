<!-- Display locale boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns display locale boundary at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Render exact large decimal under two locales without changing source value.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Display locale boundary
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped report projection entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing display locale boundary.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteReportProjectionEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Render exact large decimal under two locales without changing source value. Confirm no external send or owner mutation.

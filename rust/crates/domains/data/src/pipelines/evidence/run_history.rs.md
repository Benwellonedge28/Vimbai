<!-- Run history query; planned design only, no implementation claimed. -->

# Ownership

This file owns run history query at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

A later successful empty execution cannot restate earlier unknown run.

# Integration

~~~text
Qualified data owner evidence
   ↓
Run history query
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped run history entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing run history query.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteRunHistoryEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: A later successful empty execution cannot restate earlier unknown run. Confirm no external send or owner mutation.

<!-- Dashboard data permission projection; planned design only, no implementation claimed. -->

# Ownership

This file owns dashboard data permission projection at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Hide title, total and body when current scope revoked.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Dashboard data permission projection
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped dashboard projection entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing dashboard data permission projection.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteDashboardProjectionEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Hide title, total and body when current scope revoked. Confirm no external send or owner mutation.

<!-- Cursor keyed to source scope; planned design only, no implementation claimed. -->

# Ownership

This file owns cursor keyed to source scope at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

A cursor from equal-labeled foreign dataset cannot resume current query.

# Integration

~~~text
Qualified data owner evidence
   ↓
Cursor keyed to source scope
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped cursor entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing cursor keyed to source scope.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteCursorEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: A cursor from equal-labeled foreign dataset cannot resume current query. Confirm no external send or owner mutation.

<!-- Projection and owner reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns projection and owner reconciliation at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Preserve USD100 posted and USD25 pending as separate values.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Projection and owner reconciliation
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped projection reconciliation entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing projection and owner reconciliation.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteProjectionReconciliationEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Preserve USD100 posted and USD25 pending as separate values. Confirm no external send or owner mutation.

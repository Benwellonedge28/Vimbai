<!-- Dashboard source cut binding; planned design only, no implementation claimed. -->

# Ownership

This file owns dashboard source cut binding at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Partial page faults cannot yield a verified complete count.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Dashboard source cut binding
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped snapshot binding entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing dashboard source cut binding.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteSnapshotBindingEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Partial page faults cannot yield a verified complete count. Confirm no external send or owner mutation.

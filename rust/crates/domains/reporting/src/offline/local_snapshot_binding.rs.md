<!-- Offline snapshot access evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns offline snapshot access evidence at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Stale authorization cannot reveal protected metadata from cached report.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Offline snapshot access evidence
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped local snapshot binding entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing offline snapshot access evidence.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteLocalSnapshotBindingEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Stale authorization cannot reveal protected metadata from cached report. Confirm no external send or owner mutation.

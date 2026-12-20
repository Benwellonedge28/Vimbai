<!-- Live versus issued view selection; planned design only, no implementation claimed. -->

# Ownership

This file owns live versus issued view selection at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Repair of live snapshot never overwrites issued bytes.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Live versus issued view selection
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped live snapshot entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing live versus issued view selection.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteLiveSnapshotEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Repair of live snapshot never overwrites issued bytes. Confirm no external send or owner mutation.

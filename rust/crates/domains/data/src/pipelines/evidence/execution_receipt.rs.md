<!-- Run receipt reader; planned design only, no implementation claimed. -->

# Ownership

This file owns run receipt reader at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Legacy empty output with no execution receipt has unknown query status.

# Integration

~~~text
Qualified data owner evidence
   ↓
Run receipt reader
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped execution receipt entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing run receipt reader.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteExecutionReceiptEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Legacy empty output with no execution receipt has unknown query status. Confirm no external send or owner mutation.

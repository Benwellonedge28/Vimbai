<!-- Observed distribution evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns observed distribution evidence only at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Two verified receipts and one ACK remain distinct, no dispatch.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Observed distribution evidence only
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped distribution evidence entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing observed distribution evidence only.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteDistributionEvidenceEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Two verified receipts and one ACK remain distinct, no dispatch. Confirm no external send or owner mutation.

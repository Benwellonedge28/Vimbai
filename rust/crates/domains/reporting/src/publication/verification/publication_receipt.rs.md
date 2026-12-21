<!-- Receipt exact edition binding; planned design only, no implementation claimed. -->

# Ownership

This file owns receipt exact edition binding at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

A changed content digest invalidates previous issuance proof.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Receipt exact edition binding
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped publication receipt entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing receipt exact edition binding.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompletePublicationReceiptEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: A changed content digest invalidates previous issuance proof. Confirm no external send or owner mutation.

<!-- Read-only recipient outcome summary; planned design only, no implementation claimed. -->

# Ownership

This file owns read-only recipient outcome summary at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Two receipts proven and one provider ACK remains unconfirmed.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Read-only recipient outcome summary
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped distribution summary entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing read-only recipient outcome summary.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteDistributionSummaryEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Two receipts proven and one provider ACK remains unconfirmed. Confirm no external send or owner mutation.

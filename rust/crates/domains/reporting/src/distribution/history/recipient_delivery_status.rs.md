<!-- Per-recipient receipt classification; planned design only, no implementation claimed. -->

# Ownership

This file owns per-recipient receipt classification at a scoped read cut.

# Does not own

This file does not own actual delivery, source mutation, payment or permission issuance.

# Invariants

Provider ACK not delivery for the third recipient.

# Integration

~~~text
Qualified reporting owner evidence
   ↓
Per-recipient receipt classification
   ↓
Authorized reviewer or projection reader
~~~

# Scalability

Read scoped recipient delivery status entries through stable indexed pages without widening query scope.

# Determinism

Pin evidence cut, owner IDs and applicable edition before reproducing per-recipient receipt classification.

# Resource safety

Present incomplete or revoked results without exposing source metadata or changing owner state.

# Errors

IncompleteRecipientDeliveryStatusEvidence, WrongScope.

# Serialization

Encode immutable owner references, observation cut and typed evidence state separately from display values.

# Testing

**Proposed; NotRun.** Synthetic: Provider ACK not delivery for the third recipient. Confirm no external send or owner mutation.

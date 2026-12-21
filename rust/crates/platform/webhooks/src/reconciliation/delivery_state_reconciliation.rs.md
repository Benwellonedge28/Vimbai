<!-- Unresolved original webhook attempt; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciling stored history after a lost reply and later revocation.

# Does not own

This file does not own new sends, alternate destination or regaining access.

# Invariants

Revocation prevents dispatch, preserves history and does not turn unknown into confirmed failure.

# Integration

~~~text
Original attempt, stored evidence and revocation
   ↓
Unresolved original webhook attempt
   ↓
Operations hold queue
~~~

# Scalability

Page scoped unresolved attempts.

# Determinism

Keep immutable original attempt refs.

# Resource safety

Use existing evidence only when destination revoked; no external contact.

# Errors

ReceiptUnknown and DestinationRevoked stay distinct.

# Serialization

Record original IDs and separate approved-at and current evidence.

# Testing

**Proposed; NotRun.** Lose reply then revoke, preserve unknown history without any send or alternative.

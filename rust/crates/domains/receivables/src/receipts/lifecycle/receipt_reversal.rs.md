<!-- Keep reversal evidence distinct from fund transfer; planned design only, no implementation claimed. -->

# Ownership

This file owns USD5 qualified inverse may restore USD75 due once.

# Does not own

This file does not own Credentials, network operations, payment execution, and authoritative journal mutation.

# Invariants

No bank movement or removing original receipt.

# Integration

~~~text
Original application and qualified linked inverse
   ↓
Keep reversal evidence distinct from fund transfer
   ↓
Authorized administrative and historical evidence consumers
~~~

# Scalability

Page scoped facts and receipts under a fixed complete cut.

# Determinism

Pin original stable ID, exact native roles and effective revision.

# Resource safety

No mutation or disclosure from missing or stale proof.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact scoped original evidence with separate qualification status.

# Testing

**Proposed; NotRun.** USD 100 due and USD 30 verified but unapplied leaves USD 100 due. Qualified application makes USD 70 due and retry leaves it there. A USD 5 reversal points to original and raises amount due to USD 75 once.

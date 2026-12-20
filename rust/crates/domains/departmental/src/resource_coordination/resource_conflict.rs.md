<!-- In-transit exclusive conflict; planned design only, no implementation claimed. -->

# Ownership

This file owns identify unresolved custody preventing exclusive reservation.

# Does not own

This file does not own changing custody or stock disposition.

# Invariants

Seven dispatched/six accepted leaves one transit unit not exclusively reassignable.

# Integration

~~~text
Inventory receipts and competing resource request
   ↓
In-transit exclusive conflict
   ↓
Resource planning gate
~~~

# Scalability

Partition by exact resource/window.

# Determinism

Use current owner-qualified custody.

# Resource safety

No decrement or reassign on missing outcome.

# Errors

CustodyConflict, OwnerReceiptUnknown.

# Serialization

Reference affected resource and separate dispatch/receipt proof.

# Testing

**Proposed; NotRun.** Attempt concurrent exclusivity for in-transit unit; reject.

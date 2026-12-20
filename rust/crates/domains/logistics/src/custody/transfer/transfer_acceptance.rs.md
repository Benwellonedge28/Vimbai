<!-- Immutable custody receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify destination receipt and original custody transition evidence.

# Does not own

This file does not own authorizing refunds or dispatch.

# Invariants

Reply loss after seven accepted resolves original receipt only; equal counts cannot validate exchanged custodians.

# Integration

~~~text
Expected predecessor and correct receiving authority
   ↓
Immutable custody receipt
   ↓
Custody projection
~~~

# Scalability

Serialize per transfer slice.

# Determinism

Pin original operation and matching custodian IDs.

# Resource safety

Preserve old custody when outcome unknown.

# Errors

CustodianMismatch and OutcomeUnknown.

# Serialization

Keep original/receiving authorities and exact quantity.

# Testing

**Proposed; NotRun.** Crash after commit; repeats never add another seven.

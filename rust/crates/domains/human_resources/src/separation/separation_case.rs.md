<!-- Qualified exit case evidence states; planned design only, no implementation claimed. -->

# Ownership

This file owns track requested notice, confirmed exit and independent owner outcomes.

# Does not own

This file does not own granting or revoking access directly.

# Invariants

Notices and future acknowledgment don't mark separation completed with final pay or access.

# Integration

~~~text
Original notice and optional exit/owner receipts
   ↓
Qualified exit case evidence states
   ↓
Offboarding case read
~~~

# Scalability

Page case stages separately.

# Determinism

Use verified exact dates and scoped receipts.

# Resource safety

Do not promote absent outcomes.

# Errors

SeparationPending, OwnerResultUnknown.

# Serialization

Keep original historic work and distinct exit proof states.

# Testing

**Proposed; NotRun.** Confirm a future notice, show case awaiting actual exit.

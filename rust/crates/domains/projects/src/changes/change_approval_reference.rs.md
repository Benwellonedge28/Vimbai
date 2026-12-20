<!-- Exact approval reference for scoped change; planned design only, no implementation claimed. -->

# Ownership

This file owns verify immutable approval applies to same expected baseline/version.

# Does not own

This file does not own enacting or reapproving change.

# Invariants

Changing basis from A to B invalidates applicability of existing A approval.

# Integration

~~~text
Scoped receipt, change digest and basis
   ↓
Exact approval reference for scoped change
   ↓
Project approval gate
~~~

# Scalability

Resolve exact scoped receipts only.

# Determinism

Pin original edition and expected live baseline.

# Resource safety

No reused authorization after switch.

# Errors

ApprovalBasisMismatch.

# Serialization

Keep approved historical record and new needed review link.

# Testing

**Proposed; NotRun.** Submit on B using A approval; refuse.

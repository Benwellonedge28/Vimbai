<!-- Original contribution receipt and partner link reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns matching each committed contribution to its original partner and effect evidence.

# Does not own

This file does not own retrying writes or performing partner identity migration.

# Invariants

Equal totals do not excuse changed partner link. Lost reply resolves original durable contribution, not a second operation.

# Integration

~~~text
Original contribution and approved migration mapping
   ↓
Original contribution receipt and partner link reconciliation
   ↓
Recovery and migration validation
~~~

# Scalability

Stream sorted evidence and page inconsistencies.

# Determinism

Pin original operation and both snapshots.

# Resource safety

Original state remains unchanged on any unqualified match.

# Errors

WrongPartner, ReceiptConflict and OutcomeUnknown differ.

# Serialization

Store scoped source and staged partner links plus qualified owner receipt.

# Testing

**Proposed; NotRun.** Lose apply response; lookup returns one effect. Swap partner with equal totals and block migration.

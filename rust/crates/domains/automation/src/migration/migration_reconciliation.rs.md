<!-- Legacy labels versus qualified effects; planned design only, no implementation claimed. -->

# Ownership

This file owns checking identity, historical labels and existing receipt linkage.

# Does not own

This file does not own repairing effects or creating missing receipts.

# Invariants

Legacy Complete remains visible where authorized but is unqualified without owner evidence.

# Integration

~~~text
Source and staged run records
   ↓
Legacy labels versus qualified effects
   ↓
Cutover review
~~~

# Scalability

Page ordered scoped comparisons.

# Determinism

Pin snapshots and mapping revision.

# Resource safety

Read-only verification; do not dispatch historical work.

# Errors

UnqualifiedLegacy and ReceiptMismatch remain explicit.

# Serialization

Record original labels and qualified outcome independently.

# Testing

**Proposed; NotRun.** Complete without receipts remains unqualified; no replay.

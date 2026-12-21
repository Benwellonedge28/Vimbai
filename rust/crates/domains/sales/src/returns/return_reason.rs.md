<!-- Represent qualified reason as metadata and no automatic refund; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent qualified reason as metadata and no automatic refund.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

A return/replay requires exact owner identity and cannot award a second unit. Reason accepted cannot prove qualified return while conflict persists.

# Integration

~~~text
Qualified scoped return reason records and original exact edition references
   ↓
Represent qualified reason as metadata and no automatic refund
   ↓
sales returns readers and reviewers
~~~

# Scalability

Index scoped return reason records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying return reason; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving return reason metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible return reason proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified return reason status with exact values

# Testing

**Proposed; NotRun.** Reason accepted cannot prove qualified return while conflict persists

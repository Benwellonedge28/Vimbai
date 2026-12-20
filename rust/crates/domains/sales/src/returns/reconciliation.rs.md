<!-- Compare return original scope and typed effect separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare return original scope and typed effect separately.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

A return/replay requires exact owner identity and cannot award a second unit. Changed payload same original operation rejects without replacement.

# Integration

~~~text
Qualified scoped reconciliation records and original exact edition references
   ↓
Compare return original scope and typed effect separately
   ↓
sales returns readers and reviewers
~~~

# Scalability

Index scoped reconciliation records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying reconciliation; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving reconciliation metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible reconciliation proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified reconciliation status with exact values

# Testing

**Proposed; NotRun.** Changed payload same original operation rejects without replacement

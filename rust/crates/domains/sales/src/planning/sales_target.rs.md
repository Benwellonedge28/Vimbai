<!-- Keep target exact currency and time window separate from outcomes; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep target exact currency and time window separate from outcomes.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Historical snapshots retain original watermark, currency scope and completeness status. Incompatible currency or missing observed outcome no implied achievement.

# Integration

~~~text
Qualified scoped sales target records and original exact edition references
   ↓
Keep target exact currency and time window separate from outcomes
   ↓
sales planning readers and reviewers
~~~

# Scalability

Index scoped sales target records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying sales target; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving sales target metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible sales target proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified sales target status with exact values

# Testing

**Proposed; NotRun.** Incompatible currency or missing observed outcome no implied achievement

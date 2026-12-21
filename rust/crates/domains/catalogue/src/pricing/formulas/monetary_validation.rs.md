<!-- Check exact currency and expected field types; planned design only, no implementation claimed. -->

# Ownership

This file owns Check exact currency and expected field types.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. Missing currency doesn't allow reinterpretation of accepted old price.

# Integration

~~~text
Qualified scoped monetary validation records and original exact edition references
   ↓
Check exact currency and expected field types
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped monetary validation records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying monetary validation; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving monetary validation metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible monetary validation proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified monetary validation status with exact values

# Testing

**Proposed; NotRun.** Missing currency doesn't allow reinterpretation of accepted old price

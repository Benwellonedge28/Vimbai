<!-- Evaluate price scope, currency and valid effectivity; planned design only, no implementation claimed. -->

# Ownership

This file owns Evaluate price scope, currency and valid effectivity.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. Foreign scope same amount not accepted, original R1 unaffected.

# Integration

~~~text
Qualified scoped applicability records and original exact edition references
   ↓
Evaluate price scope, currency and valid effectivity
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped applicability records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying applicability; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving applicability metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible applicability proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified applicability status with exact values

# Testing

**Proposed; NotRun.** Foreign scope same amount not accepted, original R1 unaffected

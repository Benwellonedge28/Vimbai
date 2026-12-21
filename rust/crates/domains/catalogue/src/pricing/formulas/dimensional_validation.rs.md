<!-- Reject invalid dimension binding before evaluation; planned design only, no implementation claimed. -->

# Ownership

This file owns Reject invalid dimension binding before evaluation.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. Known old accepted quote remains while unsupported successor blocked.

# Integration

~~~text
Qualified scoped dimensional validation records and original exact edition references
   ↓
Reject invalid dimension binding before evaluation
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped dimensional validation records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying dimensional validation; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving dimensional validation metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible dimensional validation proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified dimensional validation status with exact values

# Testing

**Proposed; NotRun.** Known old accepted quote remains while unsupported successor blocked

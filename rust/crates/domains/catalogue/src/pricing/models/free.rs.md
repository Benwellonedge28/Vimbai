<!-- Require explicit qualified zero-price edition rather than fallback; planned design only, no implementation claimed. -->

# Ownership

This file owns Require explicit qualified zero-price edition rather than fallback.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. R2 missing price does not infer free or alter R1.

# Integration

~~~text
Qualified scoped free records and original exact edition references
   ↓
Require explicit qualified zero-price edition rather than fallback
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped free records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying free; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving free metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible free proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified free status with exact values

# Testing

**Proposed; NotRun.** R2 missing price does not infer free or alter R1

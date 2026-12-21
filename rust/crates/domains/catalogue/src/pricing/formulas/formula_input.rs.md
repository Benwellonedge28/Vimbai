<!-- Bind exact user quantities and units from authoritative source proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact user quantities and units from authoritative source proof.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Earlier accepted price and provenance stay immutable; later editions apply only in qualified contexts. New inputs in R2 never overwrite accepted R1 representation.

# Integration

~~~text
Qualified scoped formula input records and original exact edition references
   ↓
Bind exact user quantities and units from authoritative source proof
   ↓
catalogue pricing readers and reviewers
~~~

# Scalability

Index scoped formula input records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying formula input; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving formula input metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible formula input proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified formula input status with exact values

# Testing

**Proposed; NotRun.** New inputs in R2 never overwrite accepted R1 representation

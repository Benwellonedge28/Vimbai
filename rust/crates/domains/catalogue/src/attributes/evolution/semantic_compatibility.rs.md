<!-- Compare exact prior and successor attribute semantic mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare exact prior and successor attribute semantic mapping.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Preserve exact source references across staging, compare identity rather than counts, and resolve original operation idempotently. Equal counts but changed meanings and swapped links block migration.

# Integration

~~~text
Qualified scoped semantic compatibility records and original exact edition references
   ↓
Compare exact prior and successor attribute semantic mapping
   ↓
catalogue attributes readers and reviewers
~~~

# Scalability

Index scoped semantic compatibility records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying semantic compatibility; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving semantic compatibility metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible semantic compatibility proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified semantic compatibility status with exact values

# Testing

**Proposed; NotRun.** Equal counts but changed meanings and swapped links block migration

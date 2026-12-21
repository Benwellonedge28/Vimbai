<!-- Preserve absent, explicit false and true distinctions under migration; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve absent, explicit false and true distinctions under migration.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Preserve exact source references across staging, compare identity rather than counts, and resolve original operation idempotently. Absent not false after stage resume.

# Integration

~~~text
Qualified scoped boolean records and original exact edition references
   ↓
Preserve absent, explicit false and true distinctions under migration
   ↓
catalogue attributes readers and reviewers
~~~

# Scalability

Index scoped boolean records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying boolean; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving boolean metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible boolean proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified boolean status with exact values

# Testing

**Proposed; NotRun.** Absent not false after stage resume

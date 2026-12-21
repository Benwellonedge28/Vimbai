<!-- Preserve original issued sale link under exact Book revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve original issued sale link under exact Book revision.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

A return/replay requires exact owner identity and cannot award a second unit. Equal amount and foreign sale id do not satisfy original eligibility.

# Integration

~~~text
Qualified scoped original sale reference records and original exact edition references
   ↓
Preserve original issued sale link under exact Book revision
   ↓
sales returns readers and reviewers
~~~

# Scalability

Index scoped original sale reference records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying original sale reference; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving original sale reference metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible original sale reference proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified original sale reference status with exact values

# Testing

**Proposed; NotRun.** Equal amount and foreign sale id do not satisfy original eligibility

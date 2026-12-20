<!-- Represent qualified failure explicitly separate from unknown owner result; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent qualified failure explicitly separate from unknown owner result.

# Does not own

This file does not own Independent owner authority, contacting customers, stock movements, settlement, or Ledger posting.

# Invariants

Owner-specific outcome uncertainty must be resolved under original identity before any retry. Crash after reservation cannot translate unknown invoice outcome to failed.

# Integration

~~~text
Qualified scoped failed fulfilment records and original exact edition references
   ↓
Represent qualified failure explicitly separate from unknown owner result
   ↓
sales fulfilment readers and reviewers
~~~

# Scalability

Index scoped failed fulfilment records at fixed owner cut and paginate without claiming incomplete results as complete

# Determinism

Bind exact scoped source IDs, field evidence and revision before qualifying failed fulfilment; replay never produces duplicate effects

# Resource safety

Apply live scope before retrieving failed fulfilment metadata, restrict leak-prone errors, use bounded Safe Rust

# Errors

Unknown, stale or incompatible failed fulfilment proof remains explicit and cannot elevate another owner state

# Serialization

Typed Book, source ID, revision, cut and qualified failed fulfilment status with exact values

# Testing

**Proposed; NotRun.** Crash after reservation cannot translate unknown invoice outcome to failed

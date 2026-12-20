<!-- Qualify exact scoped terms used to measure accepted units; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify exact scoped terms used to measure accepted units.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Bill total doesn't replace accepted basis

# Integration

~~~text
Qualified quoted price2.50 and quantity9
   ↓
Qualify exact scoped terms used to measure accepted units
   ↓
Matching reviewer
~~~

# Scalability

Use scoped price evidence indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for price evidence independently of equal values

# Resource safety

Check current authority before exposing price evidence data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible price evidence evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct price evidence status

# Testing

**Proposed; NotRun.** USD22.50 supported and2.50 variance

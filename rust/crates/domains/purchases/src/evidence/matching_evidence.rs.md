<!-- Retain exact comparable value and distinct mismatch reasons; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain exact comparable value and distinct mismatch reasons.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Wrong supplier and held item fail qualification

# Integration

~~~text
Approved bill and qualified acceptance proof
   ↓
Retain exact comparable value and distinct mismatch reasons
   ↓
Reconciliation dashboard
~~~

# Scalability

Use scoped matching evidence indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for matching evidence independently of equal values

# Resource safety

Check current authority before exposing matching evidence data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible matching evidence evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct matching evidence status

# Testing

**Proposed; NotRun.** 25 billed with22.50 supported and2.50 held

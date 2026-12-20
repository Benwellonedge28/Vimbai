<!-- Maintain separate order, delivered, accepted and held quantity evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain separate order, delivered, accepted and held quantity evidence.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

No cross-stage promotion by matching amounts

# Integration

~~~text
Warehouse and inspection facts
   ↓
Maintain separate order, delivered, accepted and held quantity evidence
   ↓
Purchases projection
~~~

# Scalability

Use scoped invariants indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for invariants independently of equal values

# Resource safety

Check current authority before exposing invariants data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible invariants evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct invariants status

# Testing

**Proposed; NotRun.** 12 ordered10 received9 accepted1 held

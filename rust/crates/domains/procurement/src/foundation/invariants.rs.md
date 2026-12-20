<!-- Separate approved demand from authorized order and stock effects; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate approved demand from authorized order and stock effects.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Valid demand alone creates no acquisition or payable

# Integration

~~~text
Requirement/ref authorization facts
   ↓
Separate approved demand from authorized order and stock effects
   ↓
Requisition state projection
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

**Proposed; NotRun.** Approved 12 but no issuance authority remains demand

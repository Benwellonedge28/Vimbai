<!-- Correlate qualified milestone and precise quantity stage; planned design only, no implementation claimed. -->

# Ownership

This file owns Correlate qualified milestone and precise quantity stage.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Scheduled or shipped milestones aren't accepted

# Integration

~~~text
Published plan and inspected receipts
   ↓
Correlate qualified milestone and precise quantity stage
   ↓
Performance reconciliation
~~~

# Scalability

Use scoped milestones indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for milestones independently of equal values

# Resource safety

Check current authority before exposing milestones data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible milestones evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct milestones status

# Testing

**Proposed; NotRun.** 12 ordered,10 received,9 accepted

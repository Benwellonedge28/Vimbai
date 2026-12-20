<!-- Retain rejected or returned portion independently of refund; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain rejected or returned portion independently of refund.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Buyer rejection doesn't execute financial movement

# Integration

~~~text
Qualified disposition and original item ref
   ↓
Retain rejected or returned portion independently of refund
   ↓
Returns view
~~~

# Scalability

Use scoped rejection indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for rejection independently of equal values

# Resource safety

Check current authority before exposing rejection data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible rejection evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct rejection status

# Testing

**Proposed; NotRun.** One of two returned and one credit, no refund

<!-- Represent exact quantities with explicit units; planned design only, no implementation claimed. -->

# Ownership

This file owns Represent exact quantities with explicit units.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Duplicated receipt doesn't increase count

# Integration

~~~text
Common dimensional quantities and qualified receipt proof
   ↓
Represent exact quantities with explicit units
   ↓
Matching preflight
~~~

# Scalability

Use scoped quantities indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for quantities independently of equal values

# Resource safety

Check current authority before exposing quantities data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible quantities evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct quantities status

# Testing

**Proposed; NotRun.** Replay 9 accepted and held one remains separate

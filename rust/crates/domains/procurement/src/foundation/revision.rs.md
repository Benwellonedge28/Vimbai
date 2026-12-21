<!-- Keep monotonic immutable procurement revision relationship; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep monotonic immutable procurement revision relationship.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Revision R1 proof cannot authorize amended terms R2

# Integration

~~~text
Expected current version and approved action
   ↓
Keep monotonic immutable procurement revision relationship
   ↓
Admission check
~~~

# Scalability

Use scoped revision indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for revision independently of equal values

# Resource safety

Check current authority before exposing revision data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible revision evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct revision status

# Testing

**Proposed; NotRun.** Change price under old R1 signature refuses

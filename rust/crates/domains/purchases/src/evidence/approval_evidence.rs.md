<!-- Confirm approval belongs to exact purchase intent revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Confirm approval belongs to exact purchase intent revision.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Changed prices or supplier cannot use earlier approval

# Integration

~~~text
Verified scoped decision and expected edition
   ↓
Confirm approval belongs to exact purchase intent revision
   ↓
Purchase admission
~~~

# Scalability

Use scoped approval evidence indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for approval evidence independently of equal values

# Resource safety

Check current authority before exposing approval evidence data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible approval evidence evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct approval evidence status

# Testing

**Proposed; NotRun.** V1 approval with modified V2 rejected

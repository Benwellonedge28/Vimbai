<!-- Carry exact units and authority stage through comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry exact units and authority stage through comparison.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Offered amount or intended delivery not authoritative accepted proof

# Integration

~~~text
Independent warehouse/inspection facts
   ↓
Carry exact units and authority stage through comparison
   ↓
Purchase line matching
~~~

# Scalability

Use scoped quantity evidence indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for quantity evidence independently of equal values

# Resource safety

Check current authority before exposing quantity evidence data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible quantity evidence evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct quantity evidence status

# Testing

**Proposed; NotRun.** 12 ordered10 observed9 accepted and1 held

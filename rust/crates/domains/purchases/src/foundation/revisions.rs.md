<!-- Retain immutable expected purchase revision lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain immutable expected purchase revision lineage.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Change vendor or price requires current valid proof

# Integration

~~~text
Authorized amendment and exact intent digest
   ↓
Retain immutable expected purchase revision lineage
   ↓
Purchase write guard
~~~

# Scalability

Use scoped revisions indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for revisions independently of equal values

# Resource safety

Check current authority before exposing revisions data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible revisions evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct revisions status

# Testing

**Proposed; NotRun.** V1 approval rejected for V2

<!-- Distinguish stale, rejected and receipt unknown evidence states; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinguish stale, rejected and receipt unknown evidence states.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

A missing reply never authorizes new operation

# Integration

~~~text
Original intent and scoped result
   ↓
Distinguish stale, rejected and receipt unknown evidence states
   ↓
Ingestion audit
~~~

# Scalability

Use scoped errors indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for errors independently of equal values

# Resource safety

Check current authority before exposing errors data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible errors evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct errors status

# Testing

**Proposed; NotRun.** Lost reply resolves original or remains unknown

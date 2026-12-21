<!-- Define read envelope with exact cut and scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Define read envelope with exact cut and scope.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Query resume can't disclose after approval revocation

# Integration

~~~text
Current grant and exact view cut
   ↓
Define read envelope with exact cut and scope
   ↓
Audit workflow
~~~

# Scalability

Use scoped query indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for query independently of equal values

# Resource safety

Check current authority before exposing query data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible query evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct query status

# Testing

**Proposed; NotRun.** Revocation after export build prevents serving bytes

<!-- Define Book-scoped purchase and line stable ids; planned design only, no implementation claimed. -->

# Ownership

This file owns Define Book-scoped purchase and line stable ids.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Display document number not globally stable identity

# Integration

~~~text
Qualified supplier issuer and exact document ref
   ↓
Define Book-scoped purchase and line stable ids
   ↓
Purchase registry
~~~

# Scalability

Use scoped identifiers indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for identifiers independently of equal values

# Resource safety

Check current authority before exposing identifiers data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible identifiers evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct identifiers status

# Testing

**Proposed; NotRun.** Same supplier label and invoice number across Books remain distinct

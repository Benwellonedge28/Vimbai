<!-- Validate scoped identity and unit before exact amount comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate scoped identity and unit before exact amount comparison.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Tolerance cannot rescue wrong scope or unit

# Integration

~~~text
Approved terms, supplier issuer and Common exact basis
   ↓
Validate scoped identity and unit before exact amount comparison
   ↓
Purchase bill comparison
~~~

# Scalability

Use scoped validation indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for validation independently of equal values

# Resource safety

Check current authority before exposing validation data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible validation evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct validation status

# Testing

**Proposed; NotRun.** USD25 from wrong supplier fails despite close amount

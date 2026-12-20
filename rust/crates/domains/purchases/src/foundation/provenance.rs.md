<!-- Preserve qualified source issuer and Book alongside document number; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve qualified source issuer and Book alongside document number.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Same labels from different issuers remain distinct

# Integration

~~~text
Qualified origin metadata and source digest
   ↓
Preserve qualified source issuer and Book alongside document number
   ↓
Document intake
~~~

# Scalability

Use scoped provenance indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for provenance independently of equal values

# Resource safety

Check current authority before exposing provenance data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible provenance evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct provenance status

# Testing

**Proposed; NotRun.** Same number in two Books distinct

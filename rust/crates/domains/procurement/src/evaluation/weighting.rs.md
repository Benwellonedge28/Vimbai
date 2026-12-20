<!-- Retain exact authorized scoring weights for audit; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain exact authorized scoring weights for audit.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Small difference not fabricated by rounding or list order

# Integration

~~~text
Approved criterion weighting facts
   ↓
Retain exact authorized scoring weights for audit
   ↓
Scoring reviewer
~~~

# Scalability

Use scoped weighting indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for weighting independently of equal values

# Resource safety

Check current authority before exposing weighting data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible weighting evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct weighting status

# Testing

**Proposed; NotRun.** Equal outcomes under same weights remain tied

<!-- Distinguish admissible, unresolved and rejected submissions administratively; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinguish admissible, unresolved and rejected submissions administratively.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Unknown required proof cannot be admitted or ranked by default

# Integration

~~~text
Mandatory criterion policy and scoped submission proof
   ↓
Distinguish admissible, unresolved and rejected submissions administratively
   ↓
Evaluation preview
~~~

# Scalability

Use scoped eligibility check indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for eligibility check independently of equal values

# Resource safety

Check current authority before exposing eligibility check data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible eligibility check evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct eligibility check status

# Testing

**Proposed; NotRun.** Equal ranked candidates cannot be auto-awarded

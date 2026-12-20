<!-- Resolve rankings only under applicable tie policy; planned design only, no implementation claimed. -->

# Ownership

This file owns Resolve rankings only under applicable tie policy.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

List position cannot adjudicate tied submissions

# Integration

~~~text
Qualified scores and published tie criteria
   ↓
Resolve rankings only under applicable tie policy
   ↓
Award proposal review
~~~

# Scalability

Use scoped ranking indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for ranking independently of equal values

# Resource safety

Check current authority before exposing ranking data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible ranking evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct ranking status

# Testing

**Proposed; NotRun.** Equal values with absent tie criteria no award

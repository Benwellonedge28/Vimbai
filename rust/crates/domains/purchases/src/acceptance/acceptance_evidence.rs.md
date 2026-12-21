<!-- Bind exact inspection outcome to line and observation scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact inspection outcome to line and observation scope.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Held items don't qualify as accepted

# Integration

~~~text
Qualified inspection and destination evidence
   ↓
Bind exact inspection outcome to line and observation scope
   ↓
Purchases matching
~~~

# Scalability

Use scoped acceptance evidence indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for acceptance evidence independently of equal values

# Resource safety

Check current authority before exposing acceptance evidence data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible acceptance evidence evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct acceptance evidence status

# Testing

**Proposed; NotRun.** Replay accepted nine exactly once

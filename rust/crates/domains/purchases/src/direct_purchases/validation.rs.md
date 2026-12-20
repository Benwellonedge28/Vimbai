<!-- Validate exact direct purchase scope and approved proposal revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Validate exact direct purchase scope and approved proposal revision.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Old approval cannot authenticate changed vendor, unit or price

# Integration

~~~text
Approved scope and versioned terms
   ↓
Validate exact direct purchase scope and approved proposal revision
   ↓
Direct purchase preflight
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

**Proposed; NotRun.** Changed V2 refused until authorized proof refreshed

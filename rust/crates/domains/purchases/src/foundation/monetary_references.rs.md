<!-- Carry approved exact amounts with native currency and source basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Carry approved exact amounts with native currency and source basis.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Charges cannot be counted twice or netted in mismatched currency

# Integration

~~~text
Versioned exact values and charge source id
   ↓
Carry approved exact amounts with native currency and source basis
   ↓
Reconciliation
~~~

# Scalability

Use scoped monetary references indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for monetary references independently of equal values

# Resource safety

Check current authority before exposing monetary references data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible monetary references evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct monetary references status

# Testing

**Proposed; NotRun.** 0.01 and0.02 total0.03 once

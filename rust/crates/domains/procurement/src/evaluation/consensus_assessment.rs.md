<!-- Bind qualified consensus evidence and unresolved differences; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind qualified consensus evidence and unresolved differences.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

No quorum or explicit tie rule means unresolved

# Integration

~~~text
Exact reviewer receipts and published criteria
   ↓
Bind qualified consensus evidence and unresolved differences
   ↓
Committee view
~~~

# Scalability

Use scoped consensus assessment indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for consensus assessment independently of equal values

# Resource safety

Check current authority before exposing consensus assessment data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible consensus assessment evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct consensus assessment status

# Testing

**Proposed; NotRun.** Tie with no rule produces review required

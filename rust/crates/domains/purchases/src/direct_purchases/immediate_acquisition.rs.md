<!-- Relate independently observed direct receipt scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate independently observed direct receipt scope.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

A record named immediate still requires acceptance proof

# Integration

~~~text
Qualified receipt and owner disposition refs
   ↓
Relate independently observed direct receipt scope
   ↓
Direct purchase status
~~~

# Scalability

Use scoped immediate acquisition indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for immediate acquisition independently of equal values

# Resource safety

Check current authority before exposing immediate acquisition data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible immediate acquisition evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct immediate acquisition status

# Testing

**Proposed; NotRun.** Held one not allocated to accepted balance

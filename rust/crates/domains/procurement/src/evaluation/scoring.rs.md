<!-- Record exact criterion-level qualified score basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Record exact criterion-level qualified score basis.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Do not compare unverified criteria as zeros

# Integration

~~~text
Verified assessment and frozen weights
   ↓
Record exact criterion-level qualified score basis
   ↓
Evaluation output
~~~

# Scalability

Use scoped scoring indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for scoring independently of equal values

# Resource safety

Check current authority before exposing scoring data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible scoring evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct scoring status

# Testing

**Proposed; NotRun.** Two equal qualified scores stay equal

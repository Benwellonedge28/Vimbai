<!-- Keep direct acquisition record and each owner's evidence stage distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep direct acquisition record and each owner's evidence stage distinct.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Direct path never infers acceptance from observed count

# Integration

~~~text
Qualified supplier and warehouse facts
   ↓
Keep direct acquisition record and each owner's evidence stage distinct
   ↓
Purchase display
~~~

# Scalability

Use scoped direct purchase indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for direct purchase independently of equal values

# Resource safety

Check current authority before exposing direct purchase data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible direct purchase evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct direct purchase status

# Testing

**Proposed; NotRun.** 10 received and9 qualified with1 held

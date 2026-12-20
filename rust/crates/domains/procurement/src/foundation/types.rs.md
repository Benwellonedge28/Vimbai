<!-- Define exact staged procurement quantity and money shapes; planned design only, no implementation claimed. -->

# Ownership

This file owns Define exact staged procurement quantity and money shapes.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Dispatched and accepted are distinct quantity attributes

# Integration

~~~text
Common money units and independent stage evidence
   ↓
Define exact staged procurement quantity and money shapes
   ↓
Procurement read models
~~~

# Scalability

Use scoped types indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for types independently of equal values

# Resource safety

Check current authority before exposing types data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible types evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct types status

# Testing

**Proposed; NotRun.** 12 ordered 10 received 9 accepted 1 held

<!-- Keep exact declared price and accepted matching basis distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep exact declared price and accepted matching basis distinct.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Matching arithmetic cannot admit held quantity

# Integration

~~~text
Qualified exact Common Money and accepted line proof
   ↓
Keep exact declared price and accepted matching basis distinct
   ↓
Match inputs
~~~

# Scalability

Use scoped monetary inputs indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for monetary inputs independently of equal values

# Resource safety

Check current authority before exposing monetary inputs data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible monetary inputs evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct monetary inputs status

# Testing

**Proposed; NotRun.** USD25 less supported22.50 variance2.50

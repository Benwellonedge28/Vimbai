<!-- Store reviewer observation exact edition and criterion context; planned design only, no implementation claimed. -->

# Ownership

This file owns Store reviewer observation exact edition and criterion context.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

One reviewer input isn't consensus or award

# Integration

~~~text
Scoped assessor decisions
   ↓
Store reviewer observation exact edition and criterion context
   ↓
Consensus preparation
~~~

# Scalability

Use scoped individual assessment indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for individual assessment independently of equal values

# Resource safety

Check current authority before exposing individual assessment data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible individual assessment evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct individual assessment status

# Testing

**Proposed; NotRun.** Two equal individual inputs remain under review without tie policy

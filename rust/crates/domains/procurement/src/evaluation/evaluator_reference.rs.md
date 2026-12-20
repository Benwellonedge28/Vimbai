<!-- Track evaluator scope and revocable grants; planned design only, no implementation claimed. -->

# Ownership

This file owns Track evaluator scope and revocable grants.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

A reviewer seen previously isn't automatically permitted now

# Integration

~~~text
Current access proof and qualified evaluator identity
   ↓
Track evaluator scope and revocable grants
   ↓
Evaluation evidence view
~~~

# Scalability

Use scoped evaluator reference indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for evaluator reference independently of equal values

# Resource safety

Check current authority before exposing evaluator reference data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible evaluator reference evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct evaluator reference status

# Testing

**Proposed; NotRun.** Revoke user after export prep denies read

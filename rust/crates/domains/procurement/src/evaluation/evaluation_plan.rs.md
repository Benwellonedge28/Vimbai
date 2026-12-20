<!-- Freeze applicable assessment approach before evidence comparison; planned design only, no implementation claimed. -->

# Ownership

This file owns Freeze applicable assessment approach before evidence comparison.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Plan amendments not implicitly applied after scoring

# Integration

~~~text
Approved plan edition and evaluation scope
   ↓
Freeze applicable assessment approach before evidence comparison
   ↓
Evaluation proposal read
~~~

# Scalability

Use scoped evaluation plan indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for evaluation plan independently of equal values

# Resource safety

Check current authority before exposing evaluation plan data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible evaluation plan evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct evaluation plan status

# Testing

**Proposed; NotRun.** An unresolved tie doesn't adopt ad hoc later tie rule

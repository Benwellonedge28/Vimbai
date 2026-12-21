<!-- Separate scheduled, observed and accepted event cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns Separate scheduled, observed and accepted event cuts.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Expected period is not proof service occurred

# Integration

~~~text
Trusted date context and independently qualified facts
   ↓
Separate scheduled, observed and accepted event cuts
   ↓
Schedule report
~~~

# Scalability

Use scoped effective dates indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for effective dates independently of equal values

# Resource safety

Check current authority before exposing effective dates data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible effective dates evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct effective dates status

# Testing

**Proposed; NotRun.** 3 scheduled 2 observed 1 accepted unchanged on replay

<!-- Record independently approved disqualification evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Record independently approved disqualification evidence.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

A tie or private ambiguity doesn't disqualify bidder by itself

# Integration

~~~text
Qualified authority decision and evidence refs
   ↓
Record independently approved disqualification evidence
   ↓
Evaluation case timeline
~~~

# Scalability

Use scoped disqualification indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for disqualification independently of equal values

# Resource safety

Check current authority before exposing disqualification data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible disqualification evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct disqualification status

# Testing

**Proposed; NotRun.** Tie unresolved absent effective disqualification

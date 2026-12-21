<!-- Relate certified-work status to exact authorized milestone; planned design only, no implementation claimed. -->

# Ownership

This file owns Relate certified-work status to exact authorized milestone.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Observed work isn't certified acceptance by itself

# Integration

~~~text
Qualified work record and competent acceptance
   ↓
Relate certified-work status to exact authorized milestone
   ↓
Project purchases view
~~~

# Scalability

Use scoped works acceptance indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for works acceptance independently of equal values

# Resource safety

Check current authority before exposing works acceptance data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible works acceptance evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct works acceptance status

# Testing

**Proposed; NotRun.** Two actuals and one buyer acceptance remain separate

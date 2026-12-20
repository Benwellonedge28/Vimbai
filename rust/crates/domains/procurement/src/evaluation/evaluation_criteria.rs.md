<!-- Bind exact criterion definitions to qualified evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact criterion definitions to qualified evidence.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Unknown eligibility proof cannot pass criterion by default

# Integration

~~~text
Qualified criteria versions and accepted submissions
   ↓
Bind exact criterion definitions to qualified evidence
   ↓
Scoring review
~~~

# Scalability

Use scoped evaluation criteria indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for evaluation criteria independently of equal values

# Resource safety

Check current authority before exposing evaluation criteria data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible evaluation criteria evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct evaluation criteria status

# Testing

**Proposed; NotRun.** Two equal scores with missing tie rule remain unresolved

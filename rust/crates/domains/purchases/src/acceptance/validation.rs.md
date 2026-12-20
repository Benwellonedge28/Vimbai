<!-- Verify scope and eligible amount before accepting matching proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Verify scope and eligible amount before accepting matching proof.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Wrong supplier or unit amount cannot pass via tolerance

# Integration

~~~text
Scoped inspection, purchase terms and exact currency
   ↓
Verify scope and eligible amount before accepting matching proof
   ↓
Match preflight
~~~

# Scalability

Use scoped validation indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for validation independently of equal values

# Resource safety

Check current authority before exposing validation data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible validation evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct validation status

# Testing

**Proposed; NotRun.** Invoice25, eligible22.50 and wrong supplier rejected

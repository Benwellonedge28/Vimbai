<!-- Maintain scoped draft and completed assessment case evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Maintain scoped draft and completed assessment case evidence.

# Does not own

This file does not own Supplier communications, award execution, stock moves, payments, or Ledger posting.

# Invariants

Assessment does not execute award

# Integration

~~~text
Qualified submission set and frozen scoring terms
   ↓
Maintain scoped draft and completed assessment case evidence
   ↓
Evaluation review
~~~

# Scalability

Use scoped evaluation indexes and paginate proof histories at a fixed cut with configured bounds

# Determinism

Pin source edition, original operation and exact identity for evaluation independently of equal values

# Resource safety

Check current authority before exposing evaluation data; preserve denied and unknown status without effects; Safe Rust only

# Errors

Stale, missing or incompatible evaluation evidence never defaults to qualified

# Serialization

Typed Scope, revision, original evidence cutoff, and distinct evaluation status

# Testing

**Proposed; NotRun.** Equal scores with no tie rule requires review

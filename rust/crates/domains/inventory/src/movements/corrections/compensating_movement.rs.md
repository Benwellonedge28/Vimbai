# movements/corrections/compensating_movement.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Taking a movement back: the same amount in the other direction, once.

| Rule | Where it is tested |
| --- | --- |
| With what it was then, and once | `a_mistake_is_taken_back_once_with_what_it_was` |
| Stock that is gone cannot be taken back | `stock_that_is_gone_cannot_be_taken_back` |

<!-- Append compensating count movement; planned design only, no implementation claimed. -->

# Ownership

This file owns append compensating count movement for OriginalCountRef and signed discrepancy.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Subtract approved variance from current balance while retaining old count

# Integration

~~~text
Scoped OriginalCountRef and signed discrepancy
   ↓
Append compensating count movement
   ↓
Authorized compensating movement view
~~~

# Scalability

Index by scoped compensating movement key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for compensating movement.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, OriginalCountRef and signed discrepancy, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Original eight count remains and corrected current position equals eleven.

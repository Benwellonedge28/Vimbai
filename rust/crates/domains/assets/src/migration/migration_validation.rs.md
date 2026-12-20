<!-- Certify complete per-record source correspondence; planned design only, no implementation claimed. -->

# Ownership

This file owns certify complete per-record source correspondence for BaselineCut and candidate record/edge match set.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Blocked migration does not mutate history

# Integration

~~~text
Scoped BaselineCut and candidate record/edge match set
   ↓
Certify complete per-record source correspondence
   ↓
Authorized migration validation review
~~~

# Scalability

Page scoped migration validation under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous migration validation unchanged.

# Serialization

Versioned scope, BaselineCut and candidate record/edge match set, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Equal total with swapped links remains rejected.

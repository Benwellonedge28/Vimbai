<!-- Recalculate only scoped selected edition; planned design only, no implementation claimed. -->

# Ownership

This file owns recalculate only scoped selected edition for OriginalScheduleId, revision and selected rows.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Preserve earlier reported results and data identity

# Integration

~~~text
Scoped OriginalScheduleId, revision and selected rows
   ↓
Recalculate only scoped selected edition
   ↓
Authorized recalculation review
~~~

# Scalability

Index scoped recalculation at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior recalculation and history.

# Serialization

Versioned scope, OriginalScheduleId, revision and selected rows, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Revised schedule never swaps equal-valued component inputs.

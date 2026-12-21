<!-- Separate rework completion and release review; planned design only, no implementation claimed. -->

# Ownership

This file owns separate rework completion and release review for WorkCut, candidate ordinary output and independent quality disposition.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Missing disposition yields held, never automatically released

# Integration

~~~text
Scoped WorkCut, candidate ordinary output and independent quality disposition
   ↓
Separate rework completion and release review
   ↓
Authorized readiness view
~~~

# Scalability

Index by scoped readiness key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for readiness.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, WorkCut, candidate ordinary output and independent quality disposition, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two reviewed rework items stay held.

<!-- Query historical dependency context; planned design only, no implementation claimed. -->

# Ownership

This file owns query historical dependency context for ReferenceId, BOMRevision and pinned WorkCut.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Return only explicit relationships; no inferred current substitution

# Integration

~~~text
Scoped ReferenceId, BOMRevision and pinned WorkCut
   ↓
Query historical dependency context
   ↓
Authorized where used view
~~~

# Scalability

Index by scoped where used key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for where used.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ReferenceId, BOMRevision and pinned WorkCut, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** V1 searches show original A rather than B.

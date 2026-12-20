<!-- Validate reference structure under frozen cut; planned design only, no implementation claimed. -->

# Ownership

This file owns validate reference structure under frozen cut for BOMRevision, BookId and qualified graph references.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Reject missing, cyclic or foreign component lineage

# Integration

~~~text
Scoped BOMRevision, BookId and qualified graph references
   ↓
Validate reference structure under frozen cut
   ↓
Authorized validation view
~~~

# Scalability

Index by scoped validation key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for validation.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, BOMRevision, BookId and qualified graph references, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Cross-Book component prevents new plan mapping.

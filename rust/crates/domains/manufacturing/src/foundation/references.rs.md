<!-- Preserve planning source references; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve planning source references for CatalogueRef, BOMRevision and ComponentEvidenceRef.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Return original component references for historical plans

# Integration

~~~text
Scoped CatalogueRef, BOMRevision and ComponentEvidenceRef
   ↓
Preserve planning source references
   ↓
Authorized references view
~~~

# Scalability

Index by scoped references key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for references.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, CatalogueRef, BOMRevision and ComponentEvidenceRef, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** V2 substitution does not rewrite V1 component A.

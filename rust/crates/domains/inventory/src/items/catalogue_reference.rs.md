<!-- Resolve stable catalogue reference; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve stable catalogue reference for CatalogueEdition and ItemId.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Current catalogue barcode must not replace recorded item binding

# Integration

~~~text
Scoped CatalogueEdition and ItemId
   ↓
Resolve stable catalogue reference
   ↓
Authorized catalogue reference view
~~~

# Scalability

Index by scoped catalogue reference key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for catalogue reference.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, CatalogueEdition and ItemId, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two editions using same barcode can trace separate stock.

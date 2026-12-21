<!-- Bind administrative product identity; planned design only, no implementation claimed. -->

# Ownership

This file owns bind administrative product identity for ProductId, catalogue revision and qualifying scope.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Retain inert household item reference, no physical procedure

# Integration

~~~text
Scoped ProductId, catalogue revision and qualifying scope
   ↓
Bind administrative product identity
   ↓
Authorized product reference view
~~~

# Scalability

Index by scoped product reference key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for product reference.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ProductId, catalogue revision and qualifying scope, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Mismatched Book product reference blocks plan mapping.

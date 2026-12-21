<!-- Admit reservation on exact stock version; planned design only, no implementation claimed. -->

# Ownership

This file owns admit reservation on exact stock version for PositionKey, requested units and expected revision.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Compare and commit against authorized owned quantity only

# Integration

~~~text
Scoped PositionKey, requested units and expected revision
   ↓
Admit reservation on exact stock version
   ↓
Authorized reservation contract view
~~~

# Scalability

Index by scoped reservation contract key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for reservation contract.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PositionKey, requested units and expected revision, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two six-unit requests against ten owned stock cannot both succeed.

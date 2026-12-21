<!-- Record proposal without releasing work; planned design only, no implementation claimed. -->

# Ownership

This file owns record proposal without releasing work for ChangeRequestId, expected revision and proposed scope.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Draft change never creates stock or starts work

# Integration

~~~text
Scoped ChangeRequestId, expected revision and proposed scope
   ↓
Record proposal without releasing work
   ↓
Authorized change request view
~~~

# Scalability

Index by scoped change request key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for change request.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ChangeRequestId, expected revision and proposed scope, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** V2 proposal does not inherit V1 release.

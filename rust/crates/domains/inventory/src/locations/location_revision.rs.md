<!-- Resolve prior location edition; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve prior location edition for LocationId and historical revision.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Every movement retains location key valid at original cut

# Integration

~~~text
Scoped LocationId and historical revision
   ↓
Resolve prior location edition
   ↓
Authorized location revision view
~~~

# Scalability

Index by scoped location revision key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for location revision.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, LocationId and historical revision, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Rename changes display but not prior movement linkage.

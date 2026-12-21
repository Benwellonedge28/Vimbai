<!-- Preserve canonical parentage during mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve canonical parentage during mapping for LocationId, parent and warehouse versions.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Match scoped warehouse and parent before qualifying imports

# Integration

~~~text
Scoped LocationId, parent and warehouse versions
   ↓
Preserve canonical parentage during mapping
   ↓
Authorized location hierarchy view
~~~

# Scalability

Index by scoped location hierarchy key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for location hierarchy.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, LocationId, parent and warehouse versions, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same totals with changed location-lot bindings fail cutover.

<!-- Create immutable planning revision; planned design only, no implementation claimed. -->

# Ownership

This file owns create immutable planning revision for PlanId, source revision and exact inherited references.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Revision increments without erasing original component evidence

# Integration

~~~text
Scoped PlanId, source revision and exact inherited references
   ↓
Create immutable planning revision
   ↓
Authorized revision view
~~~

# Scalability

Index by scoped revision key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for revision.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PlanId, source revision and exact inherited references, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** V2 creates successor leaving V1 visible.

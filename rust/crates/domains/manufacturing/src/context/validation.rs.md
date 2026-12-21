<!-- Validate current approval and context; planned design only, no implementation claimed. -->

# Ownership

This file owns validate current approval and context for GrantRevision, PlanRevision and exact site.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Mismatch blocks admission without effects

# Integration

~~~text
Scoped GrantRevision, PlanRevision and exact site
   ↓
Validate current approval and context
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

Book scope, GrantRevision, PlanRevision and exact site, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Old V1 approval with changed scope yields refusal.

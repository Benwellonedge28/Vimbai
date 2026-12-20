<!-- Select policy by effectivity; planned design only, no implementation claimed. -->

# Ownership

This file owns select policy by effectivity for ApprovedPolicy, effective cut and recorded scope.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Current cut selects policy deterministically without editing original record

# Integration

~~~text
Scoped ApprovedPolicy, effective cut and recorded scope
   ↓
Select policy by effectivity
   ↓
Authorized effective policy view
~~~

# Scalability

Index by scoped effective policy key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for effective policy.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ApprovedPolicy, effective cut and recorded scope, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Changed policy requires new qualification before release.

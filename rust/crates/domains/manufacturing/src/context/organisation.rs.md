<!-- Scope job plan to owning Book and site; planned design only, no implementation claimed. -->

# Ownership

This file owns scope job plan to owning book and site for OrganisationId, BookId and SiteRef.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Approval must match complete scope, not organisation label

# Integration

~~~text
Scoped OrganisationId, BookId and SiteRef
   ↓
Scope job plan to owning Book and site
   ↓
Authorized organisation view
~~~

# Scalability

Index by scoped organisation key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for organisation.

# Resource safety

Validate Book scope before external joins; retain only authorized administrative evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, OrganisationId, BookId and SiteRef, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Approval at V1 cannot admit V2 scope.

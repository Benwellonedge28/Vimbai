<!-- Keep organization framing scoped to engagement; planned design only, no implementation claimed. -->

# Ownership

This file owns keep organization framing scoped to engagement for OrganisationRef and approved ScopeId.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Name does not determine access

# Integration

~~~text
Scoped OrganisationRef and approved ScopeId
   ↓
Keep organization framing scoped to engagement
   ↓
Authorized organisation profile review
~~~

# Scalability

Page indexed organisation profile records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior organisation profile status and immutable history.

# Serialization

Versioned scope, OrganisationRef and approved ScopeId, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** E1 view excludes E2.

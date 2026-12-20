<!-- Require fresh access proof at read; planned design only, no implementation claimed. -->

# Ownership

This file owns require fresh access proof at read for MemberStateRevision and independent DisclosureGrant.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Membership reactivation not report eligibility grant

# Integration

~~~text
Scoped MemberStateRevision and independent DisclosureGrant
   ↓
Require fresh access proof at read
   ↓
Authorized reactivation review
~~~

# Scalability

Index scoped reactivation at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original reactivation state unchanged.

# Serialization

Versioned scope, MemberStateRevision and independent DisclosureGrant, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked viewer remains unable to retrieve report.

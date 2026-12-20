<!-- Report data freshness separate from recipient eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns report data freshness separate from recipient eligibility for ReportRevision, owner cutoff and audience permission.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Fresh report still may be undisclosable

# Integration

~~~text
Scoped ReportRevision, owner cutoff and audience permission
   ↓
Report data freshness separate from recipient eligibility
   ↓
Authorized report freshness review
~~~

# Scalability

Index scoped report freshness at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original report freshness state unchanged.

# Serialization

Versioned scope, ReportRevision, owner cutoff and audience permission, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked viewer cannot get metadata despite fresh values.

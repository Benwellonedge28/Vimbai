<!-- Keep reporting request separate from delivery; planned design only, no implementation claimed. -->

# Ownership

This file owns keep reporting request separate from delivery for ReportIntent, ScopeGrant and intended recipient.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No automatic release on request or generation

# Integration

~~~text
Scoped ReportIntent, ScopeGrant and intended recipient
   ↓
Keep reporting request separate from delivery
   ↓
Authorized report request review
~~~

# Scalability

Index scoped report request at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original report request state unchanged.

# Serialization

Versioned scope, ReportIntent, ScopeGrant and intended recipient, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked grant at delivery blocks both metadata and payload.

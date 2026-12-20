<!-- Represent trustees scoped to evidence and audience; planned design only, no implementation claimed. -->

# Ownership

This file owns represent trustees scoped to evidence and audience for TrusteeRef, active grant and SchemeId.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Trustee label not universal disclosure grant

# Integration

~~~text
Scoped TrusteeRef, active grant and SchemeId
   ↓
Represent trustees scoped to evidence and audience
   ↓
Authorized trustees review
~~~

# Scalability

Index scoped trustees at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original trustees state unchanged.

# Serialization

Versioned scope, TrusteeRef, active grant and SchemeId, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revoked viewer cannot obtain report name or bytes.

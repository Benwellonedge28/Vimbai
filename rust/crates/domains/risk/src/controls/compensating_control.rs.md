<!-- Require qualified separate assurance for substitute proposal; planned design only, no implementation claimed. -->

# Ownership

This file owns require qualified separate assurance for substitute proposal for CompensationRef, target scope and review cut.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No automatic treatment closure on proposed substitute

# Integration

~~~text
Scoped CompensationRef, target scope and review cut
   ↓
Require qualified separate assurance for substitute proposal
   ↓
Authorized compensating control review
~~~

# Scalability

Index scoped compensating control at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original compensating control state unchanged.

# Serialization

Versioned scope, CompensationRef, target scope and review cut, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Reviewed alternative remains proposed.

<!-- Keep committee review and release scope separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep committee review and release scope separate for CommitteeRef and ReportReviewEvidence.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Prior committee approval does not survive reviewer revocation

# Integration

~~~text
Scoped CommitteeRef and ReportReviewEvidence
   ↓
Keep committee review and release scope separate
   ↓
Authorized committees review
~~~

# Scalability

Index scoped committees at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original committees state unchanged.

# Serialization

Versioned scope, CommitteeRef and ReportReviewEvidence, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Current denied recipient receives nothing.

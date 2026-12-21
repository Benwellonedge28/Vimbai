<!-- Track prospective member without accepting funds; planned design only, no implementation claimed. -->

# Ownership

This file owns track prospective member without accepting funds for CandidateRef, desired scheme and approval status.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Prospective status not transfer acceptance

# Integration

~~~text
Scoped CandidateRef, desired scheme and approval status
   ↓
Track prospective member without accepting funds
   ↓
Authorized prospective review
~~~

# Scalability

Index scoped prospective at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original prospective state unchanged.

# Serialization

Versioned scope, CandidateRef, desired scheme and approval status, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Acknowledged USD500 may remain pending.

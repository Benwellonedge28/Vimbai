<!-- Identify appeal intake idempotently; planned design only, no implementation claimed. -->

# Ownership

This file owns identify appeal intake idempotently for AppealOpId, digest and ClaimId.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No duplicate on unknown reply, no change in claim amount

# Integration

~~~text
Scoped AppealOpId, digest and ClaimId
   ↓
Identify appeal intake idempotently
   ↓
Authorized appeal submission review
~~~

# Scalability

Index scoped appeal submission at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original appeal submission state unchanged.

# Serialization

Versioned scope, AppealOpId, digest and ClaimId, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Lost reply reuses original appeal ID once.

<!-- Retain disputes against exact evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns retain disputes against exact evidence cut for AppealRef, contested findings and recorded scope.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Dispute does not erase conflicting sources or authorize settlement

# Integration

~~~text
Scoped AppealRef, contested findings and recorded scope
   ↓
Retain disputes against exact evidence cut
   ↓
Authorized claim dispute review
~~~

# Scalability

Index scoped claim dispute at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original claim dispute state unchanged.

# Serialization

Versioned scope, AppealRef, contested findings and recorded scope, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Opposing values stay visible through review.

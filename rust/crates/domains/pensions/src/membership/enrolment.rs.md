<!-- Bind enrolment source to stable identity; planned design only, no implementation claimed. -->

# Ownership

This file owns bind enrolment source to stable identity for EnrolmentOpId, SchemeId and scoped MemberRef.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Deduplicate original effect, no alternate member ID on retry

# Integration

~~~text
Scoped EnrolmentOpId, SchemeId and scoped MemberRef
   ↓
Bind enrolment source to stable identity
   ↓
Authorized enrolment review
~~~

# Scalability

Index scoped enrolment at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original enrolment state unchanged.

# Serialization

Versioned scope, EnrolmentOpId, SchemeId and scoped MemberRef, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Changed linked member fails even with equal balances.

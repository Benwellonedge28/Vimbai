<!-- Require independent open-balance proof; planned design only, no implementation claimed. -->

# Ownership

This file owns require independent open-balance proof for ClosedCandidateRef, exact unsettled balance and source refs.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Adjudication approval alone cannot certify fully settled

# Integration

~~~text
Scoped ClosedCandidateRef, exact unsettled balance and source refs
   ↓
Require independent open-balance proof
   ↓
Authorized closure validation review
~~~

# Scalability

Index scoped closure validation at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original closure validation state unchanged.

# Serialization

Versioned scope, ClosedCandidateRef, exact unsettled balance and source refs, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD50 remains open when USD30 proved against 80.

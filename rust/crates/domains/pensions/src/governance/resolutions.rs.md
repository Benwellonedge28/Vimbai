<!-- Version recorded resolutions while enforcing present grant; planned design only, no implementation claimed. -->

# Ownership

This file owns version recorded resolutions while enforcing present grant for ResolutionCut, recipient grant and release context.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Resolution historical, delivery is current authorization

# Integration

~~~text
Scoped ResolutionCut, recipient grant and release context
   ↓
Version recorded resolutions while enforcing present grant
   ↓
Authorized resolutions review
~~~

# Scalability

Index scoped resolutions at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original resolutions state unchanged.

# Serialization

Versioned scope, ResolutionCut, recipient grant and release context, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Approval remains recorded; revoked grant blocks send.

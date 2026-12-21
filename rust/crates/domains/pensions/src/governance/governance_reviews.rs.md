<!-- Store historical approval without reusing authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns store historical approval without reusing authorization for ReviewOp and original approved report cut.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No past approval bypass after revocation

# Integration

~~~text
Scoped ReviewOp and original approved report cut
   ↓
Store historical approval without reusing authorization
   ↓
Authorized governance reviews review
~~~

# Scalability

Index scoped governance reviews at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original governance reviews state unchanged.

# Serialization

Versioned scope, ReviewOp and original approved report cut, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Previously reviewed report blocked on later delivery.

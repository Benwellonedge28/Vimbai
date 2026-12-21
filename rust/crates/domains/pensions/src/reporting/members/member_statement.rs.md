<!-- Verify member-specific statement audience first; planned design only, no implementation claimed. -->

# Ownership

This file owns verify member-specific statement audience first for MemberRef, StatementCut and current permission.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No implicit access from named member role without grant

# Integration

~~~text
Scoped MemberRef, StatementCut and current permission
   ↓
Verify member-specific statement audience first
   ↓
Authorized member statement review
~~~

# Scalability

Index scoped member statement at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original member statement state unchanged.

# Serialization

Versioned scope, MemberRef, StatementCut and current permission, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Prior authorized artifact hidden after revocation.

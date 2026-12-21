<!-- Preserve retirement and benefit settlement as disjoint states; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve retirement and benefit settlement as disjoint states for MemberStatusRef and independently observed benefit amounts.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Retirement alone does not prove payment

# Integration

~~~text
Scoped MemberStatusRef and independently observed benefit amounts
   ↓
Preserve retirement and benefit settlement as disjoint states
   ↓
Authorized retired review
~~~

# Scalability

Index scoped retired at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original retired state unchanged.

# Serialization

Versioned scope, MemberStatusRef and independently observed benefit amounts, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD60 approved and USD40 observed leaves USD20.

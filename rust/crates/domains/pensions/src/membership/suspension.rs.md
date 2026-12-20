<!-- Represent access revocation separately from retained record; planned design only, no implementation claimed. -->

# Ownership

This file owns represent access revocation separately from retained record for MemberScope, status event and reader grant state.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No historic record erasure or implied benefit change

# Integration

~~~text
Scoped MemberScope, status event and reader grant state
   ↓
Represent access revocation separately from retained record
   ↓
Authorized suspension review
~~~

# Scalability

Index scoped suspension at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original suspension state unchanged.

# Serialization

Versioned scope, MemberScope, status event and reader grant state, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Revocation blocks only current disclosure.

<!-- Hold scope and output intent by exact audience; planned design only, no implementation claimed. -->

# Ownership

This file owns hold scope and output intent by exact audience for RecipientScope, ProgrammeRef and current consent.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Report context can't authorize disclosure after revoke

# Integration

~~~text
Scoped RecipientScope, ProgrammeRef and current consent
   ↓
Hold scope and output intent by exact audience
   ↓
Authorized reporting context review
~~~

# Scalability

Index scoped reporting context at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original reporting context state unchanged.

# Serialization

Versioned scope, RecipientScope, ProgrammeRef and current consent, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Original review evidence remains, no delivery.

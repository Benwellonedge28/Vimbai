<!-- Qualify coverage from independently bound version; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify coverage from independently bound version for PolicyEdition and LimitStatus.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Missing bound policy cannot establish eligible amount

# Integration

~~~text
Scoped PolicyEdition and LimitStatus
   ↓
Qualify coverage from independently bound version
   ↓
Authorized coverage assessment review
~~~

# Scalability

Index scoped coverage assessment at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original coverage assessment state unchanged.

# Serialization

Versioned scope, PolicyEdition and LimitStatus, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Zero bound limit yields zero; unknown yields blocked assessment.

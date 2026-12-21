<!-- Separate review signal from state change; planned design only, no implementation claimed. -->

# Ownership

This file owns separate review signal from state change for SignalId and scoped rule version.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Trigger yields candidate follow-up only

# Integration

~~~text
Scoped SignalId and scoped rule version
   ↓
Separate review signal from state change
   ↓
Authorized reassessment trigger review
~~~

# Scalability

Index scoped reassessment trigger at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original reassessment trigger state unchanged.

# Serialization

Versioned scope, SignalId and scoped rule version, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Reviewed trigger cannot qualify closure.

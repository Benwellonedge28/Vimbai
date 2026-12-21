<!-- Read scoped denial independently of settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns read scoped denial independently of settlement for DecisionRef, ReasonCode and prior evidence cut.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Denial doesn't erase receipts or prior approvals

# Integration

~~~text
Scoped DecisionRef, ReasonCode and prior evidence cut
   ↓
Read scoped denial independently of settlement
   ↓
Authorized denial review
~~~

# Scalability

Index scoped denial at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original denial state unchanged.

# Serialization

Versioned scope, DecisionRef, ReasonCode and prior evidence cut, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Historical approval remains traceable in separate immutable record.

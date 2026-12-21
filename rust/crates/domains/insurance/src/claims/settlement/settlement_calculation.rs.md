<!-- Calculate observed residual from qualified coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns calculate observed residual from qualified coverage for ApprovedAmount, ObservedReceiptRefs and cut.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Return read-only arithmetic with no payout initiation

# Integration

~~~text
Scoped ApprovedAmount, ObservedReceiptRefs and cut
   ↓
Calculate observed residual from qualified coverage
   ↓
Authorized settlement calculation review
~~~

# Scalability

Index scoped settlement calculation at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original settlement calculation state unchanged.

# Serialization

Versioned scope, ApprovedAmount, ObservedReceiptRefs and cut, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD80 minus USD30 gives USD50 unresolved.

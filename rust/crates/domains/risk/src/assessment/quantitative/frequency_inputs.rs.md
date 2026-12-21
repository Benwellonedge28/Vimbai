<!-- Record exact observation window separately; planned design only, no implementation claimed. -->

# Ownership

This file owns record exact observation window separately for FrequencyWindow, count status and data quality.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Missing interval reports unknown not zero observations

# Integration

~~~text
Scoped FrequencyWindow, count status and data quality
   ↓
Record exact observation window separately
   ↓
Authorized frequency inputs review
~~~

# Scalability

Index scoped frequency inputs at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original frequency inputs state unchanged.

# Serialization

Versioned scope, FrequencyWindow, count status and data quality, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Incomplete supplier evidence cannot certify full interval.

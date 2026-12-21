<!-- Project bounded partial received coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns project bounded partial received coverage for ApprovedCut, independent receipt and original allocation identity.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No duplicate coverage or actual payout instruction

# Integration

~~~text
Scoped ApprovedCut, independent receipt and original allocation identity
   ↓
Project bounded partial received coverage
   ↓
Authorized partial settlement review
~~~

# Scalability

Index scoped partial settlement at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original partial settlement state unchanged.

# Serialization

Versioned scope, ApprovedCut, independent receipt and original allocation identity, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Replay USD30 once from USD80 leaves USD50.

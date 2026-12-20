<!-- Evaluate expiry at dated policy scope; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate expiry at dated policy scope for PeriodEnd, CalendarRev and approved contract ref.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No cash settlement from elapsed term

# Integration

~~~text
Scoped PeriodEnd, CalendarRev and approved contract ref
   ↓
Evaluate expiry at dated policy scope
   ↓
Authorized expiration review
~~~

# Scalability

Index scoped expiration at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original expiration state unchanged.

# Serialization

Versioned scope, PeriodEnd, CalendarRev and approved contract ref, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Expired quote cannot serve as coverage evidence.

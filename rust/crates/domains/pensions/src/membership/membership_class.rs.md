<!-- Preserve mapped class on import; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve mapped class on import for MemberId, ClassEdition and mapping receipt.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Same totals cannot hide wrong class/member link

# Integration

~~~text
Scoped MemberId, ClassEdition and mapping receipt
   ↓
Preserve mapped class on import
   ↓
Authorized membership class review
~~~

# Scalability

Index scoped membership class at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original membership class state unchanged.

# Serialization

Versioned scope, MemberId, ClassEdition and mapping receipt, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Swapped balance associations fail cutover.

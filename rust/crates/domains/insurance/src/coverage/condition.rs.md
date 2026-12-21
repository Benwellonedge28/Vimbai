<!-- Preserve conflicting supporting conditions; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve conflicting supporting conditions for ConditionRef and conflicting ObservationIDs.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No deciding conflict by chronological arrival

# Integration

~~~text
Scoped ConditionRef and conflicting ObservationIDs
   ↓
Preserve conflicting supporting conditions
   ↓
Authorized condition review
~~~

# Scalability

Page indexed condition records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior condition status and immutable history.

# Serialization

Versioned scope, ConditionRef and conflicting ObservationIDs, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Both threshold observations remain unresolved.

<!-- Validate exact schedule treatment at terminal cut; planned design only, no implementation claimed. -->

# Ownership

This file owns validate exact schedule treatment at terminal cut for ScheduleEdition, basis and elapsed dates.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Residual and carried amount cannot establish external effect

# Integration

~~~text
Scoped ScheduleEdition, basis and elapsed dates
   ↓
Validate exact schedule treatment at terminal cut
   ↓
Authorized reconciliation view
~~~

# Scalability

Index scoped reconciliation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous reconciliation unchanged.

# Serialization

Versioned scope, ScheduleEdition, basis and elapsed dates, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Final candidate at specified residual leaves Ledger state separate.

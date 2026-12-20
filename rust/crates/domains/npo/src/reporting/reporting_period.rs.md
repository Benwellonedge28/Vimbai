<!-- Retain exact dated observation period; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact dated observation period for ProgrammePeriod, evidence cut and published revision.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Current observations cannot fill an earlier frozen cut silently

# Integration

~~~text
Scoped ProgrammePeriod, evidence cut and published revision
   ↓
Retain exact dated observation period
   ↓
Authorized reporting period review
~~~

# Scalability

Index scoped reporting period by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous reporting period state.

# Serialization

Versioned scope, ProgrammePeriod, evidence cut and published revision, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Earlier no-data report remains visible after later measurement.

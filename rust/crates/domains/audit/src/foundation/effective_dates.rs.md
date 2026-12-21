<!-- Preserve report cutoff and event timing; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve report cutoff and event timing for ReportCut and recorded source revision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Later records not imported into approved view

# Integration

~~~text
Scoped ReportCut and recorded source revision
   ↓
Preserve report cutoff and event timing
   ↓
Authorized effective dates review
~~~

# Scalability

Page indexed effective dates records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior effective dates status and immutable history.

# Serialization

Versioned scope, ReportCut and recorded source revision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Later snapshot shows new item, first unchanged.

<!-- Preserve claimant lineage across restore; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve claimant lineage across restore for SourceScope and claimant/beneficiary map.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Totals not sufficient for migration

# Integration

~~~text
Scoped SourceScope and claimant/beneficiary map
   ↓
Preserve claimant lineage across restore
   ↓
Authorized provenance review
~~~

# Scalability

Page indexed provenance records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior provenance status and immutable history.

# Serialization

Versioned scope, SourceScope and claimant/beneficiary map, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Swapped affected party link blocks cutover.

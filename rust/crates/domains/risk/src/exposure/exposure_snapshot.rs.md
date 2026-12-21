<!-- Freeze exact exposed position mappings; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze exact exposed position mappings for SnapshotRev and source refs.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Equal totals with swapped evidence fail

# Integration

~~~text
Scoped SnapshotRev and source refs
   ↓
Freeze exact exposed position mappings
   ↓
Authorized exposure snapshot review
~~~

# Scalability

Page indexed exposure snapshot records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior exposure snapshot status and immutable history.

# Serialization

Versioned scope, SnapshotRev and source refs, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Do not certify mismatched readback.

<!-- Keep lot identifiers in migration; planned design only, no implementation claimed. -->

# Ownership

This file owns keep lot identifiers in migration for TrackingPolicyEdition and supplied LotId.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Per-position tracking evidence must match before successful readback

# Integration

~~~text
Scoped TrackingPolicyEdition and supplied LotId
   ↓
Keep lot identifiers in migration
   ↓
Authorized tracking requirement view
~~~

# Scalability

Index by scoped tracking requirement key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for tracking requirement.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, TrackingPolicyEdition and supplied LotId, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Equal totals and swapped lot IDs fail comparison.

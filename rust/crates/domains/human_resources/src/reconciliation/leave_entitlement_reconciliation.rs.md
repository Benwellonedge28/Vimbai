<!-- Source unit reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve historical unit and native amount through leave migration.

# Does not own

This file does not own activating target or modifying original balance off totals.

# Invariants

Both 1.75 labels can mean different/unknown units, so no equality without approved evidence.

# Integration

~~~text
Original exact typed balances and conversion policy revision
   ↓
Source unit reconciliation
   ↓
Leave migration review
~~~

# Scalability

Compare authoritative scoped entitlement rows.

# Determinism

Pin unit context and native precision.

# Resource safety

Quarantine unresolved mapping and keep legacy path.

# Errors

UnitEvidenceMissing, Incomparable.

# Serialization

Retain original amount/unit and traceable comparison.

# Testing

**Proposed; NotRun.** Match digits with missing unit; no qualified migration.

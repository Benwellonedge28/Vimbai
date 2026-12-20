<!-- Keep vehicle alias and title distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns keep vehicle alias and title distinct for VehicleAssetRef and documentary owner cut.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Plate or serial text cannot transfer ownership

# Integration

~~~text
Scoped VehicleAssetRef and documentary owner cut
   ↓
Keep vehicle alias and title distinct
   ↓
Authorized vehicles review
~~~

# Scalability

Use scoped vehicles indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous vehicles status.

# Serialization

Versioned scope, VehicleAssetRef and documentary owner cut, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Same display tag does not merge leased and owned entries.

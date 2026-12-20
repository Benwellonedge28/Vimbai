<!-- Link cost to exact affected asset; planned design only, no implementation claimed. -->

# Ownership

This file owns link cost to exact affected asset for CostLineId, AssetId and attribution decision.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Matching text or equal amount cannot authorize attribution

# Integration

~~~text
Scoped CostLineId, AssetId and attribution decision
   ↓
Link cost to exact affected asset
   ↓
Authorized directly attributable view
~~~

# Scalability

Page scoped directly attributable with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior directly attributable and scoped history.

# Serialization

Versioned scope, CostLineId, AssetId and attribution decision, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Accepted asset with unrelated journal text stays unposted.

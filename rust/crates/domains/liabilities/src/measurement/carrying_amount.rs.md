<!-- Read prior and successor carrying amount at a named cut; planned design only, no implementation claimed. -->

# Ownership

This file owns read prior and successor carrying amount at a named cut for CarryingCut, original basis and authorized delta.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

No mutation when valuation evidence missing

# Integration

~~~text
Scoped CarryingCut, original basis and authorized delta
   ↓
Read prior and successor carrying amount at a named cut
   ↓
Authorized carrying amount view
~~~

# Scalability

Page scoped carrying amount with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior carrying amount and scoped history.

# Serialization

Versioned scope, CarryingCut, original basis and authorized delta, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** USD1000 prior remains readable while changed view unavailable.

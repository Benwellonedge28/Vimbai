<!-- Keep real zero and missing separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep real zero and missing separate for AssetCut and observed return state.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

NotObserved not numerical zero

# Integration

~~~text
Scoped AssetCut and observed return state
   ↓
Keep real zero and missing separate
   ↓
Authorized asset summary review
~~~

# Scalability

Page indexed asset summary records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior asset summary status and immutable history.

# Serialization

Versioned scope, AssetCut and observed return state, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 1000 + actual0 remains1000.

<!-- Preserve separate currency exposure bases; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve separate currency exposure bases for BasisCut, exposure units and optional qualified FX.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Missing FX blocks consolidation, not source display

# Integration

~~~text
Scoped BasisCut, exposure units and optional qualified FX
   ↓
Preserve separate currency exposure bases
   ↓
Authorized report basis view
~~~

# Scalability

Read scoped report basis by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding report basis state.

# Serialization

Versioned scope, BasisCut, exposure units and optional qualified FX, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Show USD100 and EUR100 separately, never 200.

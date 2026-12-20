<!-- Compare exact scheme membership lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns compare exact scheme membership lineage for SchemeRegistryCut, original and target member keys.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Equal totals alone do not admit registry migration

# Integration

~~~text
Scoped SchemeRegistryCut, original and target member keys
   ↓
Compare exact scheme membership lineage
   ↓
Authorized registry view
~~~

# Scalability

Read scoped registry by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding registry state.

# Serialization

Versioned scope, SchemeRegistryCut, original and target member keys, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped members block publication.

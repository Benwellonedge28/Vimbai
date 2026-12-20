<!-- Read scoped policy record; planned design only, no implementation claimed. -->

# Ownership

This file owns read scoped policy record for PolicyId, Version and BoundEvidence.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Quotations never promote status to Bound

# Integration

~~~text
Scoped PolicyId, Version and BoundEvidence
   ↓
Read scoped policy record
   ↓
Authorized policy record view
~~~

# Scalability

Read scoped policy record by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding policy record state.

# Serialization

Versioned scope, PolicyId, Version and BoundEvidence, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Quoted USD100 with no binding receipt remains quoted.

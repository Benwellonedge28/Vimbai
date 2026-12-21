<!-- Identify claim evidence missing by stage; planned design only, no implementation claimed. -->

# Ownership

This file owns identify claim evidence missing by stage for ClaimStage, RequiredDocs and EvidenceCut.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Adjudication receipt and observed payment evidence differ

# Integration

~~~text
Scoped ClaimStage, RequiredDocs and EvidenceCut
   ↓
Identify claim evidence missing by stage
   ↓
Authorized evidence requirements view
~~~

# Scalability

Read scoped evidence requirements by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding evidence requirements state.

# Serialization

Versioned scope, ClaimStage, RequiredDocs and EvidenceCut, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Approved USD80 and missing receipt leaves observed USD0.

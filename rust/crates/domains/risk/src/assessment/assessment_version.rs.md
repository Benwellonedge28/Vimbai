<!-- Preserve earlier incomplete assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve earlier incomplete assessment for AssessmentId, old cut and new evidence revision.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Superseding result does not alter historical missingness

# Integration

~~~text
Scoped AssessmentId, old cut and new evidence revision
   ↓
Preserve earlier incomplete assessment
   ↓
Authorized assessment version view
~~~

# Scalability

Read scoped assessment version by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding assessment version state.

# Serialization

Versioned scope, AssessmentId, old cut and new evidence revision, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Later response creates revised view, initial stays incomplete.

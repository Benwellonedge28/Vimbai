<!-- Expose uncertainty separately from issue status; planned design only, no implementation claimed. -->

# Ownership

This file owns expose uncertainty separately from issue status for AssessmentRef, evidence completeness and qualified basis.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Confidence label cannot substitute compliance proof

# Integration

~~~text
Scoped AssessmentRef, evidence completeness and qualified basis
   ↓
Expose uncertainty separately from issue status
   ↓
Authorized assessment confidence view
~~~

# Scalability

Read scoped assessment confidence by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding assessment confidence state.

# Serialization

Versioned scope, AssessmentRef, evidence completeness and qualified basis, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Missing survey items produce incomplete confidence.

<!-- Verify assessment evidence completeness; planned design only, no implementation claimed. -->

# Ownership

This file owns verify assessment evidence completeness for AssessmentRef, source evidence cut and expected scope.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Verification is not treatment, posting or legal assessment

# Integration

~~~text
Scoped AssessmentRef, source evidence cut and expected scope
   ↓
Verify assessment evidence completeness
   ↓
Authorized assessment verification view
~~~

# Scalability

Read scoped assessment verification by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding assessment verification state.

# Serialization

Versioned scope, AssessmentRef, source evidence cut and expected scope, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Blocked with missing survey items; completed administrative review remains recorded.

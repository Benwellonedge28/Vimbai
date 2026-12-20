<!-- Separate intake from assessment completion; planned design only, no implementation claimed. -->

# Ownership

This file owns separate intake from assessment completion for SurveyRef, completeness and reviewed owner scope.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Missing responses cannot be interpreted as passed

# Integration

~~~text
Scoped SurveyRef, completeness and reviewed owner scope
   ↓
Separate intake from assessment completion
   ↓
Authorized assessment request view
~~~

# Scalability

Read scoped assessment request by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding assessment request state.

# Serialization

Versioned scope, SurveyRef, completeness and reviewed owner scope, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Incomplete survey stays open after submission.

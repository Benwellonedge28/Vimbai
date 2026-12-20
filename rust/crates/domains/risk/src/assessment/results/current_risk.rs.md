<!-- Derive current assessment with missingness; planned design only, no implementation claimed. -->

# Ownership

This file owns derive current assessment with missingness for ObservationsCut, comparison policy and required survey items.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Incomplete facts cannot imply qualified compliance

# Integration

~~~text
Scoped ObservationsCut, comparison policy and required survey items
   ↓
Derive current assessment with missingness
   ↓
Authorized current risk view
~~~

# Scalability

Read scoped current risk by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding current risk state.

# Serialization

Versioned scope, ObservationsCut, comparison policy and required survey items, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Missing supplier response keeps current assessment uncertain.

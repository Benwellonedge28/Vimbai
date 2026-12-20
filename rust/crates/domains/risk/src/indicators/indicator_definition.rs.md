<!-- Define observation kind without action execution; planned design only, no implementation claimed. -->

# Ownership

This file owns define observation kind without action execution for IndicatorRevision, unit and reporting scope.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Signal description is not a treatment authority

# Integration

~~~text
Scoped IndicatorRevision, unit and reporting scope
   ↓
Define observation kind without action execution
   ↓
Authorized indicator definition view
~~~

# Scalability

Read scoped indicator definition by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding indicator definition state.

# Serialization

Versioned scope, IndicatorRevision, unit and reporting scope, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Indicator triggers follow-up only.

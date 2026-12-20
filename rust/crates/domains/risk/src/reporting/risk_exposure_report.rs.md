<!-- Label denominated exposure totals precisely; planned design only, no implementation claimed. -->

# Ownership

This file owns label denominated exposure totals precisely for ReportCut, currency and eligible approved basis.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Never convert without qualified approved rate lineage

# Integration

~~~text
Scoped ReportCut, currency and eligible approved basis
   ↓
Label denominated exposure totals precisely
   ↓
Authorized risk exposure report view
~~~

# Scalability

Read scoped risk exposure report by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding risk exposure report state.

# Serialization

Versioned scope, ReportCut, currency and eligible approved basis, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD exposure remains independent of EUR exposure.

<!-- Reconcile proposed register at record granularity; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile proposed register at record granularity for SourceCut and candidate record evidence tuples.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Always compare identity and evidence, not just counts

# Integration

~~~text
Scoped SourceCut and candidate record evidence tuples
   ↓
Reconcile proposed register at record granularity
   ↓
Authorized register reconciliation view
~~~

# Scalability

Read scoped register reconciliation by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding register reconciliation state.

# Serialization

Versioned scope, SourceCut and candidate record evidence tuples, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Equal count with changed evidence fails verifier.

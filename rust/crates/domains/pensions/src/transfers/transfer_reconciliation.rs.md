<!-- Reconcile sender and receiver proofs independently; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile sender and receiver proofs independently for TransferId, referring approvals and scoped confirmations.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

No replacing missing proof with numeric matching

# Integration

~~~text
Scoped TransferId, referring approvals and scoped confirmations
   ↓
Reconcile sender and receiver proofs independently
   ↓
Authorized transfer reconciliation view
~~~

# Scalability

Read scoped transfer reconciliation by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding transfer reconciliation state.

# Serialization

Versioned scope, TransferId, referring approvals and scoped confirmations, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD500 sender approved with no receiving confirmation stays unresolved.

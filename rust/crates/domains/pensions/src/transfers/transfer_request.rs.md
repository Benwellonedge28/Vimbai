<!-- Create nonexecuting transfer intent; planned design only, no implementation claimed. -->

# Ownership

This file owns create nonexecuting transfer intent for TransferRef, sending and receiving scheme, amount.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Approval and request acknowledgement are separate from acceptance

# Integration

~~~text
Scoped TransferRef, sending and receiving scheme, amount
   ↓
Create nonexecuting transfer intent
   ↓
Authorized transfer request view
~~~

# Scalability

Read scoped transfer request by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding transfer request state.

# Serialization

Versioned scope, TransferRef, sending and receiving scheme, amount, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** USD500 approved sent as evidence request but not settled.

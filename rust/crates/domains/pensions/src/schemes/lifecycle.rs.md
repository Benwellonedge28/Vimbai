<!-- Read scheme and transfer statuses independently; planned design only, no implementation claimed. -->

# Ownership

This file owns read scheme and transfer statuses independently for SchemeState, TransferRef and external confirmation.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Acknowledgement does not activate or settle accepted transfer

# Integration

~~~text
Scoped SchemeState, TransferRef and external confirmation
   ↓
Read scheme and transfer statuses independently
   ↓
Authorized lifecycle view
~~~

# Scalability

Read scoped lifecycle by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding lifecycle state.

# Serialization

Versioned scope, SchemeState, TransferRef and external confirmation, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Receiving scheme is active; acknowledged transfer remains pending.

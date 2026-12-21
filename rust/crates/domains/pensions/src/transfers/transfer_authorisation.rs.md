<!-- Represent approval without executing transfer; planned design only, no implementation claimed. -->

# Ownership

This file owns represent approval without executing transfer for TransferOpId, authorised scope and decision cut.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Authorization does not prove target assent or money movement

# Integration

~~~text
Scoped TransferOpId, authorised scope and decision cut
   ↓
Represent approval without executing transfer
   ↓
Authorized transfer authorisation view
~~~

# Scalability

Read scoped transfer authorisation by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding transfer authorisation state.

# Serialization

Versioned scope, TransferOpId, authorised scope and decision cut, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Qualified approved USD500 remains pending after acknowledgement.

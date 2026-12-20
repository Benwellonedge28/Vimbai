<!-- Accept only independent confirmation; planned design only, no implementation claimed. -->

# Ownership

This file owns accept only independent confirmation for CandidateTransferRef, confirming owner and evidence status.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Request acknowledged is not final accepted or settled

# Integration

~~~text
Scoped CandidateTransferRef, confirming owner and evidence status
   ↓
Accept only independent confirmation
   ↓
Authorized transfer confirmation view
~~~

# Scalability

Read scoped transfer confirmation by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding transfer confirmation state.

# Serialization

Versioned scope, CandidateTransferRef, confirming owner and evidence status, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Acknowledgement alone cannot alter confirmed transfer balance.

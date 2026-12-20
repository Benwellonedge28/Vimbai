<!-- Keep immutable transfer evidence history; planned design only, no implementation claimed. -->

# Ownership

This file owns keep immutable transfer evidence history for MemberRef, TransferId and published edition.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

Original identities retained; retries never append duplicate confirmation

# Integration

~~~text
Scoped MemberRef, TransferId and published edition
   ↓
Keep immutable transfer evidence history
   ↓
Authorized transfer history view
~~~

# Scalability

Read scoped transfer history by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding transfer history state.

# Serialization

Versioned scope, MemberRef, TransferId and published edition, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Repeated lookup yields original scoped record only.

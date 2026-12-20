<!-- Record renewal offer without effect; planned design only, no implementation claimed. -->

# Ownership

This file owns record renewal offer without effect for OfferId, policy version and quote terms.

# Does not own

This file does not own rights grants, payments, physical procedures, Accounting or Ledger posting.

# Invariants

No coverage extension or authority from proposal

# Integration

~~~text
Scoped OfferId, policy version and quote terms
   ↓
Record renewal offer without effect
   ↓
Authorized renewal offer view
~~~

# Scalability

Read scoped renewal offer by bounded pages over a stable authorized cut.

# Determinism

Retain original identifiers and evidence editions; compare exact scope before replay.

# Resource safety

Verify recipient authorization when retrieving sources; suppress unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves preceding renewal offer state.

# Serialization

Versioned scope, OfferId, policy version and quote terms, recorded cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Expired current policy stays expired while new quote pending.

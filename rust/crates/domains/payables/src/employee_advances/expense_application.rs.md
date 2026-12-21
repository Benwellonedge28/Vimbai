<!-- Verify original source amount consumed once; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped applied amount and residual.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

No repeat consumption or provider request.

# Integration

~~~text
Qualified expense and authorized already-applied evidence
   ↓
Verify original source amount consumed once
   ↓
Authorized administrative and historical proof consumers
~~~

# Scalability

Page covered immutable original data under a fixed scope and cut.

# Determinism

Pin exact original IDs, native currency and authoritative effective version.

# Resource safety

Incomplete and stale evidence cannot mutate financial or disclosure state.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source references and evidence status independent of display labels.

# Testing

**Proposed; NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance.

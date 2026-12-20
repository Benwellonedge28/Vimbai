<!-- Link return intake and eligible source independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Return lineage and review status.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Dispatch not automatically goods accepted or credit.

# Integration

~~~text
Original original bill and authorized return proof
   ↓
Link return intake and eligible source independently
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

**Proposed; NotRun.** A USD 10 return request on an issued USD 100 bill does not reduce it. Authorized correction can produce USD 90 once through owner decisions, preserving original bill and evidence.

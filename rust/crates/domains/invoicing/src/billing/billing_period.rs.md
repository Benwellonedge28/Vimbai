<!-- Bind fixed period and exact chronological evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Covered duration with gaps.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Current snapshots cannot silently fill historical period.

# Integration

~~~text
Eligible accepted facts and versioned half-open window
   ↓
Bind fixed period and exact chronological evidence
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

**Proposed; NotRun.** Ten units observed but seven accepted at USD 2; candidate uses seven at USD 14. A duplicate billing tick does not issue a second invoice or charge anyone.

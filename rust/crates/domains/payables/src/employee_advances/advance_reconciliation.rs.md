<!-- Compare independent cash and claim roles; planned design only, no implementation claimed. -->

# Ownership

This file owns Observed, applied, unspent or pending.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Can't repeat advance or reimbursement on read.

# Integration

~~~text
Original advance and qualified employee claim
   ↓
Compare independent cash and claim roles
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

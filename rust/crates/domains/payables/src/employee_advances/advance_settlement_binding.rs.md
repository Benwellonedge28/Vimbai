<!-- Keep observed and applied advance distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified staged or applied evidence.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Remaining claim not paid.

# Integration

~~~text
Actual issued advance and independently reviewed usage
   ↓
Keep observed and applied advance distinct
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

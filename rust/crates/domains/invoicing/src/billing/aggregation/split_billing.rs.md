<!-- Conserve accepted quantity across all parts; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact scoped components with residual.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Splits cannot duplicate eligibility or exceed seven.

# Integration

~~~text
Accepted seven and independent split assignments
   ↓
Conserve accepted quantity across all parts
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

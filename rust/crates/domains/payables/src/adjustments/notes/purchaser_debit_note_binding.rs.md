<!-- Preserve purchaser debit note role and scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed note evidence.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Cannot infer supplier credit or provider payment.

# Integration

~~~text
Issuer identity and original bill proof
   ↓
Preserve purchaser debit note role and scope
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

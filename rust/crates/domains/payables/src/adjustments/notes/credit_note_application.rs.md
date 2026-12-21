<!-- Require existing qualified note application witness; planned design only, no implementation claimed. -->

# Ownership

This file owns Credit applied or staged only.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

USD10 request not application.

# Integration

~~~text
Original supplier credit and independent AP owner result
   ↓
Require existing qualified note application witness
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

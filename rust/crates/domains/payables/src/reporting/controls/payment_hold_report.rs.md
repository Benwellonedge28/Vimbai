<!-- Report genuine holds and stale approval gaps; planned design only, no implementation claimed. -->

# Ownership

This file owns Read-only hold status.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Does not release funds or payment authorization.

# Integration

~~~text
Current exact item revision and held/authorized state
   ↓
Report genuine holds and stale approval gaps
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

**Proposed; NotRun.** An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision.

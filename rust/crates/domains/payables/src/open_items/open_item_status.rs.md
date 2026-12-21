<!-- Retain scope qualification status independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Open, partial, paid-unverified, or closed-as-proven.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Reported paid not acceptance.

# Integration

~~~text
Original item and independently accepted AP effects
   ↓
Retain scope qualification status independently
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid.

<!-- Track a qualified delivery failure without replay; planned design only, no implementation claimed. -->

# Ownership

This file owns Failure evidence alongside generated state.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

No automatic retry.

# Integration

~~~text
Original scoped attempt and actual provider observation
   ↓
Track a qualified delivery failure without replay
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

**Proposed; NotRun.** A structurally valid invoice is rendered but dispatch evidence is absent. Keep Generated rather than Delivered; imported copies cannot create new issued invoice numbers.

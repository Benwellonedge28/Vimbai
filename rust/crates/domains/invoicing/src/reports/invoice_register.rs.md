<!-- Scope immutable issued register entries; planned design only, no implementation claimed. -->

# Ownership

This file owns Numbered issued list and pending records distinct.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

No duplicate number from retry.

# Integration

~~~text
Original owner scope and verified identity
   ↓
Scope immutable issued register entries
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

**Proposed; NotRun.** A quote for USD 100 is only a quote. Approved issuance creates one numbered invoice identified and frozen by scope; retry yields original issued result, not a second number.

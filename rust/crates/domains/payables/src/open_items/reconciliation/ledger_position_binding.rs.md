<!-- Require independent ledger position provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns Historical covered link or discrepancy.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

No posting by comparison.

# Integration

~~~text
Qualified original AP and ledger snapshot/reference
   ↓
Require independent ledger position provenance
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

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked.

<!-- Align exact customer identity and currency; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped statement output candidate.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Equal amounts cannot map wrong customer, no send.

# Integration

~~~text
Current read rights and cut plus originally approved total evidence
   ↓
Align exact customer identity and currency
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

**Proposed; NotRun.** Migrate two equal-value invoice rows with different customer IDs; swapped evidence blocks cutover. Revoked users cannot reveal invoice metadata from cached results.

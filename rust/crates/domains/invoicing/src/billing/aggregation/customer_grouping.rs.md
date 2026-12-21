<!-- Keep original debtor linkage at grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns Allowed or conflicting group.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Equal total doesn't permit cross-customer grouping.

# Integration

~~~text
Exact customer IDs, Book and policy scope
   ↓
Keep original debtor linkage at grouping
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

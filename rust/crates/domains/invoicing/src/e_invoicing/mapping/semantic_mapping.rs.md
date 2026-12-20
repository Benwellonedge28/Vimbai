<!-- Pin source meanings to approved revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified semantic identity or discrepancy.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Display labels cannot equate draft and issued.

# Integration

~~~text
Original source fields and mapped canonical evidence roles
   ↓
Pin source meanings to approved revisions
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

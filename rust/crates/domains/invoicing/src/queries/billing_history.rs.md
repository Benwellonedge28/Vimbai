<!-- Keep original billing run and customer lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized immutable history.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Revoked viewer cannot see stored titles.

# Integration

~~~text
Current reader scope and historical run refs
   ↓
Keep original billing run and customer lineage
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

<!-- Retain terms applied to earlier billing; planned design only, no implementation claimed. -->

# Ownership

This file owns Covered source terms with independent expiry.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Later proposal not retroactive.

# Integration

~~~text
Contract version and issued historical cut
   ↓
Retain terms applied to earlier billing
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

**Proposed; NotRun.** A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice.

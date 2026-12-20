<!-- Distinguish approved discounts from advertised rates; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact discount provenance summary.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Changes to price list don't affect original.

# Integration

~~~text
Historical source edition and qualified amount
   ↓
Distinguish approved discounts from advertised rates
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

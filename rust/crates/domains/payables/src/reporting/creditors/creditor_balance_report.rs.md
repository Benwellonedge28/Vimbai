<!-- Preserve exact identity per creditor balance; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact native balances by stable IDs.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

No mixing related same-name creditors.

# Integration

~~~text
Current access and historical qualified records
   ↓
Preserve exact identity per creditor balance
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

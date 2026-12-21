<!-- Separate request and accepted settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns Read-only eligible report contents.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

USD30 observed but unapplied does not change USD100 due.

# Integration

~~~text
Qualified source amounts and proven AR effect stage
   ↓
Separate request and accepted settlement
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

**Proposed; NotRun.** USD 100 issued and USD 30 observed: restore original decision after reply loss. Without independently qualified application still USD 100 due; after application USD 70, journal not posted until owner receipt.

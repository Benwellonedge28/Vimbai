<!-- Sum only qualifying applied owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact consumed capacity.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Do not count provider mark as applied.

# Integration

~~~text
Observed and independently applied native portions
   ↓
Sum only qualifying applied owner evidence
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid.

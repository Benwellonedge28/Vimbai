<!-- Classify missed based on complete original coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns Evidence-backed missed/unknown flag.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Missing page cannot prove skipped payment.

# Integration

~~~text
Qualified due-date and unapplied open status
   ↓
Classify missed based on complete original coverage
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

**Proposed; NotRun.** Read 501 eligible items at fixed cutoff; paginated totals reconcile to original snapshot. If the final page is unavailable, call the output incomplete rather than reporting fully verified totals.

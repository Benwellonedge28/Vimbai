<!-- Separate approved expense and actual reimbursement; planned design only, no implementation claimed. -->

# Ownership

This file owns Status projection or pending.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Old approval cannot qualify revised request or pay.

# Integration

~~~text
Exact expense revision and approved/observed proof
   ↓
Separate approved expense and actual reimbursement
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

**Proposed; NotRun.** An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision.

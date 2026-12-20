<!-- Match actual reimbursement evidence separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Verified reimbursed portion or unresolved.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Arithmetic remainder not paid automatically.

# Integration

~~~text
USD50 claim and verified USD20 advance plus original provider receipts
   ↓
Match actual reimbursement evidence separately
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

**Proposed; NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance.

<!-- List authorized original creditor identities; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized register only.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Same reference across issuers stays distinct.

# Integration

~~~text
Pinned read grant and exact original scoped registry IDs
   ↓
List authorized original creditor identities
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

**Proposed; NotRun.** A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct.

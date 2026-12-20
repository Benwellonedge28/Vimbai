<!-- Flag one received copy versus separate invoice; planned design only, no implementation claimed. -->

# Ownership

This file owns Conflict or duplicate evidence.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Same-number bill from other supplier independent.

# Integration

~~~text
Issuer and original stable invoice identity
   ↓
Flag one received copy versus separate invoice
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

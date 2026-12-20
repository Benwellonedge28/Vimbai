<!-- Show dispute scope without financial inference; planned design only, no implementation claimed. -->

# Ownership

This file owns Observed disputed vs corrected status.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Open dispute doesn't write off.

# Integration

~~~text
Qualified dispute and separate authorized correction
   ↓
Show dispute scope without financial inference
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

**Proposed; NotRun.** Issue a USD 10 authorized credit note against original USD 100. Preserve original bytes and the correction separately; an unapproved draft notes no movement.

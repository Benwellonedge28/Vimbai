<!-- Report vendor price difference with original basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped price discrepancy only.

# Does not own

This file does not own Operating payments, external communications, ledger posting, or changing source authority.

# Invariants

Comparison cannot reprice accepted inventory.

# Integration

~~~text
Agreed exact price and invoice price
   ↓
Report vendor price difference with original basis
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

**Proposed; NotRun.** Ten units are ordered at USD 2, but only seven accepted; USD 14 supported and USD 6 disputed. Never pass the full USD 20 on dispatch evidence alone.

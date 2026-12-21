<!-- Effective rate tri-state; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for effective rate tri-state.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Approved exact fraction may be zero; missing qualified effective source yields UnknownRate.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Effective rate tri-state
   ↓
Authorized Taxation administrative projection or validation
~~~

# Scalability

Page qualified scoped evidence under fixed cut, signal incomplete coverage.

# Determinism

Pin source identities and effective/policy revisions before deriving qualified output.

# Resource safety

Preserve historical records and current grants; no inferred fiscal or external effect.

# Errors

WrongScope, EvidenceMissing, ReplayConflict or Incomplete as applicable.

# Serialization

Version exact supplied values, opaque source references and independent outcome statuses.

# Testing

**Proposed; NotRun.** Fixture base USD100 × approved 0.10 yields candidate10; missing rate unknown, explicit approved zero separately valid.

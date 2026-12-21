<!-- Approved responsibility records; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for approved responsibility records.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Require exact originating decision and applicable institution/fiscal year; historical scope retained.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Approved responsibility records
   ↓
Authorized Public Finance administrative projection or validation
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

**Proposed; NotRun.** Role valid in institution A/F1 fails in B or after expiry; initial proof kept.

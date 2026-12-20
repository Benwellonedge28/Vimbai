<!-- Provincial year/institution scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for provincial year/institution scope.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Retain approved named province institution and year, don't grant using a similar role title.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Provincial year/institution scope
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

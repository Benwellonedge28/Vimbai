<!-- Mandate and current actor evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for mandate and current actor evidence.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Actor reference is separate from permission; requiring active fiscal year and institution.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Mandate and current actor evidence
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

<!-- Approval/reservation/posting authority split; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for approval/reservation/posting authority split.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Exposed scoped evidence distinguishes official approval from separate owner reservation and journal commit receipts.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Approval/reservation/posting authority split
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

**Proposed; NotRun.** Approval and reservation with no posting display separately; no inferred owner effect.

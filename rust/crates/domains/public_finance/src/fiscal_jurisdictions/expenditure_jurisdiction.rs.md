<!-- Expenditure purpose boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for expenditure purpose boundary.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Administrative qualifier reads explicit approved purpose/period; wrong purpose or expired scope fails.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Expenditure purpose boundary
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

**Proposed; NotRun.** Emergency scope matches only named purpose before deadline; wrong purpose/late denied with historic proof preserved.

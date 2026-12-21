<!-- Headroom and usage evidence policy; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for headroom and usage evidence policy.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Keep reserve/commitment and application lineage distinct to avoid replay consumption.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Headroom and usage evidence policy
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

**Proposed; NotRun.** USD100 cap with70 committed denies another40; verified30 application gives40 committed/30 spent/30 available and retry inert.

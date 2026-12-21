<!-- Taxpayer exemption scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for taxpayer exemption scope.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Separate requested exemption from independently reviewed same-taxpayer evidence and qualified effect.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Taxpayer exemption scope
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

**Proposed; NotRun.** One assessed line and unsupported exemption keep historical determination intact and exemption unresolved.

<!-- Scoped tax registry lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scoped tax registry lookup.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Lookup by exact qualified jurisdiction, effective rule and namespace; no search by title alone.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Scoped tax registry lookup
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

**Proposed; NotRun.** Two Books share taxpayer reference: unresolved without qualified jurisdiction and effective edition; no default.

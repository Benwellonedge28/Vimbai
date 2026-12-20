<!-- Taxpayer source binding; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for taxpayer source binding.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Require stable in-scope taxpayer identity independent of identical display refs in two Books.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Taxpayer source binding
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

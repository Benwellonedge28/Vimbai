<!-- Taxpayer-specific applicability proof; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for taxpayer-specific applicability proof.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Require exact scoped source identity, not matching number across separate Books.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Taxpayer-specific applicability proof
   ↓
Authorized Taxation administrative projection or validation
~~~

# Scalability

Page qualified scoped evidence under fixed cut; report incomplete coverage.

# Determinism

Pin source identities and exact edition, effective or policy revision before deriving output.

# Resource safety

Keep historical records immutable and check current grants; no inferred fiscal or external effect.

# Errors

WrongScope, EvidenceMissing, ReplayConflict or Incomplete as applicable.

# Serialization

Version exact supplied values, scoped references and independent outcome statuses.

# Testing

**Proposed; NotRun.** Same taxpayer reference exists across two scopes. Without qualified jurisdiction and effective rule edition, return unresolved context, not a generic rate or legal determination.

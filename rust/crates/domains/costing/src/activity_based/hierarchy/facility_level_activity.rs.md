<!-- Facility cost group eligibility; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for facility cost group eligibility.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Pin original facility driver scope and prevent double allocation through parent or child levels.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Facility cost group eligibility
   ↓
Authorized Costing administrative projection or validation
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

**Proposed; NotRun.** USD 120 and 3/1 driver weights yield USD 90/USD 30 per object. A second costing method trying to reuse the same eligible portion returns AttributionConflict.

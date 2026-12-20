<!-- Source-to-target transfer identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for source-to-target transfer identity.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Require original exact job/recipient scope and owner link, not amount-only reconciliation; no transfer execution.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Source-to-target transfer identity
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

**Proposed; NotRun.** Two migrated jobs show equal aggregate values but swapped source references. Cutover blocks; old readers remain usable and no effects are recreated.

<!-- Original obligation record dedup; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for original obligation record dedup.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Create synthetic record only with exact scope and original request identity; lost reply doesn't add other.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Original obligation record dedup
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

**Proposed; NotRun.** Restore one recorded result after a lost ACK with original ID; no duplicate assessment. A taxpayer-swapped pair with equal totals blocks cutover, preserving legacy records.

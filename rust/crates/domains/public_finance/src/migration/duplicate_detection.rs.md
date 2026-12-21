<!-- Original reservation proof deduplication; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for original reservation proof deduplication.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Treat exact original operation replay once only; concurrent reservations demand capacity check, not repeated import.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Original reservation proof deduplication
   ↓
Authorized Public Finance administrative projection or validation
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

**Proposed; NotRun.** Two concurrent reservations for USD 60 each against USD 100 cannot both succeed. Lose the successful reply and resolve the original ID without adding a second reservation; an expired offline authority is rejected.

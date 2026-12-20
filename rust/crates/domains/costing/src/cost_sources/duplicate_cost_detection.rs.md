<!-- Replay versus distinct source identification; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for replay versus distinct source identification.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Idempotency key matches same owner cost/edition; equal amounts alone never prove duplicate.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Replay versus distinct source identification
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

**Proposed; NotRun.** Capture USD 20 from one accepted source component twice, then correct it to USD 22. The net eligible cost is USD 22, with both revisions visible; the retry never adds USD 20 again.

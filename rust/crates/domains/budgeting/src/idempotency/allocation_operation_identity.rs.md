<!-- Allocation request identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for allocation request identity.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Fingerprint exact pool, ordered stable recipient IDs and driver edition; exact retry returns same residual and no duplicate assignment.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Allocation request identity
   ↓
Authorized Budgeting administrative projection or validation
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

**Proposed; NotRun.** Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis.

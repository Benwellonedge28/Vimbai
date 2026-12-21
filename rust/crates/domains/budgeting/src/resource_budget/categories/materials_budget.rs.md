<!-- Materials plan versus receipt evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for materials plan versus receipt evidence.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Actual consumption requires distinct owner verification; observed receipt and estimated cost remain separate.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Materials plan versus receipt evidence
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

**Proposed; NotRun.** Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. Additional scoped invariant fixture B: USD 100 approved budget, USD 70 qualified actual and USD 20 unverified receipt give USD 70 verified actual and a separate pending USD 20, not USD 90.

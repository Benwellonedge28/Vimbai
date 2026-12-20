<!-- Workforce line identity dimensions; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for workforce line identity dimensions.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Track exact amounts by department/resource dimension rather than collapsing on account or role.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Workforce line identity dimensions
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

**Proposed; NotRun.** Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis. Additional scoped invariant fixture A: Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision.

<!-- Physical consumption versus equivalents; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for physical consumption versus equivalents.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Only Inventory owner physical movement plus separate evidence of equivalent cost basis qualify; never write stock.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Physical consumption versus equivalents
   ↓
Authorized Costing administrative projection or validation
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

**Proposed; NotRun.** 10 physical =7 complete+2 WIP+1 loss; WIP2 at50% gives1 equivalent, no physical or stock mutation.

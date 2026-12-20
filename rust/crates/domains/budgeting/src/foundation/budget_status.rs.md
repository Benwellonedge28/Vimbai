<!-- Budget status axes; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for budget status axes.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Explicitly distinguish booked, approved planned and observed pending without summing classes.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Budget status axes
   ↓
Authorized Budgeting administrative projection or validation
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

**Proposed; NotRun.** USD100 plan and USD70 verified actual with USD20 pending: actual remains70, not90.

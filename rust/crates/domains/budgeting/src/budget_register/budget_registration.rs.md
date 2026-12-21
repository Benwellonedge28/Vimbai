<!-- New budget line registration; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for new budget line registration.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Use composite account/dimension member uniqueness so two qualified department lines remain distinct.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
New budget line registration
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

**Proposed; NotRun.** Two departmental lines sharing an account remain distinct; approved revision preserves an explicit USD0 line.

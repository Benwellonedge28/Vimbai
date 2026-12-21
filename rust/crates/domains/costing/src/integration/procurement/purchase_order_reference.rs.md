<!-- Order scope versus eligible cost; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for order scope versus eligible cost.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal or government action.

# Invariants

Approved order units remain distinct from accepted receipt and do not establish full eligible cost.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Order scope versus eligible cost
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

**Proposed; NotRun.** 10 dispatched,7 accepted at2 qualifies14; unresolved3 never qualified or posted.

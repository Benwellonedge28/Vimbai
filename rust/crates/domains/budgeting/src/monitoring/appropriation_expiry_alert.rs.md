<!-- Expired appropriation evidence signal; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for expired appropriation evidence signal.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Expiry notification references pinned exact edition; it does not deactivate a qualified historic approval or authorize another edition.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Expired appropriation evidence signal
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

**Proposed; NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged.

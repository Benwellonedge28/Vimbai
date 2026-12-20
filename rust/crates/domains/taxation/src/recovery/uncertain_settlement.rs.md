<!-- Settlement ambiguity leaves due unchanged; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for settlement ambiguity leaves due unchanged.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Wait for same-scope owner confirmation rather than reduce obligation from observation or dispatch payment.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Settlement ambiguity leaves due unchanged
   ↓
Authorized Taxation administrative projection or validation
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

**Proposed; NotRun.** A verified USD 6 payment against USD 10 due is unapplied and does not reduce outstanding yet. Once applied to correct obligation, USD 4 remains. Replaying original application changes nothing.

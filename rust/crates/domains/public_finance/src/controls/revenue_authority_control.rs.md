<!-- Revenue application effect authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for revenue application effect authorization.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Record exact owner-approved application distinct from assessments and receipt observations.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Revenue application effect authorization
   ↓
Authorized Public Finance administrative projection or validation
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

**Proposed; NotRun.** With USD 100 authority and USD 70 already committed, a new USD 40 reservation is declined. For an eligible USD 30 spend drawn from the initial commitment, proposed outcome moves USD 30 from committed to spent; availability remains USD 30. Retry changes neither amount. Additional scoped invariant fixture F: An assessment of USD 100 and independently verified collection of USD 30 are distinct figures. Unapplied collection does not reduce the authoritative receivable until the owner records its application.

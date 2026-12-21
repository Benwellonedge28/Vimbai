<!-- Negotiation record permission scope; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for negotiation record permission scope.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Recording a proposal and discussion doesn't confer mandate beyond named institution/year.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Negotiation record permission scope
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

**Proposed; NotRun.** An authority of USD 100 is enacted but only USD 60 released. A USD 70 commitment cannot proceed on that allotment; a separately enacted USD 20 increase changes only the later approved edition. Additional scoped invariant fixture A: A delegated officer may approve in institution A during fiscal year F1; the same role label in B or after expiry cannot qualify. Historical F1 decisions retain the original mandate reference.

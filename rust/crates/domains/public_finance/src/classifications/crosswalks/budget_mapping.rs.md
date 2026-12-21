<!-- Year/fund classification identity; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for year/fund classification identity.

# Does not own

This file does not own financial execution, ledger posting, live filing, legal decisions, government action or external communications.

# Invariants

Require exact original fiscal year and fund reference before treating two equal totals as parity.

# Integration

~~~text
Scoped approved source owner evidence
   ↓
Year/fund classification identity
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

**Proposed; NotRun.** Two snapshots total the same amount but a loan is tied to a wrong counterparty. Cutoff reconciliation and elimination are blocked for that item; neither source ledger changes. Additional scoped invariant fixture R: Two fiscal years carry USD 100 but one record is attached to the other year's fund. Equal total cannot qualify cutover; the old view stays available and unchanged.

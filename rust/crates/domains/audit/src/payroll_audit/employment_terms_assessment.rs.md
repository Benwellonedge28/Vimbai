<!-- Qualify employment terms assessment in audit payroll audit; planned design only, no implementation claimed. -->

# Ownership

This file owns employment terms assessment administrative evidence status, stable source links and retained decisions in audit payroll audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep employment terms assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped payroll audit source references
   ↓
Qualify employment terms assessment in audit payroll audit
   ↓
Authorized audit payroll audit reviewer
~~~

# Scalability

Page by the stable employment terms assessment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior employment terms assessment readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [M](../../AUDIT-ACCEPTANCE-150.md#m) with this independently seeded, synthetic Audit assertion:

Terms R1 authorize an hourly rate different from R2. Match work to its effective edition; reviewing R1 cannot approve unpaid or unreviewed R2 adjustments.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

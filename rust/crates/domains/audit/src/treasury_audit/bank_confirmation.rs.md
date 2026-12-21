<!-- Qualify bank confirmation in audit treasury audit; planned design only, no implementation claimed. -->

# Ownership

This file owns bank confirmation administrative evidence status, stable source links and retained decisions in audit treasury audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep the bank confirmation value attached to the qualified treasury audit work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped treasury audit source references
   ↓
Qualify bank confirmation in audit treasury audit
   ↓
Authorized audit treasury audit reviewer
~~~

# Scalability

Page by the stable bank confirmation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior bank confirmation readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [T](../../AUDIT-ACCEPTANCE-150.md#t) with this independently seeded, synthetic Audit assertion:

Request R concerns account A and cutoff D. An otherwise matching reply for account B leaves R unanswered, without qualifying a deposit or settlement.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

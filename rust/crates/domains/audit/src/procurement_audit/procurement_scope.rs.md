<!-- Qualify procurement scope in audit procurement audit; planned design only, no implementation claimed. -->

# Ownership

This file owns procurement scope administrative evidence status, stable source links and retained decisions in audit procurement audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep the procurement scope value attached to the qualified procurement audit work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped procurement audit source references
   ↓
Qualify procurement scope in audit procurement audit
   ↓
Authorized audit procurement audit reviewer
~~~

# Scalability

Page by the stable procurement scope identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior procurement scope readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [A](../../AUDIT-ACCEPTANCE-150.md#a) with this independently seeded, synthetic Audit assertion:

The same tender label appears in E1 and E2. E2 evidence cannot populate E1; a later E1 scope revision retains original cut and source identity.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.

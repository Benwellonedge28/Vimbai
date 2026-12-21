<!-- Qualify impairment assessment in audit investment audit; planned design only, no implementation claimed. -->

# Ownership

This file owns impairment assessment administrative evidence status, stable source links and retained decisions in audit investment audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep impairment assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped investment audit source references
   ↓
Qualify impairment assessment in audit investment audit
   ↓
Authorized audit investment audit reviewer
~~~

# Scalability

Page by the stable impairment assessment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior impairment assessment readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D139-C](../../../investment/INVESTMENT-ACCEPTANCE-139.md#d139-c) with an isolated fixture for this Audit assertion. This replaces the prior inventory-count example, which did not test this responsibility.

Extend the independently evidenced same-basis valuation comparison with a synthetic Accounting impairment claim. A recognized USD100 carrying amount and eligible USD80 recoverable amount for the same holding, currency and cutoff support checking a USD20 claimed decrease under the fixture. If USD80 is only a scenario, refers to another holding, or comes from a different cutoff, mark the claim Unverified, not zero or posted. Retain the original amounts and records. Audit does not determine Accounting treatment or post an adjustment.

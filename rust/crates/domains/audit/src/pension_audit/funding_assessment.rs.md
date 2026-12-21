<!-- Qualify funding assessment in audit pension audit; planned design only, no implementation claimed. -->

# Ownership

This file owns funding assessment administrative evidence status, stable source links and retained decisions in audit pension audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep funding assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped pension audit source references
   ↓
Qualify funding assessment in audit pension audit
   ↓
Authorized audit pension audit reviewer
~~~

# Scalability

Page by the stable funding assessment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior funding assessment readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [P04](../../../pensions/PENSIONS-ACCEPTANCE-164.md#p04) with an isolated fixture for this Audit assertion. This replaces the prior inventory-count example, which did not test this responsibility.

At one pension scheme and cutoff, use USD1,000 qualified opening assets, zero observed return, USD25 expected return, no flows, and a separately supplied same-edition obligation of USD1,250. Verify actual assets remain USD1,000 and the comparison shows a USD250 funding gap. On missing actual-return evidence, return Incomplete rather than substituting zero or USD25. Evidence from another scheme or cutoff does not qualify. Audit changes no assets, obligations, benefits or postings.

<!-- Qualify maturity assessment in audit liability audit; planned design only, no implementation claimed. -->

# Ownership

This file owns maturity assessment administrative evidence status, stable source links and retained decisions in audit liability audit.

Planned implementation: `src/liability_audit/maturity_assessment.rs`, [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2102).

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep maturity assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped liability audit source references
   ↓
Qualify maturity assessment in audit liability audit
   ↓
Authorized audit liability audit reviewer
~~~

# Scalability

Page by the stable maturity assessment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior maturity assessment readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D137-B](../../../liabilities/LIABILITIES-ACCEPTANCE-137.md#d137-b) with isolated synthetic evidence.

Verify principal installments of USD150, USD250 and USD600 on the precise approved irregular dates. Identical total on a monthly redistribution fails the maturity assertion without rewriting any installment.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.

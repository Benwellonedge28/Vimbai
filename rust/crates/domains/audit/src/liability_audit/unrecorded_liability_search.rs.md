<!-- Qualify unrecorded liability search in audit liability audit; planned design only, no implementation claimed. -->

# Ownership

This file owns unrecorded liability search administrative evidence status, stable source links and retained decisions in audit liability audit.

Planned implementation: `src/liability_audit/unrecorded_liability_search.rs`, [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2101).

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep the unrecorded liability search value attached to the qualified liability audit work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped liability audit source references
   ↓
Qualify unrecorded liability search in audit liability audit
   ↓
Authorized audit liability audit reviewer
~~~

# Scalability

Page by the stable unrecorded liability search identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior unrecorded liability search readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D137-C](../../../liabilities/LIABILITIES-ACCEPTANCE-137.md#d137-c) with isolated synthetic evidence.

Starting from independent USD100 acceptance and a correctly matched USD80 invoice, mark USD20 unbilled for investigation. Do not treat missing evidence as zero or create a second accrual or posting.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.

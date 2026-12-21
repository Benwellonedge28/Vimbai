<!-- Qualify liability conclusion in audit liability audit; planned design only, no implementation claimed. -->

# Ownership

This file owns liability conclusion administrative evidence status, stable source links and retained decisions in audit liability audit.

Planned implementation: `src/liability_audit/liability_conclusion.rs`, [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2105).

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep liability conclusion scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped liability audit source references
   ↓
Qualify liability conclusion in audit liability audit
   ↓
Authorized audit liability audit reviewer
~~~

# Scalability

Page by the stable liability conclusion identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior liability conclusion readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D137-F](../../../liabilities/LIABILITIES-ACCEPTANCE-137.md#d137-f) with isolated synthetic evidence.

USD240 paid remains unapplied until the owner allocates USD200 principal and USD40 charges against USD1,000 and USD70. Verify USD800 and USD30 remain only after matching application, while posting remains unconfirmed without its original receipt.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.

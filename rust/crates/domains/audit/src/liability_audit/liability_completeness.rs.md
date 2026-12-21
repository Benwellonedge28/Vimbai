<!-- Qualify liability completeness in audit liability audit; planned design only, no implementation claimed. -->

# Ownership

This file owns liability completeness administrative evidence status, stable source links and retained decisions in audit liability audit.

Planned implementation: `src/liability_audit/liability_completeness.rs`, [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2098).

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. For liability completeness, bind continuation to the qualified scope, snapshot, cursor and filters; do not certify completeness until authorized coverage is reconciled. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped liability audit source references
   ↓
Qualify liability completeness in audit liability audit
   ↓
Authorized audit liability audit reviewer
~~~

# Scalability

Page by the stable liability completeness identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior liability completeness readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D137-C](../../../liabilities/LIABILITIES-ACCEPTANCE-137.md#d137-c) with isolated synthetic evidence.

Same-scope USD100 accepted accrual and matching USD80 invoice leave USD20 unbilled and USD80 invoiced. An incomplete source cannot qualify completeness, and an unmatched invoice cannot inflate the claim to USD180.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.

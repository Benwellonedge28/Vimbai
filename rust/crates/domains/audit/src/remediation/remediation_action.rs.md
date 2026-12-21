<!-- Qualify remediation action in audit remediation; planned design only, no implementation claimed. -->

# Ownership

This file owns remediation action administrative evidence status, stable source links and retained decisions in audit remediation.

Planned implementation: `src/remediation/remediation_action.rs`, [pinned Audit design](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L2534).

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Severity requires criteria and observed impact; proposed, claimed implemented and independently verified remedies are different. An open or recurring issue must not disappear from aggregate counts. Keep the remediation action value attached to the qualified remediation work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped remediation source references
   ↓
Qualify remediation action in audit remediation
   ↓
Authorized audit remediation reviewer
~~~

# Scalability

Page by the stable remediation action identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior remediation action readback state unchanged. Never infer a pass.

# Serialization

Version `FindingId`, `SeverityEdition`, `Revision`, `ManagementActionRef`, `RetestRef`, `IndependentReviewer`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [L](../../AUDIT-ACCEPTANCE-150.md#l) with isolated synthetic evidence.

Qualify the observed action separately from the proposed action and management's completion claim. A subsequent failed independent retest prevents closure; do not dispatch corrective work.

Record the frozen Book scope, criteria edition, original owner evidence and observed result. Audit makes no source-owner writes, payments or postings.

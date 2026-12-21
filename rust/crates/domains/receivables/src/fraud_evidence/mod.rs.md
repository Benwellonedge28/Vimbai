# Ownership

This file owns the fraud evidence module surface contract for Receivables `fraud_evidence`. The planned target `src/fraud_evidence/mod.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2428.

Exact repository placement verified against [pinned master](../../RECEIVABLES-DESIGN.md) line 2428 for `rust/crates/domains/receivables/src/fraud_evidence/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Expose declared child interfaces: `altered_payment_evidence.rs`, `concealed_overdue_balance.rs`, `duplicate_invoice_signal.rs`, `duplicate_receipt_signal.rs`, `fictitious_receivable_signal.rs`, `incident_binding.rs`, `inconsistent_impairment_assessment.rs`, `misallocated_receipt_signal.rs`, `risk_escalation_binding.rs`, `suspicious_write_off.rs`, `unauthorised_credit_note.rs`, `unexpected_debtor_detail_change.rs`, `unexplained_balance_adjustment.rs`, `unusual_recovery_signal.rs`, `unusual_refund_signal.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Reported signal catalogue exposes opaque review descriptors and independent original source IDs; no fraud determination, external collection, debt adjustment or contact details. Exact local direct children: fictitious_receivable_signal.rs, duplicate_invoice_signal.rs, unauthorised_credit_note.rs, suspicious_write_off.rs, unexplained_balance_adjustment.rs, duplicate_receipt_signal.rs, misallocated_receipt_signal.rs, unusual_refund_signal.rs, altered_payment_evidence.rs, unexpected_debtor_detail_change.rs, concealed_overdue_balance.rs, inconsistent_impairment_assessment.rs, unusual_recovery_signal.rs, risk_escalation_binding.rs, incident_binding.rs.

Exact direct planned child contracts: `altered_payment_evidence.rs.md`, `concealed_overdue_balance.rs.md`, `duplicate_invoice_signal.rs.md`, `duplicate_receipt_signal.rs.md`, `fictitious_receivable_signal.rs.md`, `incident_binding.rs.md`, `inconsistent_impairment_assessment.rs.md`, `misallocated_receipt_signal.rs.md`, `risk_escalation_binding.rs.md`, `suspicious_write_off.rs.md`, `unauthorised_credit_note.rs.md`, `unexpected_debtor_detail_change.rs.md`, `unexplained_balance_adjustment.rs.md`, `unusual_recovery_signal.rs.md`, `unusual_refund_signal.rs.md`.

# Integration

```text
authorized policy and qualified source evidence
   ↓
fraud evidence module surface
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible fraud evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two fictitious signal rows cross-reference separate invoice and receipt IDs; supplied review statuses differ, and catalogue reading makes neither accounting nor collection changes.

Case trace: [h](../../RECEIVABLES-ACCEPTANCE-158.md#h).

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the fraud evidence module surface contract for Payables `fraud_evidence`. The planned target `src/fraud_evidence/mod.rs` appears in the [pinned master](../../PAYABLES-DESIGN.md) at source line 2094.

Exact repository placement verified against [pinned master](../../PAYABLES-DESIGN.md) line 2094 for `rust/crates/domains/payables/src/fraud_evidence/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Expose declared child interfaces: `changed_settlement_details_signal.rs`, `conflicting_approval_signal.rs`, `duplicate_invoice_signal.rs`, `duplicate_payment_signal.rs`, `duplicate_receipt_signal.rs`, `excessive_reimbursement_signal.rs`, `fictitious_supplier_signal.rs`, `incident_binding.rs`, `inflated_invoice_signal.rs`, `invoice_splitting_signal.rs`, `related_party_signal.rs`, `risk_escalation_binding.rs`, `unauthorised_expense_signal.rs`, `unauthorised_refund_signal.rs`, `unusual_credit_note_signal.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: evidence catalogue presents owner-supplied indicator records, not a determination of wrongdoing or collection action; direct owner interfaces are exactly duplicate_invoice_signal.rs, duplicate_payment_signal.rs, duplicate_receipt_signal.rs, inflated_invoice_signal.rs, invoice_splitting_signal.rs, fictitious_supplier_signal.rs, changed_settlement_details_signal.rs, unauthorised_expense_signal.rs, excessive_reimbursement_signal.rs, conflicting_approval_signal.rs, unusual_credit_note_signal.rs, unauthorised_refund_signal.rs, related_party_signal.rs, risk_escalation_binding.rs, incident_binding.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `changed_settlement_details_signal.rs.md`, `conflicting_approval_signal.rs.md`, `duplicate_invoice_signal.rs.md`, `duplicate_payment_signal.rs.md`, `duplicate_receipt_signal.rs.md`, `excessive_reimbursement_signal.rs.md`, `fictitious_supplier_signal.rs.md`, `incident_binding.rs.md`, `inflated_invoice_signal.rs.md`, `invoice_splitting_signal.rs.md`, `related_party_signal.rs.md`, `risk_escalation_binding.rs.md`, `unauthorised_expense_signal.rs.md`, `unauthorised_refund_signal.rs.md`, `unusual_credit_note_signal.rs.md`.

# Integration

```text
current scoped policy editions and qualified owner evidence
   ↓
fraud evidence module surface
   ↓
approved decision and secure disclosure
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible fraud evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two review flags with same label but different source invoice IDs return separate records, with unknown and cleared review statuses distinct.

Case trace: [h](../../PAYABLES-ACCEPTANCE-159.md#h).

Apply [H](../../PAYABLES-ACCEPTANCE-159.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

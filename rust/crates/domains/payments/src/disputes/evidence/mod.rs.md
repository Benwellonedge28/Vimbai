<!-- Src Disputes Evidence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `customer_confirmation.rs`, `delivery_evidence_binding.rs`, `dispute_document_binding.rs`, `evidence_submission_binding.rs`, `transaction_evidence.rs`. The pinned owner design declares `src/disputes/evidence/mod.rs` at line 1395.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A dispute or reversal authorizes no movement. Link original receipt, preserve history and verify amount/currency. Refund requested, externally confirmed and applied separately; preserve unresolved amount and do not mutate past receipts. Expose declared child interfaces: `customer_confirmation.rs`, `delivery_evidence_binding.rs`, `dispute_document_binding.rs`, `evidence_submission_binding.rs`, `transaction_evidence.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `customer_confirmation.rs`, `delivery_evidence_binding.rs`, `dispute_document_binding.rs`, `evidence_submission_binding.rs`, `transaction_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified disputes and original payment observations
   ↓
Src Disputes Evidence interface composition
   ↓
reviewed corrective evidence and Accounting candidates
~~~

# Scalability

No semantic limit is imposed on eligible disputes / evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OriginalMissing`, `RefundUnverified`, `AmountConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CorrectionId`, `OriginalPaymentId`, `SourceReceipt`, `ApprovalRef`, `Currency`, `ExactAmount`, `DisputeState`, `FinalEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD 25 refund requested on an observed USD 100 receipt. Do not mark refunded until independent provider confirms, then record original-linked evidence once; invoice/ledger effects remain owner-controlled. For this module, compare closure over `customer_confirmation.rs`, `delivery_evidence_binding.rs`, `dispute_document_binding.rs`, `evidence_submission_binding.rs`, `transaction_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

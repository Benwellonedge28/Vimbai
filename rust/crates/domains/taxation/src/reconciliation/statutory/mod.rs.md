<!-- Src Reconciliation Statutory interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assessment_to_obligation.rs`, `authority_statement_binding.rs`, `credit_reconciliation.rs`, `refund_reconciliation.rs`, `return_to_assessment.rs`. The pinned owner design declares `src/reconciliation/statutory/mod.rs` at line 2452.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expired or disputed obligation status does not prove adjudication. Payments received, externally confirmed, applied and recognized are independent. Refund, correction or penalty candidates are inert; no actual remittance, appeal or filing is executed. Preserve original assessed amounts and explicit signed delta. Expose mapped local interfaces: `assessment_to_obligation.rs`, `authority_statement_binding.rs`, `credit_reconciliation.rs`, `refund_reconciliation.rs`, `return_to_assessment.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `assessment_to_obligation.rs`, `authority_statement_binding.rs`, `credit_reconciliation.rs`, `refund_reconciliation.rs`, `return_to_assessment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified original assessed records and owner receipts
   ↓
Src Reconciliation Statutory interface composition
   ↓
reconciled assessment movements and case review
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation / statutory module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PaymentUnverified`, `ApplicationUnknown`, `AdjustmentDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AssessmentId`, `OriginalOperationId`, `Currency`, `ExactAmount`, `SettlementRef`, `ApplicationRef`, `AdjustmentRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A verified USD 6 payment against USD 10 due is unapplied and does not reduce outstanding yet. Once applied to correct obligation, USD 4 remains. Replaying original application changes nothing. For this module, compare closure over `assessment_to_obligation.rs`, `authority_statement_binding.rs`, `credit_reconciliation.rs`, `refund_reconciliation.rs`, `return_to_assessment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

<!-- Src Reconciliation Discrepancies interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_difference.rs`, `amount_difference.rs`, `currency_difference.rs`, `duplicate_payment.rs`, `fee_difference.rs`, `missing_payment.rs`, `missing_settlement.rs`, `timing_difference.rs`, `unexplained_deduction.rs`. The pinned owner design declares `src/reconciliation/discrepancies/mod.rs` at line 1558.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Match exact source identity, direction and currency; equal candidates remain ambiguous. Gross, fee, net, applied and unapplied are distinct. A qualified provider settlement does not automatically reduce an invoice; the invoice owner verifies application separately. Expose declared child interfaces: `accounting_difference.rs`, `amount_difference.rs`, `currency_difference.rs`, `duplicate_payment.rs`, `fee_difference.rs`, `missing_payment.rs`, `missing_settlement.rs`, `timing_difference.rs`, `unexplained_deduction.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `accounting_difference.rs`, `amount_difference.rs`, `currency_difference.rs`, `duplicate_payment.rs`, `fee_difference.rs`, `missing_payment.rs`, `missing_settlement.rs`, `timing_difference.rs`, `unexplained_deduction.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified external observations and accounting/receivables refs
   ↓
Src Reconciliation Discrepancies interface composition
   ↓
settlement and allocation evidence review
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation / discrepancies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousMatch`, `UnreconciledResidual`, `ExternalReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PaymentId`, `SourceRef`, `AllocationRef`, `Scope`, `GrossAmount`, `FeeAmount`, `NetAmount`, `Currency`, `ExternalReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Gross USD 100 and evidenced USD 3 fee imply USD 97 provider net; without qualified settlement receipt keep net projected, and without applied allocation no invoice amount changes. For this module, compare closure over `accounting_difference.rs`, `amount_difference.rs`, `currency_difference.rs`, `duplicate_payment.rs`, `fee_difference.rs`, `missing_payment.rs`, `missing_settlement.rs`, `timing_difference.rs`, `unexplained_deduction.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

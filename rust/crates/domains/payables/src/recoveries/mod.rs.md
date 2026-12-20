<!-- Src Recoveries interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `advance_recovery_binding.rs`, `duplicate_payment_detection.rs`, `offset_binding.rs`, `overpayment_detection.rs`, `receivable_reclassification_binding.rs`, `recovery_entitlement.rs`, `recovery_reconciliation.rs`, `recovery_reference.rs`, `refund_confirmation.rs`, `refund_entitlement.rs`, `supplier_refund_request.rs`, `unapplied_supplier_credit.rs`. The pinned owner design declares `src/recoveries/mod.rs` at line 1596.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Append immutable correction against original; do not overwrite issued bill, assume tax applicability or infer actual refund or penalty. Hold/dispute affects eligibility under policy, not a fictional reduction. Preserve date/currency and versioned treatment. Expose declared child interfaces: `advance_recovery_binding.rs`, `duplicate_payment_detection.rs`, `offset_binding.rs`, `overpayment_detection.rs`, `receivable_reclassification_binding.rs`, `recovery_entitlement.rs`, `recovery_reconciliation.rs`, `recovery_reference.rs`, `refund_confirmation.rs`, `refund_entitlement.rs`, `supplier_refund_request.rs`, `unapplied_supplier_credit.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `advance_recovery_binding.rs`, `duplicate_payment_detection.rs`, `offset_binding.rs`, `overpayment_detection.rs`, `receivable_reclassification_binding.rs`, `recovery_entitlement.rs`, `recovery_reconciliation.rs`, `recovery_reference.rs`, `refund_confirmation.rs`, `refund_entitlement.rs`, `supplier_refund_request.rs`, `unapplied_supplier_credit.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original issued document and independently approved changes
   ↓
Src Recoveries interface composition
   ↓
reviewed corrections and contractual timing
~~~

# Scalability

No semantic limit is imposed on eligible recoveries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `OriginalMissing`, `EffectiveDateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `OriginalSourceRef`, `Revision`, `AdjustmentRef`, `Amount`, `Currency`, `EffectivePeriod`, `AuthorityRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 10 return request on an issued USD 100 bill does not reduce it. Authorized correction can produce USD 90 once through owner decisions, preserving original bill and evidence. For this module, compare closure over `advance_recovery_binding.rs`, `duplicate_payment_detection.rs`, `offset_binding.rs`, `overpayment_detection.rs`, `receivable_reclassification_binding.rs`, `recovery_entitlement.rs`, `recovery_reconciliation.rs`, `recovery_reference.rs`, `refund_confirmation.rs`, `refund_entitlement.rs`, `supplier_refund_request.rs`, `unapplied_supplier_credit.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

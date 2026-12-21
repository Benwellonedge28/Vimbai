<!-- Src Adjustments interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_evidence.rs`, `adjustment_reason.rs`, `adjustment_receipt.rs`, `adjustment_request.rs`, `adjustment_verification.rs`, `approval_binding.rs`, `breakage_record.rs`, `insurance_claim_binding.rs`, `loss_reconciliation.rs`, `loss_record.rs`, `measurement_difference.rs`, `missing_stock.rs`, `shrinkage_observation.rs`, `spoilage_record.rs`, `suspected_theft_evidence.rs`. The pinned owner design declares `src/adjustments/mod.rs` at line 1448.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A blind count and later movements are independently logged. Adjustments are original-linked signed change, never rewrite prior movements. Quantities and exact units must reconcile per lot, location and owner; equal total cannot repair incorrect references. Expose these mapped children: `adjustment_commitment.rs`, `adjustment_evidence.rs`, `adjustment_reason.rs`, `adjustment_receipt.rs`, `adjustment_request.rs`, `adjustment_verification.rs`, `approval_binding.rs`, `breakage_record.rs`, `insurance_claim_binding.rs`, `loss_reconciliation.rs`, `loss_record.rs`, `measurement_difference.rs`, `missing_stock.rs`, `shrinkage_observation.rs`, `spoilage_record.rs`, `suspected_theft_evidence.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `adjustment_evidence.rs`, `adjustment_reason.rs`, `adjustment_receipt.rs`, `adjustment_request.rs`, `adjustment_verification.rs`, `approval_binding.rs`, `breakage_record.rs`, `insurance_claim_binding.rs`, `loss_reconciliation.rs`, `loss_record.rs`, `measurement_difference.rs`, `missing_stock.rs`, `shrinkage_observation.rs`, `spoilage_record.rs`, `suspected_theft_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved observations, captured movements and count cutoffs
   ↓
Src Adjustments interface composition
   ↓
qualified immutable stock adjustments
~~~

# Scalability

No semantic limit is imposed on eligible adjustments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CountIncomplete`, `MovementGap`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CountId`, `CountCutoff`, `StockItemId`, `MovementSequence`, `ObservedAmount`, `ExpectedAmount`, `AdjustmentId`, `Receipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Expected 10, count 8, +3 accepted after count cutoff. At approval stock is 13 before correction and 11 after -2, not overwritten to 8. For this module, compare closure over `adjustment_evidence.rs`, `adjustment_reason.rs`, `adjustment_receipt.rs`, `adjustment_request.rs`, `adjustment_verification.rs`, `approval_binding.rs`, `breakage_record.rs`, `insurance_claim_binding.rs`, `loss_reconciliation.rs`, `loss_record.rs`, `measurement_difference.rs`, `missing_stock.rs`, `shrinkage_observation.rs`, `spoilage_record.rs`, `suspected_theft_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

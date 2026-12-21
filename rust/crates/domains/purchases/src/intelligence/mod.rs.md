<!-- Src Intelligence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `abnormal_price_signals.rs`, `discount_opportunity_signals.rs`, `duplicate_invoice_signals.rs`, `duplicate_purchase_signals.rs`, `explanation.rs`, `missing_receipt_signals.rs`, `rebate_opportunity_signals.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `recurring_purchase_signals.rs`, `split_purchase_signals.rs`, `supplier_concentration_signals.rs`, `unusual_quantity_signals.rs`, `unusual_return_signals.rs`. The pinned owner design declares `src/intelligence/mod.rs` at line 2369.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Ordered, dispatched, received, accepted, matched and paid remain distinct. Reports refer to exact acceptance and amounts; no payment or accounting from projections. Expose the mapped local interfaces: `abnormal_price_signals.rs`, `discount_opportunity_signals.rs`, `duplicate_invoice_signals.rs`, `duplicate_purchase_signals.rs`, `explanation.rs`, `missing_receipt_signals.rs`, `rebate_opportunity_signals.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `recurring_purchase_signals.rs`, `split_purchase_signals.rs`, `supplier_concentration_signals.rs`, `unusual_quantity_signals.rs`, `unusual_return_signals.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `abnormal_price_signals.rs`, `discount_opportunity_signals.rs`, `duplicate_invoice_signals.rs`, `duplicate_purchase_signals.rs`, `explanation.rs`, `missing_receipt_signals.rs`, `rebate_opportunity_signals.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `recurring_purchase_signals.rs`, `split_purchase_signals.rs`, `supplier_concentration_signals.rs`, `unusual_quantity_signals.rs`, `unusual_return_signals.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved supplier terms and verified purchase facts
   ↓
Src Intelligence interface composition
   ↓
procurement/payables review and scoped purchase reports
~~~

# Scalability

No semantic limit is imposed on eligible intelligence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AcceptanceMissing`, `InvoiceDisputed`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purchase_id`, `supplier_ref`, `acceptance_ref`, `item_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Seven of ten units accepted at USD2 each; only USD14 of USD20 supports matching, leaving USD6 disputed and no automatic payment. For this module, compare closure over `abnormal_price_signals.rs`, `discount_opportunity_signals.rs`, `duplicate_invoice_signals.rs`, `duplicate_purchase_signals.rs`, `explanation.rs`, `missing_receipt_signals.rs`, `rebate_opportunity_signals.rs`, `recommendation_context.rs`, `recommendation_validation.rs`, `recurring_purchase_signals.rs`, `split_purchase_signals.rs`, `supplier_concentration_signals.rs`, `unusual_quantity_signals.rs`, `unusual_return_signals.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

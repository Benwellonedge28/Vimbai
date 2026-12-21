<!-- Src Analytics interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acquisition_lead_time.rs`, `category_expenditure.rs`, `discount_utilisation.rs`, `matching_performance.rs`, `metric_definitions.rs`, `metric_evidence.rs`, `purchase_frequency.rs`, `purchase_price_variance.rs`, `purchase_volume.rs`, `rebate_eligibility_evidence.rs`, `return_frequency.rs`, `supplier_concentration.rs`, `verification.rs`. The pinned owner design declares `src/analytics/mod.rs` at line 2315.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Ordered, dispatched, received, accepted, matched and paid remain distinct. Reports refer to exact acceptance and amounts; no payment or accounting from projections. Expose the mapped local interfaces: `acquisition_lead_time.rs`, `category_expenditure.rs`, `discount_utilisation.rs`, `matching_performance.rs`, `metric_definitions.rs`, `metric_evidence.rs`, `purchase_frequency.rs`, `purchase_price_variance.rs`, `purchase_volume.rs`, `rebate_eligibility_evidence.rs`, `return_frequency.rs`, `supplier_concentration.rs`, `verification.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `acquisition_lead_time.rs`, `category_expenditure.rs`, `discount_utilisation.rs`, `matching_performance.rs`, `metric_definitions.rs`, `metric_evidence.rs`, `purchase_frequency.rs`, `purchase_price_variance.rs`, `purchase_volume.rs`, `rebate_eligibility_evidence.rs`, `return_frequency.rs`, `supplier_concentration.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved supplier terms and verified purchase facts
   ↓
Src Analytics interface composition
   ↓
procurement/payables review and scoped purchase reports
~~~

# Scalability

No semantic limit is imposed on eligible analytics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AcceptanceMissing`, `InvoiceDisputed`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purchase_id`, `supplier_ref`, `acceptance_ref`, `item_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Seven of ten units accepted at USD2 each; only USD14 of USD20 supports matching, leaving USD6 disputed and no automatic payment. For this module, compare closure over `acquisition_lead_time.rs`, `category_expenditure.rs`, `discount_utilisation.rs`, `matching_performance.rs`, `metric_definitions.rs`, `metric_evidence.rs`, `purchase_frequency.rs`, `purchase_price_variance.rs`, `purchase_volume.rs`, `rebate_eligibility_evidence.rs`, `return_frequency.rs`, `supplier_concentration.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

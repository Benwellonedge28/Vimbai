<!-- Src Queries module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named queries module interfaces, including `discrepancies.rs`, `pagination.rs`, `pending_acceptance.rs`, `purchase_history.rs`, `purchase_receipts.rs`, `purchase_returns.rs`, `purchases.rs`, `purchases_by_currency.rs`, `purchases_by_department.rs`, `purchases_by_period.rs`, `purchases_by_resource.rs`, `purchases_by_supplier.rs`, `reconciliation_status.rs`, `unmatched_invoices.rs`. The pinned owner design declares `src/queries/mod.rs` at line 2267.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Ordered, dispatched, received, accepted, matched and paid remain distinct. Reports refer to exact acceptance and amounts; no payment or accounting from projections. Expose the mapped local interfaces: `discrepancies.rs`, `pagination.rs`, `pending_acceptance.rs`, `purchase_history.rs`, `purchase_receipts.rs`, `purchase_returns.rs`, `purchases.rs`, `purchases_by_currency.rs`, `purchases_by_department.rs`, `purchases_by_period.rs`, `purchases_by_resource.rs`, `purchases_by_supplier.rs`, `reconciliation_status.rs`, `unmatched_invoices.rs`. Loading a module does not activate permissions or change durable state. Expose each previously verified child interface only in its declared role: `discrepancies.rs`, `pagination.rs`, `pending_acceptance.rs`, `purchase_history.rs`, `purchase_receipts.rs`, `purchase_returns.rs`, `purchases.rs`, `purchases_by_currency.rs`, `purchases_by_department.rs`, `purchases_by_period.rs`, `purchases_by_resource.rs`, `purchases_by_supplier.rs`, `reconciliation_status.rs`, `unmatched_invoices.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved supplier terms and verified purchase facts
   ↓
Src Queries module boundary
   ↓
procurement/payables review and scoped purchase reports
~~~

# Scalability

No semantic limit is imposed on eligible queries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AcceptanceMissing`, `InvoiceDisputed`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purchase_id`, `supplier_ref`, `acceptance_ref`, `item_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Seven of ten units accepted at USD2 each; only USD14 of USD20 supports matching, leaving USD6 disputed and no automatic payment. In a synthetic composition fixture, import each previously qualified child (`discrepancies.rs`, `pagination.rs`, `pending_acceptance.rs`, `purchase_history.rs`, `purchase_receipts.rs`, `purchase_returns.rs`, `purchases.rs`, `purchases_by_currency.rs`, `purchases_by_department.rs`, `purchases_by_period.rs`, `purchases_by_resource.rs`, `purchases_by_supplier.rs`, `reconciliation_status.rs`, `unmatched_invoices.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

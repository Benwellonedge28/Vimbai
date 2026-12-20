<!-- Src Accounting Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accrual_reference.rs`, `acquisition_facts.rs`, `adjustment_reference.rs`, `asset_recognition_reference.rs`, `commitment_receipt.rs`, `expense_recognition_reference.rs`, `financial_status.rs`, `goods_received_not_invoiced_reference.rs`, `inventory_recognition_reference.rs`, `invoice_received_not_acquired_reference.rs`, `liability_reference.rs`, `prepayment_reference.rs`, `recognition_request.rs`, `reconciliation.rs`, `reversal_reference.rs`, `settlement_reference.rs`, `tax_reference.rs`. The pinned owner design declares `src/accounting_integration/mod.rs` at line 1857.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `accrual_reference.rs`, `acquisition_facts.rs`, `adjustment_reference.rs`, `asset_recognition_reference.rs`, `commitment_receipt.rs`, `expense_recognition_reference.rs`, `financial_status.rs`, `goods_received_not_invoiced_reference.rs`, `inventory_recognition_reference.rs`, `invoice_received_not_acquired_reference.rs`, `liability_reference.rs`, `prepayment_reference.rs`, `recognition_request.rs`, `reconciliation.rs`, `reversal_reference.rs`, `settlement_reference.rs`, `tax_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `accrual_reference.rs`, `acquisition_facts.rs`, `adjustment_reference.rs`, `asset_recognition_reference.rs`, `commitment_receipt.rs`, `expense_recognition_reference.rs`, `financial_status.rs`, `goods_received_not_invoiced_reference.rs`, `inventory_recognition_reference.rs`, `invoice_received_not_acquired_reference.rs`, `liability_reference.rs`, `prepayment_reference.rs`, `recognition_request.rs`, `reconciliation.rs`, `reversal_reference.rs`, `settlement_reference.rs`, `tax_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified commercial evidence and Accounting/Ledger owners
   ↓
Src Accounting Integration interface composition
   ↓
Purchases financial-status reader
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation and independent authority edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for original scope, exact currency/amount, qualification and authoritative receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Received bill versus liability and posting. Record vendor bill USD 100 and a qualified accepted receipt covering USD 75. Independent Accounting qualifies USD 75 as liability; no posting receipt exists and no funds settled. Show 100 billed, 75 qualified liability, 25 unresolved matching, posting unknown. A qualified posting receipt later matches exact original operation and scope, not simply amount. For this module, compare closure over `accrual_reference.rs`, `acquisition_facts.rs`, `adjustment_reference.rs`, `asset_recognition_reference.rs`, `commitment_receipt.rs`, `expense_recognition_reference.rs`, `financial_status.rs`, `goods_received_not_invoiced_reference.rs`, `inventory_recognition_reference.rs`, `invoice_received_not_acquired_reference.rs`, `liability_reference.rs`, `prepayment_reference.rs`, `recognition_request.rs`, `reconciliation.rs`, `reversal_reference.rs`, `settlement_reference.rs`, `tax_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

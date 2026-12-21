<!-- Src Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `accounting_reconciliation.rs`, `carrier_reconciliation.rs`, `consignment_reconciliation.rs`, `costing_reconciliation.rs`, `custody_reconciliation.rs`, `delivery_reconciliation.rs`, `discrepancy.rs`, `document_reconciliation.rs`, `freight_charge_reconciliation.rs`, `inventory_reconciliation.rs`, `order_reconciliation.rs`, `package_reconciliation.rs`, `quantity_reconciliation.rs`, `resolution.rs`, `return_reconciliation.rs`, `shipment_reconciliation.rs`, `transport_reconciliation.rs`, `verification.rs`. The pinned owner design declares `src/reconciliation/mod.rs` at line 2395.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Costing owns calculation basis, original accepted freight and tariff are evidenced separately, Accounting owns recognition and Ledger Services durable posting. Environmental estimates are labelled separately from observation; no payment or invoice from arrival alone. Expose the mapped child interfaces: `accounting_reconciliation.rs`, `carrier_reconciliation.rs`, `consignment_reconciliation.rs`, `costing_reconciliation.rs`, `custody_reconciliation.rs`, `delivery_reconciliation.rs`, `discrepancy.rs`, `document_reconciliation.rs`, `freight_charge_reconciliation.rs`, `inventory_reconciliation.rs`, `order_reconciliation.rs`, `package_reconciliation.rs`, `quantity_reconciliation.rs`, `resolution.rs`, `return_reconciliation.rs`, `shipment_reconciliation.rs`, `transport_reconciliation.rs`, `verification.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Expose each previously verified child interface only in its declared role: `accounting_reconciliation.rs`, `carrier_reconciliation.rs`, `consignment_reconciliation.rs`, `costing_reconciliation.rs`, `custody_reconciliation.rs`, `delivery_reconciliation.rs`, `discrepancy.rs`, `document_reconciliation.rs`, `freight_charge_reconciliation.rs`, `inventory_reconciliation.rs`, `order_reconciliation.rs`, `package_reconciliation.rs`, `quantity_reconciliation.rs`, `resolution.rs`, `return_reconciliation.rs`, `shipment_reconciliation.rs`, `transport_reconciliation.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified transport, care, contract and financial records
   ↓
Src Reconciliation module boundary
   ↓
owner-specific shipment and financial handoffs
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ChargeUnqualified`, `OwnerReceiptMissing`, `ReconciliationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ChargeCandidateId`, `LegId`, `AcceptedQuantity`, `RateEdition`, `Currency`, `ApprovalRef`, `SourceRecordRef`, `LedgerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 2-per-unit qualified rate and seven accepted units support USD 14 charge candidate. Dispatched 10 does not support USD 20. No issued document, settled payment or posted status without independent receipts. In a synthetic composition fixture, import each previously qualified child (`accounting_reconciliation.rs`, `carrier_reconciliation.rs`, `consignment_reconciliation.rs`, `costing_reconciliation.rs`, `custody_reconciliation.rs`, `delivery_reconciliation.rs`, `discrepancy.rs`, `document_reconciliation.rs`, `freight_charge_reconciliation.rs`, `inventory_reconciliation.rs`, `order_reconciliation.rs`, `package_reconciliation.rs`, `quantity_reconciliation.rs`, `resolution.rs`, `return_reconciliation.rs`, `shipment_reconciliation.rs`, `transport_reconciliation.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

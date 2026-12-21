<!-- Src Accounting Integration composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `accrued_cost_reference.rs`, `adjustment_reference.rs`, `commitment_receipt.rs`, `damage_reference.rs`, `financial_status.rs`, `freight_expense_reference.rs`, `goods_in_transit_reference.rs`, `insurance_recovery_reference.rs`, `inventory_transfer_reference.rs`, `landed_cost_reference.rs`, `logistics_revenue_reference.rs`, `loss_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `reversal_reference.rs`. The pinned owner design declares `src/accounting_integration/mod.rs` at line 2071.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Costing owns calculation basis, original accepted freight and tariff are evidenced separately, Accounting owns recognition and Ledger Services durable posting. Environmental estimates are labelled separately from observation; no payment or invoice from arrival alone. Expose the mapped child interfaces: `accrued_cost_reference.rs`, `adjustment_reference.rs`, `commitment_receipt.rs`, `damage_reference.rs`, `financial_status.rs`, `freight_expense_reference.rs`, `goods_in_transit_reference.rs`, `insurance_recovery_reference.rs`, `inventory_transfer_reference.rs`, `landed_cost_reference.rs`, `logistics_revenue_reference.rs`, `loss_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `reversal_reference.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Preserve child authority for `accrued_cost_reference.rs`, `adjustment_reference.rs`, `commitment_receipt.rs`, `damage_reference.rs`, `financial_status.rs`, `freight_expense_reference.rs`, `goods_in_transit_reference.rs`, `insurance_recovery_reference.rs`, `inventory_transfer_reference.rs`, `landed_cost_reference.rs`, `logistics_revenue_reference.rs`, `loss_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `reversal_reference.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
qualified transport, care, contract and financial records
   ↓
Src Accounting Integration composition contract
   ↓
owner-specific shipment and financial handoffs
~~~

# Scalability

No semantic limit is imposed on eligible accounting integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ChargeUnqualified`, `OwnerReceiptMissing`, `ReconciliationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ChargeCandidateId`, `LegId`, `AcceptedQuantity`, `RateEdition`, `Currency`, `ApprovalRef`, `SourceRecordRef`, `LedgerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A USD 2-per-unit qualified rate and seven accepted units support USD 14 charge candidate. Dispatched 10 does not support USD 20. No issued document, settled payment or posted status without independent receipts. Independently exercise the boundary with `accrued_cost_reference.rs`, `adjustment_reference.rs`, `commitment_receipt.rs`, `damage_reference.rs`, `financial_status.rs`, `freight_expense_reference.rs`, `goods_in_transit_reference.rs`, `insurance_recovery_reference.rs`, `inventory_transfer_reference.rs`, `landed_cost_reference.rs`, `logistics_revenue_reference.rs`, `loss_reference.rs`, `recognition_evidence.rs`, `reconciliation.rs`, `reversal_reference.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.

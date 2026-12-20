<!-- Freight charges; planned design only, no implementation claimed. -->

# Ownership

This file owns the freight charges module public surface, including actual_charge_reference.rs, charge_basis.rs, charge_reference.rs, contracted_charge_reference.rs, discrepancy.rs, estimated_charge_reference.rs, invoice_reference.rs, quotation_reference.rs. The pinned owner design declares `src/freight_charges/mod.rs` at line 1951.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Costing owns calculation basis, original accepted freight and tariff are evidenced separately, Accounting owns recognition and Ledger Services durable posting. Environmental estimates are labelled separately from observation; no payment or invoice from arrival alone. Expose the mapped child interfaces: `actual_charge_reference.rs`, `charge_basis.rs`, `charge_inputs/`, `charge_reference.rs`, `contracted_charge_reference.rs`, `discrepancy.rs`, `estimated_charge_reference.rs`, `invoice_reference.rs`, `quotation_reference.rs`, `reconciliation.rs`, `supplementary_charges/`, `tariff_reference.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
qualified transport, care, contract and financial records
   ↓
Freight charges
   ↓
owner-specific shipment and financial handoffs
~~~

# Scalability

No semantic limit is imposed on eligible freight charges module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ChargeUnqualified`, `OwnerReceiptMissing`, `ReconciliationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ChargeCandidateId`, `LegId`, `AcceptedQuantity`, `RateEdition`, `Currency`, `ApprovalRef`, `SourceRecordRef`, `LedgerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 2-per-unit qualified rate and seven accepted units support USD 14 charge candidate. Dispatched 10 does not support USD 20. No issued document, settled payment or posted status without independent receipts. For freight charges, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for actual_charge_reference.rs, charge_basis.rs, charge_reference.rs, contracted_charge_reference.rs, discrepancy.rs, estimated_charge_reference.rs, invoice_reference.rs, quotation_reference.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.

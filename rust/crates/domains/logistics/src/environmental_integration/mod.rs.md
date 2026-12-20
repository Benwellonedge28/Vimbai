<!-- Src Environmental Integration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cargo_weight_evidence.rs`, `distance_evidence.rs`, `emissions_allocation_input.rs`, `energy_usage_reference.rs`, `environmental_report_reference.rs`, `fuel_usage_reference.rs`, `packaging_recovery.rs`, `packaging_usage.rs`, `shipment_activity_evidence.rs`, `transport_mode_evidence.rs`, `waste_evidence.rs`. The pinned owner design declares `src/environmental_integration/mod.rs` at line 2129.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Costing owns calculation basis, original accepted freight and tariff are evidenced separately, Accounting owns recognition and Ledger Services durable posting. Environmental estimates are labelled separately from observation; no payment or invoice from arrival alone. Expose the mapped child interfaces: `cargo_weight_evidence.rs`, `distance_evidence.rs`, `emissions_allocation_input.rs`, `energy_usage_reference.rs`, `environmental_report_reference.rs`, `fuel_usage_reference.rs`, `packaging_recovery.rs`, `packaging_usage.rs`, `shipment_activity_evidence.rs`, `transport_mode_evidence.rs`, `waste_evidence.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `cargo_weight_evidence.rs`, `distance_evidence.rs`, `emissions_allocation_input.rs`, `energy_usage_reference.rs`, `environmental_report_reference.rs`, `fuel_usage_reference.rs`, `packaging_recovery.rs`, `packaging_usage.rs`, `shipment_activity_evidence.rs`, `transport_mode_evidence.rs`, `waste_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified transport, care, contract and financial records
   ↓
Src Environmental Integration interface composition
   ↓
owner-specific shipment and financial handoffs
~~~

# Scalability

No semantic limit is imposed on eligible environmental integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ChargeUnqualified`, `OwnerReceiptMissing`, `ReconciliationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ChargeCandidateId`, `LegId`, `AcceptedQuantity`, `RateEdition`, `Currency`, `ApprovalRef`, `SourceRecordRef`, `LedgerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 2-per-unit qualified rate and seven accepted units support USD 14 charge candidate. Dispatched 10 does not support USD 20. No issued document, settled payment or posted status without independent receipts. For this module, compare closure over `cargo_weight_evidence.rs`, `distance_evidence.rs`, `emissions_allocation_input.rs`, `energy_usage_reference.rs`, `environmental_report_reference.rs`, `fuel_usage_reference.rs`, `packaging_recovery.rs`, `packaging_usage.rs`, `shipment_activity_evidence.rs`, `transport_mode_evidence.rs`, `waste_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

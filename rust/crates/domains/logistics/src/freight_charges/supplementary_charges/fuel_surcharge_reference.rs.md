<!-- Logistics fuel surcharge reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the fuel surcharge reference contract for Logistics `freight_charges/supplementary_charges`. The planned target `src/freight_charges/supplementary_charges/fuel_surcharge_reference.rs` appears in the pinned master at source line 1967.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Costing owns calculation basis, original accepted freight and tariff are evidenced separately, Accounting owns recognition and Ledger Services durable posting. Environmental estimates are labelled separately from observation; no payment or invoice from arrival alone. Carry fuel surcharge reference with exact qualified currency/units, calculation basis and owner edition. Unknown or incompatible basis cannot be interpreted as an observed zero

# Integration

~~~text
qualified transport, care, contract and financial records
   ↓
Logistics fuel surcharge reference contract
   ↓
owner-specific shipment and financial handoffs
~~~

# Scalability

No semantic limit is imposed on eligible fuel surcharge reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `ChargeUnqualified`, `OwnerReceiptMissing`, `ReconciliationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ChargeCandidateId`, `LegId`, `AcceptedQuantity`, `RateEdition`, `Currency`, `ApprovalRef`, `SourceRecordRef`, `LedgerReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: A USD 2-per-unit qualified rate and seven accepted units support USD 14 charge candidate. Dispatched 10 does not support USD 20. No issued document, settled payment or posted status without independent receipts. Check the fuel surcharge reference boundary against the named owner proof.

# Ownership

This file owns the lib contract for Purchases `src`. The planned target `src/lib.rs` appears in the [pinned master](../PURCHASES-DESIGN.md) at source line 380.

Exact owning design pin: [rust/crates/domains/purchases/PURCHASES-DESIGN.md:380](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/purchases/PURCHASES-DESIGN.md#L380).

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

Ordered, dispatched, received, accepted, matched and paid remain distinct. Reports refer to exact acceptance and amounts; no payment or accounting from projections. For lib, carry src data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

**File-specific invariant:** Purchases root distinguishes approved purchase record, received quantity report, and supplier bill reference without issuing money or claiming posting. Direct owner-local child contracts: `acceptance/mod.rs.md`, `accounting_integration/mod.rs.md`, `adjustments/mod.rs.md`, `advances/mod.rs.md`, `analytics/mod.rs.md`, `approvals/mod.rs.md`, `assets/mod.rs.md`, `assets_integration/mod.rs.md`, `budgeting_integration/mod.rs.md`, `cancellations/mod.rs.md`, `capture/mod.rs.md`, `cash_purchases/mod.rs.md`, `classifications/mod.rs.md`, `commodities/mod.rs.md`, `compliance/mod.rs.md`, `concurrency/mod.rs.md`, `context/mod.rs.md`, `contract_based_purchases/mod.rs.md`, `controls/mod.rs.md`, `costing_integration/mod.rs.md`, `credit_notes/mod.rs.md`, `credit_purchases/mod.rs.md`, `currency_integration/mod.rs.md`, `debit_notes/mod.rs.md`, `deposits/mod.rs.md`, `diagnostics/mod.rs.md`, `digital_purchases/mod.rs.md`, `direct_purchases/mod.rs.md`, `discounts/mod.rs.md`, `discrepancies/mod.rs.md`, `disputes/mod.rs.md`, `distributed/mod.rs.md`, `environmental_integration/mod.rs.md`, `events/mod.rs.md`, `evidence/mod.rs.md`, `expenses/mod.rs.md`, `federation/mod.rs.md`, `foundation/mod.rs.md`, `goods/mod.rs.md`, `inspections/mod.rs.md`, `instalments/mod.rs.md`, `intangible_resources/mod.rs.md`, `integration/mod.rs.md`, `intelligence/mod.rs.md`, `intercompany/mod.rs.md`, `international/mod.rs.md`, `interoperability/mod.rs.md`, `inventory_integration/mod.rs.md`, `lifecycle/mod.rs.md`, `matching/mod.rs.md`, `migration/mod.rs.md`, `mixed_settlement/mod.rs.md`, `non_monetary/mod.rs.md`, `offline/mod.rs.md`, `order_based_purchases/mod.rs.md`, `payables_integration/mod.rs.md`, `performance/mod.rs.md`, `persistence/mod.rs.md`, `policies/mod.rs.md`, `pricing/mod.rs.md`, `privacy/mod.rs.md`, `procurement_integration/mod.rs.md`, `profiles/mod.rs.md`, `projections/mod.rs.md`, `purchase_lines/mod.rs.md`, `purchase_terms/mod.rs.md`, `purchases/mod.rs.md`, `queries/mod.rs.md`, `rebates/mod.rs.md`, `receipts/mod.rs.md`, `reconciliation/mod.rs.md`, `recovery/mod.rs.md`, `recurring_purchases/mod.rs.md`, `resilience/mod.rs.md`, `retentions/mod.rs.md`, `returns/mod.rs.md`, `security/mod.rs.md`, `services/mod.rs.md`, `settlement_integration/mod.rs.md`, `supplementary_charges/mod.rs.md`, `supplier_invoices/mod.rs.md`, `suppliers/mod.rs.md`, `supporting_documents/mod.rs.md`, `synchronisation/mod.rs.md`, `taxation_integration/mod.rs.md`, `verification/mod.rs.md`, `works/mod.rs.md`.

# Integration

```text
approved supplier terms and verified purchase facts
   ↓
lib
   ↓
procurement/payables review and scoped purchase reports
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AcceptanceMissing`, `InvoiceDisputed`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `purchase_id`, `supplier_ref`, `acceptance_ref`, `item_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [P01](../PURCHASES-ACCEPTANCE-176.md#p01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** An ordinary pen order for ten has received report of six plus invoice reference for ten. Reader shows both quantities and independent unresolved difference; no payment or posting.

Original acceptance trace: `rust/crates/domains/purchases/PURCHASES-ACCEPTANCE-176.md#p01`. This is design qualification only; execution and owner acceptance remain NotRun.

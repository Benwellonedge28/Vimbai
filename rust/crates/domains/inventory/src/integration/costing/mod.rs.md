<!-- Integration costing interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped integration costing public surface, including cost_object_reference.rs, landed_cost_reference.rs, material_cost_fact.rs, production_cost_reference.rs, variance_input.rs. The pinned owner design declares `src/integration/costing/mod.rs` at line 2063.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Costing owns attribution/pure calculation providers; Accounting owns financial recognition and Ledger Services supplies durable receipts. Freeze original cost layer per movement. Differences, returned items and later impairments are append-only, not revalued by current prices. Expose these mapped children: `cost_object_reference.rs`, `landed_cost_reference.rs`, `material_cost_fact.rs`, `production_cost_reference.rs`, `variance_input.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
qualified movement, Costing basis and Accounting policy references
   ↓
Integration costing interface boundary
   ↓
valuation candidates and independent reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible integration / costing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LayerMissing`, `CurrencyMismatch`, `UnreconciledResidual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LayerId`, `OriginalMovementId`, `Amount`, `Currency`, `ExactQuantity`, `ValuationEdition`, `Residual`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A return of two units originally issued from a USD 3/unit layer restores USD 6 basis, not the current USD 4 price. The physical restoration does not itself post any journal. For integration costing, use the following isolated fixture assertion: Import the named documented public surface for cost_object_reference.rs, landed_cost_reference.rs, material_cost_fact.rs, production_cost_reference.rs, variance_input.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.

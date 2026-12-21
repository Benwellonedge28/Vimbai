<!-- Valuation methods interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped valuation methods public surface, including fifo_binding.rs, lifo_binding.rs, moving_average_binding.rs, retail_method_binding.rs, specific_identification_binding.rs, standard_cost_binding.rs, weighted_average_binding.rs. The pinned owner design declares `src/valuation/methods/mod.rs` at line 1597.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Costing owns attribution/pure calculation providers; Accounting owns financial recognition and Ledger Services supplies durable receipts. Freeze original cost layer per movement. Differences, returned items and later impairments are append-only, not revalued by current prices. Expose these mapped children: `fifo_binding.rs`, `lifo_binding.rs`, `moving_average_binding.rs`, `retail_method_binding.rs`, `specific_identification_binding.rs`, `standard_cost_binding.rs`, `weighted_average_binding.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
qualified movement, Costing basis and Accounting policy references
   ↓
Valuation methods interface boundary
   ↓
valuation candidates and independent reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible valuation / methods module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LayerMissing`, `CurrencyMismatch`, `UnreconciledResidual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LayerId`, `OriginalMovementId`, `Amount`, `Currency`, `ExactQuantity`, `ValuationEdition`, `Residual`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A return of two units originally issued from a USD 3/unit layer restores USD 6 basis, not the current USD 4 price. The physical restoration does not itself post any journal. For valuation methods, use the following isolated fixture assertion: Import the named documented public surface for fifo_binding.rs, lifo_binding.rs, moving_average_binding.rs, retail_method_binding.rs, specific_identification_binding.rs, standard_cost_binding.rs, weighted_average_binding.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.

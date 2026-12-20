<!-- Src Cost Layers Allocation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation module interfaces, including `allocation_receipt.rs`, `allocation_validation.rs`, `cost_allocation.rs`, `full_consumption.rs`, `layer_selection_binding.rs`, `partial_consumption.rs`. The pinned owner design declares `src/cost_layers/allocation/mod.rs` at line 1664.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Costing owns attribution/pure calculation providers; Accounting owns financial recognition and Ledger Services supplies durable receipts. Freeze original cost layer per movement. Differences, returned items and later impairments are append-only, not revalued by current prices. Expose these mapped children: `allocation_receipt.rs`, `allocation_validation.rs`, `cost_allocation.rs`, `full_consumption.rs`, `layer_selection_binding.rs`, `partial_consumption.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `allocation_receipt.rs`, `allocation_validation.rs`, `cost_allocation.rs`, `full_consumption.rs`, `layer_selection_binding.rs`, `partial_consumption.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified movement, Costing basis and Accounting policy references
   ↓
Src Cost Layers Allocation module boundary
   ↓
valuation candidates and independent reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible cost layers / allocation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LayerMissing`, `CurrencyMismatch`, `UnreconciledResidual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LayerId`, `OriginalMovementId`, `Amount`, `Currency`, `ExactQuantity`, `ValuationEdition`, `Residual`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A return of two units originally issued from a USD 3/unit layer restores USD 6 basis, not the current USD 4 price. The physical restoration does not itself post any journal. In a synthetic composition fixture, import each previously qualified child (`allocation_receipt.rs`, `allocation_validation.rs`, `cost_allocation.rs`, `full_consumption.rs`, `layer_selection_binding.rs`, `partial_consumption.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

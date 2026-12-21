<!-- Src Landed Cost composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `acquisition_reference.rs`, `attributable_cost_reference.rs`, `landed_cost_context.rs`, `shipment_reference.rs`. The pinned owner design declares `src/landed_cost/mod.rs` at line 1736.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Costing owns attribution/pure calculation providers; Accounting owns financial recognition and Ledger Services supplies durable receipts. Freeze original cost layer per movement. Differences, returned items and later impairments are append-only, not revalued by current prices. Expose these mapped children: `acquisition_reference.rs`, `allocation/`, `attributable_cost_reference.rs`, `components/`, `landed_cost_context.rs`, `reconciliation/`, `shipment_reference.rs`. Module load is inert and cannot alter stock, offer or approval. Preserve child authority for `acquisition_reference.rs`, `attributable_cost_reference.rs`, `landed_cost_context.rs`, `shipment_reference.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
qualified movement, Costing basis and Accounting policy references
   ↓
Src Landed Cost composition contract
   ↓
valuation candidates and independent reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible landed cost module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LayerMissing`, `CurrencyMismatch`, `UnreconciledResidual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LayerId`, `OriginalMovementId`, `Amount`, `Currency`, `ExactQuantity`, `ValuationEdition`, `Residual`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A return of two units originally issued from a USD 3/unit layer restores USD 6 basis, not the current USD 4 price. The physical restoration does not itself post any journal. Independently exercise the boundary with `acquisition_reference.rs`, `attributable_cost_reference.rs`, `landed_cost_context.rs`, `shipment_reference.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.

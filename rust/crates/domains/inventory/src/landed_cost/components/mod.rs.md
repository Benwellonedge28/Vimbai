<!-- Src Landed Cost Components composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src landed cost components module surface and declared child composition, including `customs_duty_reference.rs`, `freight_cost_reference.rs`, `handling_cost_reference.rs`, `insurance_cost_reference.rs`, `nonrecoverable_tax_reference.rs`, `purchase_cost_reference.rs`. The pinned owner design declares `src/landed_cost/components/mod.rs` at line 1743.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Costing owns attribution/pure calculation providers; Accounting owns financial recognition and Ledger Services supplies durable receipts. Freeze original cost layer per movement. Differences, returned items and later impairments are append-only, not revalued by current prices. Expose these mapped children: `customs_duty_reference.rs`, `freight_cost_reference.rs`, `handling_cost_reference.rs`, `insurance_cost_reference.rs`, `nonrecoverable_tax_reference.rs`, `purchase_cost_reference.rs`. Module load is inert and cannot alter stock, offer or approval. Keep the previously verified interfaces `customs_duty_reference.rs`, `freight_cost_reference.rs`, `handling_cost_reference.rs`, `insurance_cost_reference.rs`, `nonrecoverable_tax_reference.rs`, `purchase_cost_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified movement, Costing basis and Accounting policy references
   ↓
Src Landed Cost Components composition boundary
   ↓
valuation candidates and independent reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible landed cost / components module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LayerMissing`, `CurrencyMismatch`, `UnreconciledResidual`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LayerId`, `OriginalMovementId`, `Amount`, `Currency`, `ExactQuantity`, `ValuationEdition`, `Residual`, `PostingReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A return of two units originally issued from a USD 3/unit layer restores USD 6 basis, not the current USD 4 price. The physical restoration does not itself post any journal. Exercise the composition with the verified neighboring interfaces `customs_duty_reference.rs`, `freight_cost_reference.rs`, `handling_cost_reference.rs`, `insurance_cost_reference.rs`, `nonrecoverable_tax_reference.rs`, `purchase_cost_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

# Ownership

This file owns the disposal module surface contract for Assets `disposal`. The planned target `src/disposal/mod.rs` appears in the [pinned master](../../ASSETS-DESIGN.md) at source line 587.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

# Invariants

Physical transfer, maintenance status, sale, verified proceeds and derecognition are independently evidenced. Inventory ownership remains separate. Expose the mapped local interfaces: `derecognition.rs`, `destruction.rs`, `disposal_costs.rs`, `donation.rs`, `exchange.rs`, `gain_loss.rs`, `held_for_sale/`, `partial_disposal.rs`, `sale.rs`, `scrapping.rs`. Importing the module commits nothing and changes no authority.

The facade preserves retirement observation, proposed disposal classification, recorded costs, independently confirmed proceeds, and the separate Accounting derecognition status as distinct qualified results.

# Integration

```text
authorized physical action and owner handoff evidence
   ↓
disposal module surface
   ↓
asset status and disposition reconciliation
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible disposal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PhysicalEventUnverified`, `ExitUnqualified`, `ProceedsUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `estate_ref`, `physical_event_ref`, `settlement_ref`, `disposal_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An owned asset is retired and listed at USD300 with a USD20 disposal cost estimate but no receipt or Accounting recognition; facade returns retired with outstanding confirmation and does not report a USD280 realized gain or post anything.

Apply [A03](../../ASSETS-ACCEPTANCE-171.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

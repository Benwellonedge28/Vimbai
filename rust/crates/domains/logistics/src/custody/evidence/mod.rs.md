# Ownership

This file owns the custody / evidence module surface contract for Logistics `custody/evidence`. The planned target `src/custody/evidence/mod.rs` appears in the [pinned master](../../../LOGISTICS-DESIGN.md) at pinned source line 1485.

# Does not own

This file does not own Transport execution, Inventory stock, carrier actions, physical handling/control, Accounting recognition, ledger posting, settlement or official clearance decisions.

# Invariants

Differentiate packed, dispatched, physically arrived, custody accepted, inspected and independently accepted inventory. Count only qualified leg/handling-unit transitions. These are record contracts, not loading, routing or vehicle instructions. Expose the mapped child interfaces: `condition_evidence.rs`, `quantity_evidence.rs`, `seal_evidence.rs`, `signature_reference.rs`, `timestamp_evidence.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

Prove custody separately for exact leg, cargo and handoff revision.

# Integration

```text
scoped authorized handover and movement observations
   ↓
custody / evidence module surface
   ↓
qualification of custody and Logistics completion
```

Preserve original scoped source and exact evidence; approved award, dispatched quantity, accepted receipt and durable accounting/financial evidence are distinct.

# Scalability

No semantic limit is imposed on eligible custody / evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CustodyGap`, `AcceptanceMissing`, `QuantityConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ConsignmentId`, `LegId`, `UnitRef`, `ExactQuantity`, `Unit`, `FromCustodian`, `ToCustodian`, `ObservedAt`, `AcceptanceReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Ten uploaded handoff observations and eight matching accepted handoffs yield eight verified; two remain pending even with identical visible descriptions.

Original acceptance context: Apply [M](../../../LOGISTICS-ACCEPTANCE-161.md#m) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

# Ownership

This file owns the affected serial contract for Inventory `recalls`. The planned target `src/recalls/affected_serial.rs` appears in the [pinned master](../../INVENTORY-DESIGN.md) at source line 1200.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. Qualify affected serial using original lot/serial and recorded source decision. This is administrative evidence only, not safety certification or physical controls; unavailable evidence cannot clear a hold.

# Integration

```text
recorded inspection, ownership and lot/serial evidence
   ↓
affected serial
   ↓
authorized quality status and traceability
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible affected serial work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../INVENTORY-ACCEPTANCE-160.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L1200) declares this planned module, not an active implementation. Extend [F](../../INVENTORY-ACCEPTANCE-160.md#f) using isolated synthetic fixtures only.

Serial S1 under affected lot and S2 under unrelated lot remain separately scoped. Only S1 is in this hold and shipment text never releases it.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.

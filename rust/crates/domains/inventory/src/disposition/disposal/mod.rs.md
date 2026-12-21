# Ownership

This file owns the disposition / disposal module surface contract for Inventory `disposition/disposal`. The planned target `src/disposition/disposal/mod.rs` appears in the [pinned master](../../../INVENTORY-DESIGN.md) at pinned source line 1476.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. Expose these mapped children: `destruction_evidence.rs`, `disposal_confirmation.rs`, `disposal_execution.rs`, `disposal_plan.rs`. Module load is inert and cannot alter stock, offer or approval.

Approval of disposal, accepted stock removal, and posting are independently evidenced.

# Integration

```text
recorded inspection, ownership and lot/serial evidence
   ↓
disposition / disposal module surface
   ↓
authorized quality status and traceability
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible disposition / disposal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Approve removal of three damaged folders, accept two out, and replay. Two remain accepted, one pending, and no posting is recorded without owner evidence.

Original acceptance context: Apply [F](../../../INVENTORY-ACCEPTANCE-160.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

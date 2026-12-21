# Ownership

This file owns the segregation requirement contract for Inventory `storage_constraints/regulated_stock`. The planned target `src/storage_constraints/regulated_stock/segregation_requirement.rs` appears in the [pinned master](../../../INVENTORY-DESIGN.md) at source line 2306.

Exact owning design pin: [rust/crates/domains/inventory/INVENTORY-DESIGN.md:2306](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L2306).

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Administrative status does not certify safety, prescribe handling or control physical equipment. Unqualified, expired, recalled or quarantined items cannot become eligible on receipt or retry. Preserve lot lineage, authorized release and verified disposition separately; record only approved commodity-policy references. Carry segregation requirement as an explicit typed record of the storage constraints / regulated stock boundary, retaining its evidence status and original subject.

**File-specific invariant:** External storage-review requirement document metadata remains opaque, exact to record edition; no physical arrangement, compatibility or classification guidance is provided.

# Integration

```text
recorded inspection, ownership and lot/serial evidence
   ↓
segregation requirement
   ↓
authorized quality status and traceability
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible segregation requirement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HoldActive`, `LineageIncomplete`, `DispositionUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LotId`, `SerialId`, `InspectionRef`, `ConstraintProfile`, `RecordedAt`, `DispositionRef`, `QualityStatus`, `TraceEdge`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [F](../../../INVENTORY-ACCEPTANCE-160.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** A stock paperwork reference S@1 is reviewed, S@2 is pending. Reader returns metadata and independent status only and refuses storage-procedure fields.

Original acceptance trace: `rust/crates/domains/inventory/INVENTORY-ACCEPTANCE-160.md#f`. This is design qualification only; execution and owner acceptance remain NotRun.

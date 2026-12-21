# Ownership

This file owns the adjustment authorisation contract for Inventory `security/authorisation`. The planned target `src/security/authorisation/adjustment_authorisation.rs` appears in the [pinned master](../../../INVENTORY-DESIGN.md) at source line 2762.

Exact owning design pin: [rust/crates/domains/inventory/INVENTORY-DESIGN.md:2762](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L2762).

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Check current disclosure scope before reading or exporting; preserve origins and exact quantities across migration. An optimization or forecast is inert. Partial traversal is not complete, and equal totals cannot certify incorrect location, owner or lot mapping. For adjustment authorisation, reconcile exact original references and amounts by cutoff; mismatched linkage or unexplained residual remains independently visible.

**File-specific invariant:** Retain externally issued ordinary stationery count-correction review reference and exact lot/edition separately from actual movement receipt; the reader cannot approve stock change.

# Integration

```text
authorized stock snapshots and original evidence
   ↓
adjustment authorisation
   ↓
qualified read, simulation or controlled migration
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible adjustment authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `CoverageIncomplete`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SnapshotId`, `Scope`, `Cursor`, `PolicyRevision`, `SourceRef`, `MappingEdition`, `EvidenceCoverage`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [K](../../../INVENTORY-ACCEPTANCE-160.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture count report expected 10 and observed 8 at original cut, correction note -2 pending independent review. Reader reports difference and no adjusted stock result.

Original acceptance trace: `rust/crates/domains/inventory/INVENTORY-ACCEPTANCE-160.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.

# Ownership

This file owns the stock movement authorisation contract for Inventory `security/authorisation`. The planned target `src/security/authorisation/stock_movement_authorisation.rs` appears in the [pinned master](../../../INVENTORY-DESIGN.md) at source line 2760.

Exact owning design pin: [rust/crates/domains/inventory/INVENTORY-DESIGN.md:2760](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L2760).

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Check current disclosure scope before reading or exporting; preserve origins and exact quantities across migration. An optimization or forecast is inert. Partial traversal is not complete, and equal totals cannot certify incorrect location, owner or lot mapping. For stock movement authorisation, bind current stock or source scope, exact quantity and owner evidence. Requested, observed, accepted and posted effects remain independent.

**File-specific invariant:** A stationery stock movement administrative review-document reference and independent source/destination receipt references remain separate from physical transfer.

# Integration

```text
authorized stock snapshots and original evidence
   ↓
stock movement authorisation
   ↓
qualified read, simulation or controlled migration
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible stock movement authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Transfer report T lists 10 packages and independently supplied origin release receipt, destination receipt pending. Reader records origin evidence and unresolved destination, no stock action.

Original acceptance trace: `rust/crates/domains/inventory/INVENTORY-ACCEPTANCE-160.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.

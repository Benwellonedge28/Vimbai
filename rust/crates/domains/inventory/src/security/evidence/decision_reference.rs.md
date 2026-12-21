# Ownership

This file owns the decision reference contract for Inventory `security/evidence`. The planned target `src/security/evidence/decision_reference.rs` appears in the [pinned master](../../../INVENTORY-DESIGN.md) at source line 2779.

Exact owning design pin: [rust/crates/domains/inventory/INVENTORY-DESIGN.md:2779](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/inventory/INVENTORY-DESIGN.md#L2779).

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Check current disclosure scope before reading or exporting; preserve origins and exact quantities across migration. An optimization or forecast is inert. Partial traversal is not complete, and equal totals cannot certify incorrect location, owner or lot mapping. Link qualified decision reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

**File-specific invariant:** A separately issued ordinary stock report review-result document reference is bound to original lot and edition, not an actionable permission or commitment.

# Integration

```text
authorized stock snapshots and original evidence
   ↓
decision reference
   ↓
qualified read, simulation or controlled migration
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible decision reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Report L@1 has review D1, L@2 amended and no matching review. Reader retains D1 historically, L@2 pending.

Original acceptance trace: `rust/crates/domains/inventory/INVENTORY-ACCEPTANCE-160.md#k`. This is design qualification only; execution and owner acceptance remain NotRun.

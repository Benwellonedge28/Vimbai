# Ownership

This file owns the ownership epoch contract for Inventory `distributed/coordination`. The planned target `src/distributed/coordination/ownership_epoch.rs` appears in the [pinned master](../../../INVENTORY-DESIGN.md) at pinned source line 2983.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Integrate scoped revision and durable inventory receipt. Unknown outcomes resolve by original operation and unchanged payload. Offline or restored snapshots remain provisional until current writer authority, evidence and expected revisions qualify. Use bounded native concurrency and explicit backlog status. Carry ownership epoch as an explicit typed record of the distributed / coordination boundary, retaining its evidence status and original subject.

Delayed prior-epoch changes cannot overwrite current-epoch accepted stock quantities.

# Integration

```text
original scoped stock operation and durable source evidence
   ↓
ownership epoch
   ↓
recoverable stock state and checkpoint
```

Preserve original scoped source and exact evidence; catalogue definitions, accepted stock movement, independently verified valuation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible ownership epoch work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OwnerCommitReceipt`, `MovementSequence`, `Watermark`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Accept warehouse revision 5 in epoch 3, advance to 4, and receive epoch-3 revision 6. Preserve epoch-4 stock and report staleness.

Original acceptance context: Apply [J](../../../INVENTORY-ACCEPTANCE-160.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

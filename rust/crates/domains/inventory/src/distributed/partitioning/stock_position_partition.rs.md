<!-- Inventory stock position partition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the stock position partition contract for Inventory `distributed/partitioning`. The planned target `src/distributed/partitioning/stock_position_partition.rs` appears in the pinned master at source line 2978.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Integrate scoped revision and durable inventory receipt. Unknown outcomes resolve by original operation and unchanged payload. Offline or restored snapshots remain provisional until current writer authority, evidence and expected revisions qualify. Use bounded native concurrency and explicit backlog status. Carry stock position partition as an explicit typed record of the distributed / partitioning boundary, retaining its evidence status and original subject.

# Integration

~~~text
original scoped stock operation and durable source evidence
   ↓
Inventory stock position partition contract
   ↓
recoverable stock state and checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible stock position partition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OwnerCommitReceipt`, `MovementSequence`, `Watermark`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Inventory movement commits, reply is lost, and the client retries. Lookup yields one immutable movement and one exact quantity effect; changed payload conflicts instead of applying again. Verify the stock position partition result tracks its own scoped evidence; an unavailable owner result stays unresolved.

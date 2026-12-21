<!-- Inventory federated inventory reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the federated inventory reference contract for Inventory `federation`. The planned target `src/federation/federated_inventory_reference.rs` appears in the pinned master at source line 3009.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Integrate scoped revision and durable inventory receipt. Unknown outcomes resolve by original operation and unchanged payload. Offline or restored snapshots remain provisional until current writer authority, evidence and expected revisions qualify. Use bounded native concurrency and explicit backlog status. Link qualified federated inventory reference to stable source, version, scope and typed status; presence of a reference does not itself establish completed operation.

# Integration

~~~text
original scoped stock operation and durable source evidence
   ↓
Inventory federated inventory reference contract
   ↓
recoverable stock state and checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible federated inventory reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OwnerCommitReceipt`, `MovementSequence`, `Watermark`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Inventory movement commits, reply is lost, and the client retries. Lookup yields one immutable movement and one exact quantity effect; changed payload conflicts instead of applying again. Verify the federated inventory reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.

<!-- Src Idempotency interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_operation.rs`, `idempotency_verification.rs`, `operation_receipt_binding.rs`, `replay_validation.rs`, `request_fingerprint_binding.rs`. The pinned owner design declares `src/idempotency/mod.rs` at line 2876.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Integrate scoped revision and durable inventory receipt. Unknown outcomes resolve by original operation and unchanged payload. Offline or restored snapshots remain provisional until current writer authority, evidence and expected revisions qualify. Use bounded native concurrency and explicit backlog status. Expose these mapped children: `conflicting_request.rs`, `duplicate_operation.rs`, `idempotency_verification.rs`, `operation_identity.rs`, `operation_receipt_binding.rs`, `replay_validation.rs`, `request_fingerprint_binding.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `duplicate_operation.rs`, `idempotency_verification.rs`, `operation_receipt_binding.rs`, `replay_validation.rs`, `request_fingerprint_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped stock operation and durable source evidence
   ↓
Src Idempotency interface composition
   ↓
recoverable stock state and checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible idempotency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OwnerCommitReceipt`, `MovementSequence`, `Watermark`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Inventory movement commits, reply is lost, and the client retries. Lookup yields one immutable movement and one exact quantity effect; changed payload conflicts instead of applying again. For this module, compare closure over `duplicate_operation.rs`, `idempotency_verification.rs`, `operation_receipt_binding.rs`, `replay_validation.rs`, `request_fingerprint_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

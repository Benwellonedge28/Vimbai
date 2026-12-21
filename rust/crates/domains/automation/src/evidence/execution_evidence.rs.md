<!-- Execution Evidence scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution evidence contract for Automation `evidence`. The pinned owner design declares `src/evidence/execution_evidence.rs` at line 1980.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. For execution evidence, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

# Integration

~~~text
original scoped request and independent durable outcomes
   ↓
Execution Evidence scoped contract
   ↓
bounded automation recovery and evidence
~~~

# Scalability

No semantic limit is imposed on eligible execution evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After committing a synthetic local effect, lose the reply. Reconcile original ID, then record outcome without repeating. Stale writer/fence cannot do work after replacement. File-specific observation to verify: For execution evidence, accept only an owned approved business capability with typed input. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.

<!-- Automation external capability reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the external capability reference contract for Automation `federation`. The planned target `src/federation/external_capability_reference.rs` appears in the pinned master at source line 2512.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. For external capability reference, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

# Integration

~~~text
original scoped request and independent durable outcomes
   ↓
Automation external capability reference contract
   ↓
bounded automation recovery and evidence
~~~

# Scalability

No semantic limit is imposed on eligible external capability reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** After committing a synthetic local effect, lose the reply. Reconcile original ID, then record outcome without repeating. Stale writer/fence cannot do work after replacement. Verify the external capability reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.

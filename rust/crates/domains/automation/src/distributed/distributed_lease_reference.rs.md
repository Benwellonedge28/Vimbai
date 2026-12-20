<!-- Distributed / distributed lease reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed lease reference contract for Automation `distributed`. The planned target `src/distributed/distributed_lease_reference.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2490.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No protected effect is executed here.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Record exact meaning and original owner of distributed lease reference; plans, delivery acknowledgments and durable owner results are not interchangeable. This is inert administrative evidence or status only. No action runs, no work is enqueued, and no protected outcome is inferred.

# Integration

~~~text
original scoped request and independent durable outcomes
   ↓
Distributed / distributed lease reference
   ↓
bounded automation recovery and evidence
~~~

# Scalability

No semantic limit is imposed on eligible distributed lease reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/distributed/distributed_lease_reference.rs, use an isolated fixture for this contract: Record exact meaning and original owner of distributed lease reference; plans, delivery acknowledgments and durable owner results are not interchangeable. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

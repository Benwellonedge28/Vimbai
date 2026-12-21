# Ownership

This file owns the retry exhaustion contract for Automation `retries`. The planned target `src/retries/retry_exhaustion.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 1613.

Exact repository placement verified against [pinned master](../../AUTOMATION-DESIGN.md) line 1613 for `rust/crates/domains/automation/src/retries/retry_exhaustion.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Resolve retry exhaustion using original scoped identity and durable owner evidence. Stopping a task does not erase effects; do not repeat or undo uncertain actions.

Reconciliation rule: Exhaustion record reports declared policy edition and observed terminal retry label, independently of original owner effect. Only an inert planned record is specified; it does not initiate any operation or migrate active source.

# Integration

```text
original scoped request and independent durable outcomes
   ↓
retry exhaustion
   ↓
bounded automation recovery and evidence
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible retry exhaustion work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): R1 has retry-exhausted label while owner outcome absent; report exhaustion without inferring business failure or replacement.

Case trace: [p](../../AUTOMATION-ACCEPTANCE-163.md#p).

Apply [P](../../AUTOMATION-ACCEPTANCE-163.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

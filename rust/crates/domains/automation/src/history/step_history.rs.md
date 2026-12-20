<!-- History / step history; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped step history administrative record or status rule. Carry step history as an explicit history record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No external action execution is within this companion.

# Invariants

Commit owned outcome and idempotency state where qualified. Cancellation/timeout is not success or abort. Recover unknown outcome by original ID before repeating or proposing corrective review. Native structured concurrency is bounded and offline scope provisional. Carry step history as an explicit history record within approved scope, keeping planned, acknowledged and independently applied states separate. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
original scoped request and independent durable outcomes
   ↓
History / step history
   ↓
Authorized internal review or read-only status consumer; source context: bounded automation recovery and evidence
~~~

# Scalability

No semantic limit is imposed on eligible step history work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `OriginalPayloadConflict`, `ResumeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `Fence`, `ExpectedRevision`, `SourceSequence`, `ImmutablePayload`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Carry step history as an explicit history record within approved scope, keeping planned, acknowledged and independently applied states separate. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.

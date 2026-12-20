<!-- Statistics / category distribution; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped category distribution administrative record or status rule. Carry category distribution with the exact qualified statistics record.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. Reading or changing local metadata is not permission to send, deliver, publish, or contact a provider.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Carry category distribution with the exact qualified statistics record. Do not infer another scope, source revision or owner outcome. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
qualified event owners and current fenced delivery workers
   ↓
Statistics / category distribution
   ↓
Authorized internal review or read-only status consumer; source context: bounded notice generation and independent operational views
~~~

# Scalability

No semantic limit is imposed on eligible category distribution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Carry category distribution with the exact qualified statistics record. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.

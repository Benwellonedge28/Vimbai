<!-- Federation / federated recipient reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the federated recipient reference contract for Notifications `federation`. The planned target `src/federation/federated_recipient_reference.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2359.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Use bounded native concurrency with qualified worker fence and per-scope budgets. Deduplicate inputs by original source identity. Metrics report attempted, accepted and independently delivered separately; simulation is inert and does not enqueue actual delivery. Keep federated recipient reference pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
qualified event owners and current fenced delivery workers
   ↓
Federation / federated recipient reference
   ↓
bounded notice generation and independent operational views
~~~

# Scalability

No semantic limit is imposed on eligible federated recipient reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleFence`, `BudgetExceeded`, `OutcomeUnknown`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `MessageId`, `Scope`, `Fence`, `OwnerSequence`, `StageReceipt`, `MetricsBasis`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/federation/federated_recipient_reference.rs, use an isolated fixture for this contract: Keep federated recipient reference pinned to authorized edition, recipient scope and original operation. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.

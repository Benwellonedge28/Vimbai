<!-- Connection budget; planned design only, no implementation claimed. -->

# Ownership

This file owns the connection budget contract for Runtime `networking`. Planned Rust target `src/networking/connection_budget.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 771. This contract does not claim the target is already implemented. The pinned owner design declares `src/networking/connection_budget.rs` at line 917.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Configured connection budget is accounted per scoped workload; restart or exhaustion cannot erase confirmed evidence. Apply approved scoped limits and release owned handles once. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved Runtime owned transport providers
   ↓
Connection budget
   ↓
Connectivity metadata
~~~

# Scalability

No semantic limit is imposed on eligible networking work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved profile, measured cutoff and original owned workload ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Limit observation rates/resources and redact protected details; no unapproved weakening of control under load.

# Errors

Use typed UnsafeConfig / CoverageMissing / DependencyNotReady / BudgetExceeded outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `connection_ref`, `transport_rev`, `health`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Archived integration scenario: Measurements versus readiness (NotRun). Simulate an owned workload with latency within target but missing durable provider. Health remains not ready for that capability; report proven timing and operational readiness separately. An adaptive tuning trial may change only explicitly authorized reversible control. With unsupported config retain last approved safe edition. Isolated module check: Demand two inert connection slots under one configured limit; observe one explicit queued/refused and preserve prior immutable result from another scope.

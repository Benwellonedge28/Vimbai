<!-- Runtime contention contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the contention contract for Runtime `performance/profiling`. Planned Rust target `src/performance/profiling/contention.rs`. See pinned design at source line 600. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no external dispatch, authorization, device or network action, or financial effect.

# Invariants

Measure wait/resource scopes without exposing private work generation. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Authorized scoped profiler observations
   ↓
Runtime contention contract
   ↓
Runtime resource diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible performance/profiling work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved profile, measured cutoff and original owned workload ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Limit observation rates/resources and redact protected details; no unapproved weakening of control under load.

# Errors

Use typed UnsafeConfig / CoverageMissing / DependencyNotReady / BudgetExceeded outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `measure`, `period`, `edition`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Measurements versus readiness (NotRun).** Simulate an owned workload with latency within target but missing durable provider. Health remains not ready for that capability; report proven timing and operational readiness separately. An adaptive tuning trial may change only explicitly authorized reversible control. With unsupported config retain last approved safe edition. Verify the contention result tracks its own scoped evidence; an unavailable owner result stays unresolved.

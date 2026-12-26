<!-- Runtime allocation reduction contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the allocation reduction contract for Runtime `performance/optimisation`. Planned Rust target `src/performance/optimisation/allocation_reduction.rs`. See pinned design at source line 605. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no external dispatch, authorization, device or network action, or financial effect.

# Invariants

Measure allocation changes under same workload and invariants. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved benchmarks and workload semantics
   ↓
Runtime allocation reduction contract
   ↓
Runtime resource tuning
~~~

# Scalability

No semantic limit is imposed on eligible performance/optimisation work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved profile, measured cutoff and original owned workload ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Limit observation rates/resources and redact protected details; no unapproved weakening of control under load.

# Errors

Use typed UnsafeConfig / CoverageMissing / DependencyNotReady / BudgetExceeded outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `profile_rev`, `scope`, `baseline`, `measurement`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Measurements versus readiness (NotRun).** Simulate an owned workload with latency within target but missing durable provider. Health remains not ready for that capability; report proven timing and operational readiness separately. An adaptive tuning trial may change only explicitly authorized reversible control. With unsupported config retain last approved safe edition. Verify the allocation reduction result tracks its own scoped evidence; an unavailable owner result stays unresolved.

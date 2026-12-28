<!-- Runtime predictive maintenance contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the predictive maintenance contract for Runtime `adaptation`. Planned Rust target `src/adaptation/predictive_maintenance.rs`. See pinned design at source line 630. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only; no external dispatch, authorization, device or network action, or financial effect.

# Invariants

Use owned runtime health to recommend authorized maintenance, not physical controls. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Approved performance inputs and resource policy
   ↓
Runtime predictive maintenance contract
   ↓
Bounded Runtime tuning
~~~

# Scalability

No semantic limit is imposed on eligible adaptation work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved profile, measured cutoff and original owned workload ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Limit observation rates/resources and redact protected details; no unapproved weakening of control under load.

# Errors

Use typed UnsafeConfig / CoverageMissing / DependencyNotReady / BudgetExceeded outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `workload_ref`, `policy_rev`, `measurement`, `decision`, `qualification`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** **Measurements versus readiness (NotRun).** Simulate an owned workload with latency within target but missing durable provider. Health remains not ready for that capability; report proven timing and operational readiness separately. An adaptive tuning trial may change only explicitly authorized reversible control. With unsupported config retain last approved safe edition. Verify the predictive maintenance result tracks its own scoped evidence; an unavailable owner result stays unresolved.

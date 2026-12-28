<!-- Src Observability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `correlation.rs`, `exporters.rs`, `logging.rs`, `metrics.rs`, `redaction_binding.rs`, `tracing.rs`. The pinned owner design declares `src/observability/mod.rs` at line 1316.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts: `correlation`, `exporters`, `logging`, `metrics`, `redaction_binding`, `tracing`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect. Verify the declared composition of these previously qualified child contracts: `correlation.rs`, `exporters.rs`, `logging.rs`, `metrics.rs`, `redaction_binding.rs`, `tracing.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized Runtime execution records
   ↓
Src Observability interface composition
   ↓
Constrained telemetry
~~~

# Scalability

No semantic limit is imposed on eligible observability work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by approved profile, measured cutoff and original owned workload ID. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Limit observation rates/resources and redact protected details; no unapproved weakening of control under load.

# Errors

Use typed UnsafeConfig / CoverageMissing / DependencyNotReady / BudgetExceeded outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scope`, `operation_id`, `metric_ref`, `trace_ref`, `policy`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Measurements versus readiness (NotRun). Simulate an owned workload with latency within target but missing durable provider. Health remains not ready for that capability; report proven timing and operational readiness separately. An adaptive tuning trial may change only explicitly authorized reversible control. With unsupported config retain last approved safe edition. For this module, compare closure over `correlation.rs`, `exporters.rs`, `logging.rs`, `metrics.rs`, `redaction_binding.rs`, `tracing.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

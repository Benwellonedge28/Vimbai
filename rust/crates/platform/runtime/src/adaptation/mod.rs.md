# Ownership

This file owns the adaptation module surface contract for Runtime `adaptation`. Planned Rust target `src/adaptation/mod.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 724. This contract does not claim the target is already implemented.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Compose these declared local contracts: `anomaly_detection`, `bottleneck_detection`, `capacity_estimation`, `capacity_forecasting`, `controller`, `explanation`, `feedback_loop`, `policy_selection`, `predictive_maintenance`, `safeguards`, `self_tuning`, `stability_control`, `throttling`, `workload_characterisation`. Module initialization must never be treated as authorization or successful domain execution. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

```text
Approved performance inputs and resource policy
   ↓
adaptation module surface
   ↓
Bounded Runtime tuning
```

Enter only through verified scopes. Persist durable intent and resolve approved owner outcomes by original identity; never infer success from message delivery.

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

Apply [D147-F](../../RUNTIME-ACCEPTANCE-147.md#d147-f) (NotRun). Show source coverage and separate performance data from independently verified readiness. Exercise the stated invariant and assert exact original operation behavior.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L724) declares this planned module, not an active implementation. Extend [D147-F](../../RUNTIME-ACCEPTANCE-147.md#d147-f) using isolated synthetic fixtures only.

With a qualified reversible CPU allocation trial and unavailable durable provider, ramp the proposed allocation within its approved envelope, then stop and restore original on failure. Keep readiness false and do not change work outcomes or saved configuration merely because latency improved.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.

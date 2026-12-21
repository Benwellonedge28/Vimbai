<!-- Deployment simulation; planned design only, no implementation claimed. -->

# Ownership

This file owns the deployment simulation contract for Runtime `simulation`. The pinned owner design declares `src/simulation/deployment_simulation.rs` at line 1271.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

A local simulation represents declared virtual dependencies and cannot mark any real runtime ready. Use owned inert substitutes and verify specified lifecycle only. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Owned isolated synthetic hosts and runtime fixtures
   ↓
Deployment simulation
   ↓
Reproducible runtime simulation
~~~

# Scalability

No semantic limit is imposed on eligible simulation work. Apply policy-controlled admission, resource tokens and explicit continuation/backpressure instead of hidden caps or lost work.

# Determinism

Pin configuration, scopes, owner versions and applicable source clocks. Order by qualified policy edition and durable original operation identity. Timing and retries cannot reinterpret an already recorded outcome.

# Resource safety

Use safe Rust. Release handles after cooperative drain, preserve uncertain work and apply approved reversible recovery only.

# Errors

Use typed CompatibilityBlocked / RestoreUnverified / CancellationPending / OutcomeUnknown outcomes. Do not turn denial, timeout, cancellation or uncertainty into success; preserve durable prior state.

# Serialization

Version the boundary fields `scenario_ref`, `seed`, `virtual_clock`, `scope`, `status`. Use exact stable IDs, explicit clock/time units and typed scope. Store references and statuses, never serialized secrets.

# Testing

**Proposed; NotRun.** Archived integration scenario: **Resilience, restart and upgrade (NotRun).** Enqueue a scoped operation, interrupt just before and just after owner persistence respectively. Use original intent to distinguish absent, committed and unknown; no duplicate owner effect or retry of altered intent. An approved upgrade that lacks compatible storage schema must block before activation. Queue loss causes explicit coverage failure. Isolated module check: Simulate an omitted worker with a ready virtual store; report blocked workload and do not publish production readiness.

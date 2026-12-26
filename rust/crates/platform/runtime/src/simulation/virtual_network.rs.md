<!-- Virtual network; planned design only, no implementation claimed. -->

# Ownership

This file owns the virtual network contract for Runtime `simulation`. Planned Rust target `src/simulation/virtual_network.rs`. See pinned [design](../../RUNTIME-DESIGN.md) at source line 1268. This contract does not claim the target is already implemented. The pinned owner design declares `src/simulation/virtual_network.rs` at line 1268.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Virtual network observations support local deterministic delivery scenarios and imply no reachability or authority outside the simulation. Simulate latency or partition for owned inert peers; no exploitation. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Owned isolated synthetic hosts and runtime fixtures
   ↓
Virtual network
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

**Proposed; NotRun.** Archived integration scenario: Resilience, restart and upgrade (NotRun). Enqueue a scoped operation, interrupt just before and just after owner persistence respectively. Use original intent to distinguish absent, committed and unknown; no duplicate owner effect or retry of altered intent. An approved upgrade that lacks compatible storage schema must block before activation. Queue loss causes explicit coverage failure. Isolated module check: Simulate two isolated peer links; pause one and continue second. Observe two separately qualified local transport outcomes while production status unspecified.

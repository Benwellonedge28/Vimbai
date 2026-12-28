<!-- Virtual resources; planned design only, no implementation claimed. -->

# Ownership

This file owns the virtual resources contract for Runtime `simulation`. The pinned owner design declares `src/simulation/virtual_resources.rs` at line 1266.

# Does not own

This file does not own Security or Access Control policy, tenant membership, Offline Sync protocol, storage engines, financial recognition, Ledger posting or money movement. Runtime acts through approved structured owned workload and provider interfaces only.

# Invariants

Resource simulation reports explicit budget use and complete versus partial results per fixture. Simulate qualified capacity without touching production allocation. Preserve authorized scope, expected revision, original operation ID and independent owner receipts. A local acknowledgement, shutdown or process exit never proves a domain effect.

# Integration

~~~text
Owned isolated synthetic hosts and runtime fixtures
   ↓
Virtual resources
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

**Proposed; NotRun.** Archived integration scenario: **Resilience, restart and upgrade (NotRun).** Enqueue a scoped operation, interrupt just before and just after owner persistence respectively. Use original intent to distinguish absent, committed and unknown; no duplicate owner effect or retry of altered intent. An approved upgrade that lacks compatible storage schema must block before activation. Queue loss causes explicit coverage failure. Isolated module check: Virtual worker P exhausts its synthetic byte allowance before the last item; return partial with observed prefix and cursor while another isolated fixture proceeds.

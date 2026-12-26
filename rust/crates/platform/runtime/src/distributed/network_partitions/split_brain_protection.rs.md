# Ownership

This file owns the network partitions → split brain protection boundary within Runtime distributed. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact owning design pin: [rust/crates/platform/runtime/RUNTIME-DESIGN.md:1040](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/runtime/RUNTIME-DESIGN.md#L1040).

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Reject protected writes without conditional epoch check at effect owner; two clock-valid leases do not prove exclusive authority.

**File-specific invariant:** A split-brain evidence report preserves current verified epoch and separately supplied old-holder outcome. Stale/unknown epoch context cannot qualify new writes.

# Integration

```text
Pinned topology, scoped workload and coordinator evidence
   ↓
Runtime distributed/network_partitions/split_brain_protection
   ↓
Remote executor, effect owner and recovery observer
```

# Scalability

No semantic limit is imposed on nodes or recoverable partitions. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use committed epochs and stable ordering within partitions; network reachability alone is nondeterministic. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the distributed error vocabulary as applicable: NotLeader, EpochFenced, CoordinatorUnavailable, ReconciliationPending. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: node, scope, committed topology/epoch, operation and attempt identifiers, and authority evidence. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

IC88-08: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

**File-specific proposed acceptance (NotRun):** Toy records E11 stale and E12 qualified owner observation, report E11 nonqualified and no write effect; no real cluster action or exploit.

Original acceptance trace: `IC88-08`. This is design qualification only; execution and owner acceptance remain NotRun.

# Ownership

This file owns the partitioning → workload partition boundary within Runtime distributed. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact planned location: [pinned master](../../../RUNTIME-DESIGN.md) line 988; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Retain partition-key coverage and outstanding resume lineage when splitting; no overlapping write ownership.

Reconciliation rule: Workload partition metadata preserves recorded ranges, source revision and original workload identity.

# Integration

```text
Pinned topology, scoped workload and coordinator evidence
   ↓
Runtime distributed/partitioning/workload_partition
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

Historical named case `IC88-08` (NotRun), verified [catalogue](../../../RUNTIME-DESIGN.md) line 2511.

File-specific proposed acceptance (NotRun): Two synthetic partition range records share one workload ID but distinct ranges; preserve both as candidate records without ownership effect.

IC88-08: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

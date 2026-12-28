# Ownership

This file owns the execution → outcome reconciliation boundary within Runtime distributed. Planned source; verified in [RUNTIME-DESIGN.md](../../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact repository placement verified against pinned master line 974; planned design only, not implementation evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Query authoritative effect store by original ID independently of original worker; do not trust lower-generation queue result alone.

Reconciliation rule: Preserve the separate observed outcome and authoritative receipt reference for ordinary report workloads.

# Integration

```text
Pinned topology, scoped workload and coordinator evidence
   ↓
Runtime distributed/execution/outcome_reconciliation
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

File-specific proposed acceptance (NotRun): Two report observations disagree about completion; the result remains unresolved until matching owner evidence.

IC88-08: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

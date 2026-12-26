# Ownership

This file owns the draining boundary within Runtime shutdown. Planned source; verified in [RUNTIME-DESIGN.md](../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact repository placement verified against pinned master line 1353; planned design only, not implementation evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Join eligible children within the configured window; mark remaining issued effects unknown, not failed.

Reconciliation rule: Drain status reflects explicit incomplete inventory as distinct from completion.

# Integration

```text
Authorized shutdown and workload inventory
   ↓
Runtime shutdown/draining
   ↓
Durable recovery and process supervisor
```

# Scalability

No semantic limit is imposed on number of tasks or rollback records. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use one phase transition per shutdown generation. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the shutdown error vocabulary as applicable: DrainTimedOut, FlushUnconfirmed, PendingOutcome. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: shutdown generation, pending operation references, last verified checkpoint and outcome kind. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

File-specific proposed acceptance (NotRun): A synthetic local workload list contains two finished jobs and one pending job; drain status remains incomplete.

IC88-07: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

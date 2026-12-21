# Ownership

This file owns the workload identity boundary within Runtime durable execution. Planned source; verified in [RUNTIME-DESIGN.md](../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact repository placement verified against pinned master line 606; planned design only, not implementation evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Keep scope, operation ID and immutable payload digest stable across worker changes; reject a reused ID with different payload.

Reconciliation rule: Bind each stored workload description to original ID and edition, not display title.

# Integration

```text
Effect intent, operation ID and scoped lease
   ↓
Runtime durable_execution/workload_identity
   ↓
Authoritative effect owner and reconciliation consumer
```

# Scalability

No semantic limit is imposed on durable operation count or history length. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use accepted durable sequence and verified owner state, not arrival order. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the durable execution error vocabulary as applicable: IdentityConflict, StaleEpoch, PendingResolution, ConflictingEvidence. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: operation ID, scope, digest, attempt, owner epoch, checkpoint and typed receipt reference. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

File-specific proposed acceptance (NotRun): Two local report workloads share name and input size but distinct IDs; remain separate.

IC88-05, IC88-11: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

# Ownership

This file owns the outcome boundary within Runtime shutdown. Planned source; verified in [RUNTIME-DESIGN.md](../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact planned location: [pinned master](../../RUNTIME-DESIGN.md) line 1357; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Return clean, timed out with pending identities, or durability not established; avoid logging protected payloads.

Reconciliation rule: A shutdown status record retains each pending task identity and distinguishes observed incomplete from confirmed completion.

# Integration

```text
Authorized shutdown and workload inventory
   ↓
Runtime shutdown/outcome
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

Historical named case `IC88-07` (NotRun), verified [catalogue](../../RUNTIME-DESIGN.md) line 2510.

File-specific proposed acceptance (NotRun): A mock shutdown descriptor has one unresolved task and two completed observations; classify incomplete and retain all IDs.

IC88-07: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

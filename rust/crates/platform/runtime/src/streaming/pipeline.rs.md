# Ownership

This file owns the pipeline boundary within Runtime streaming. Planned source; verified in [RUNTIME-DESIGN.md](../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact planned location: [pinned master](../../RUNTIME-DESIGN.md) line 589; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Wire bounded edges and propagate cancellation in both directions; completion waits for all mandatory edge checkpoints.

Reconciliation rule: Pipeline record preserves declared stage sequence and individual observed result references separately.

# Integration

```text
Versioned input segments and demand credits
   ↓
Runtime streaming/pipeline
   ↓
Checkpoint store and authorized consumer
```

# Scalability

No semantic limit is imposed on record count or total stream length. Enforce scoped, configurable resource admission before retaining work; offer continuation where applicable.

# Determinism

Use partition order and exact source/consumer cursor. Preserve unresolved state when required evidence is missing.

# Resource safety

Use Safe Rust, scoped ownership and fallible reservation. Hold no lock across an external wait. Release resources exactly once and keep recovery evidence past worker exit.

# Errors

Use the streaming error vocabulary as applicable: Backpressured, SourceGap, InvalidCheckpoint, CompletionUnverified. Do not convert an unknown owner outcome into a successful result or automatic replay.

# Serialization

Use a versioned record when crossing a process boundary: stream/partition, generation, schema, segment digest, cursor and consumer receipt; never serialize live handles. Encode absence separately from zero, empty, or confirmed failure; no native execution handle on the wire.

# Testing

Historical named case `IC88-04` (NotRun), verified [catalogue](../../RUNTIME-DESIGN.md) line 2507.

File-specific proposed acceptance (NotRun): A sample pipeline has two stages, first result observed second absent; whole outcome remains incomplete.

IC88-04: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

# Ownership

This file owns the completion boundary within Runtime streaming. Planned source; verified in [RUNTIME-DESIGN.md](../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact planned location: [pinned master](../../RUNTIME-DESIGN.md) line 598; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Require authenticated end-of-stream marker and verified coverage for each partition; a closed socket is not completion.

Reconciliation rule: Completion observation binds original stream identity, observed segment range and independent owner result references.

# Integration

```text
Versioned input segments and demand credits
   ↓
Runtime streaming/completion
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

File-specific proposed acceptance (NotRun): Three expected mock segments have two observations; retain incomplete status without fabricating missing segment.

IC88-04: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

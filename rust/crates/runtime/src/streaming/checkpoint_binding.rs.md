# Ownership

This file owns the checkpoint binding boundary within Runtime streaming. Planned source; verified in [RUNTIME-DESIGN.md](../../RUNTIME-DESIGN.md) at 2187ba166dcc, not implemented at that revision.

Exact planned location: [pinned master](../../RUNTIME-DESIGN.md) line 595; design only, not implementation or execution evidence.

# Does not own

This file does not own authorization policy, ledger posting, data mutations outside Runtime, or proof of another service’s committed effect.

# Invariants

Bind cursor to schema revision, source digest lineage and consumer receipt; persist pointer after consumer effect.

Reconciliation rule: Checkpoint metadata identifies stream, revision and supplied observed sequence position; later candidate does not replace verified observation.

# Integration

```text
Versioned input segments and demand credits
   ↓
Runtime streaming/checkpoint_binding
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

File-specific proposed acceptance (NotRun): One mock checkpoint records revision 2, another candidate revision 3 has no receipt; keep revision 2 observed.

IC88-04: use the exact stimulus and assertions in the acceptance register in the [Runtime master](../../RUNTIME-DESIGN.md). Check this module’s transition and prove a rejection preserves prior durable state. Planned acceptance; NotRun.

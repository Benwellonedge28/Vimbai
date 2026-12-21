<!-- Backup stream; planned design only, no implementation claimed. -->

# Ownership

This file owns backup stream for db recovery. The pinned owner design declares `src/backup/execution/backup_stream.rs` at line 2276.

# Does not own

This file does not own financial validation, access grants, replica policy or active writer routing.

# Invariants

Streaming retains completed chunk acknowledgements and reports explicit gaps; interrupted transport cannot replace the last recoverable artifact. Hash ordered chunks while writing; restart at verified offset only within same source cut. Bound buffers and preserve prior published backup.

# Integration

~~~text
authorised storage caller and resolved backend capability
   ↓
Backup stream
   ↓
authorised owner or isolated recovery coordinator
~~~

# Scalability

No semantic limit is imposed on history length, generation count or eligible operation volume. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, schema, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, relevant cut or generation, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Archived integration scenario: Truncate final archive bytes and separately remove a required intermediate backup ancestor. Expected: Both cases are detected before publication/restore; continue using last verified recoverable copy. Isolated module check: Send three fixture chunks with final chunk missing, end stream and verify earlier complete artifact remains the only recoverable choice.

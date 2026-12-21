<!-- Backup preparation; planned design only, no implementation claimed. -->

# Ownership

This file owns backup preparation for db recovery. The pinned owner design declares `src/backup/execution/backup_preparation.rs` at line 2274.

# Does not own

This file does not own financial validation, access grants, replica policy or active writer routing.

# Invariants

Preparation establishes prerequisites and source cut without changing the last verified copy. Check capacity, streaming and source snapshot guarantees before capture starts. Abort cleanly on unsupported backend or revoked permission.

# Integration

~~~text
authorised storage caller and resolved backend capability
   ↓
Backup preparation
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

**Proposed; NotRun.** Archived integration scenario: In isolated verification inject capacity failure during capture and disable a required durability setting. Expected: Old active copy remains intact. No stronger durability receipt, qualified backup, or publication is emitted. Isolated module check: A fixture records planned cut P8 but required durability evidence is absent; preflight P8 is blocked and prior verified P7 unchanged.

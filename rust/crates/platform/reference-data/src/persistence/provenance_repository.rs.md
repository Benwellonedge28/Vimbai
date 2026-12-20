<!-- Persistence / provenance repository; planned design only, no implementation claimed. -->

# Ownership

This file owns the provenance repository contract for Reference Data `persistence`. The planned target `src/persistence/provenance_repository.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 1784.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected effect is executed here.

# Invariants

Use an atomic or explicitly fenced activation; duplicate retry must not reapply an edition. Matching counts cannot substitute for identity or temporal crosswalk verification. For provenance repository, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result. A staged or aliased record is not an active owner edition; preserve scope, provenance and effective interval.

# Integration

~~~text
qualified versioned records and durable checkpoints
   ↓
Persistence / provenance repository
   ↓
repository cutover and replay owners
~~~

# Scalability

No semantic limit is imposed on eligible provenance repository work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_id`, `target_id`, `writer_epoch`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/persistence/provenance_repository.rs, use an isolated fixture for this contract: For provenance repository, preserve precise evidence ownership and scope, and sanitize observations. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

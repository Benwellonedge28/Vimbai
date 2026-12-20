<!-- Performance / bounded processing; planned design only, no implementation claimed. -->

# Ownership

This file owns the bounded processing contract for Reference Data `performance`. The planned target `src/performance/bounded_processing.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 2100.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected effect is executed here.

# Invariants

Use an atomic or explicitly fenced activation; duplicate retry must not reapply an edition. Matching counts cannot substitute for identity or temporal crosswalk verification. For bounded processing, link the performance record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. A staged or aliased record is not an active owner edition; preserve scope, provenance and effective interval.

# Integration

~~~text
qualified versioned records and durable checkpoints
   ↓
Performance / bounded processing
   ↓
repository cutover and replay owners
~~~

# Scalability

No semantic limit is imposed on eligible bounded processing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_id`, `target_id`, `writer_epoch`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/performance/bounded_processing.rs, use an isolated fixture for this contract: For bounded processing, link the performance record to its original source edition, scope and cutoff. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.

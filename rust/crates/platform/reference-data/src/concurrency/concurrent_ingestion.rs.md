# Ownership

This file owns the concurrent ingestion contract for Reference Data `concurrency`. The planned target `src/concurrency/concurrent_ingestion.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 1700.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Use an atomic or explicitly fenced activation; duplicate retry must not reapply an edition. Matching counts cannot substitute for identity or temporal crosswalk verification. For concurrent ingestion, isolate scope and workload, and enforce configured resource policy. Surface incomplete outcomes; coalesce only matching authorized requests and do not change owner records.

Concurrent ingestion can stage independent releases while identical intake operations converge to one staged dataset version.

# Integration

```text
qualified versioned records and durable checkpoints
   ↓
concurrent ingestion
   ↓
repository cutover and replay owners
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible concurrent ingestion work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_id`, `target_id`, `writer_epoch`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Deliver same source revision twice alongside distinct next revision. Same revision yields one staging identity, different revision retains separate provenance, none activates.

Original acceptance context: Apply [R06](../../REFERENCE-DATA-ACCEPTANCE-170.md#r06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

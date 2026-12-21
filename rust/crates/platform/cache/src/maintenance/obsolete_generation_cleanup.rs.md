# Ownership

This file owns the obsolete generation cleanup contract for Cache `maintenance`. The planned target `src/maintenance/obsolete_generation_cleanup.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at pinned source line 2353.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For obsolete generation cleanup, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision.

Cleanup sweeps only provably retired generations, and a resumable cutoff must stay fixed for the whole sweep.

# Integration

```text
redacted counters and scoped operational decisions
   ↓
obsolete generation cleanup
   ↓
authorized admins and controlled diagnostics
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible obsolete generation cleanup work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Sweep generations up through 6 in two pages while generation 8 arrives. Retain 7 and 8, reclaim old copies only, and do not delete source records.

Original acceptance context: Apply [C07](../../CACHE-ACCEPTANCE-170.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

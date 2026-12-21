<!-- Statistics / stale hit counter; planned design only, no implementation claimed. -->

# Ownership

This file owns the stale hit counter contract for Cache `statistics`. The planned target `src/statistics/stale_hit_counter.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2383.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For stale hit counter, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
redacted counters and scoped operational decisions
   ↓
Statistics / stale hit counter
   ↓
authorized admins and controlled diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible stale hit counter work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/statistics/stale_hit_counter.rs, use an isolated fixture for this contract: For stale hit counter, carry edition or generation, the effective and observed cutoffs and the applicable policy. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

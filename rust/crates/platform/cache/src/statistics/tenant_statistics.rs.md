<!-- Statistics / tenant statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the tenant statistics contract for Cache `statistics`. The planned target `src/statistics/tenant_statistics.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2387.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For tenant statistics, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
redacted counters and scoped operational decisions
   ↓
Statistics / tenant statistics
   ↓
authorized admins and controlled diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible tenant statistics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/statistics/tenant_statistics.rs, use an isolated fixture for this contract: For tenant statistics, require current scoped policy and audience references. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

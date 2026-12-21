<!-- Policies / retention policy binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the retention policy binding contract for Cache `policies/governance`. The planned target `src/policies/governance/retention_policy_binding.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 2686.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated here.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For retention policy binding, link the policies / governance record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. An authorized authoritative lookup is independent of a cache result. Stale, absent, unknown and verified zero are distinct states.

# Integration

~~~text
redacted counters and scoped operational decisions
   ↓
Policies / retention policy binding
   ↓
authorized admins and controlled diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible retention policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For retention policy binding, link the policies / governance record to its original source edition, scope and cutoff. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.

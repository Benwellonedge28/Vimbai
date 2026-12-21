<!-- Access Trace; planned design only, no implementation claimed. -->

# Ownership

This file owns the access trace contract for Cache `simulation`. The pinned owner design declares `src/simulation/access_trace.rs` at line 2792.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For access trace, link the simulation record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
redacted counters and scoped operational decisions
   ↓
Access Trace
   ↓
authorized admins and controlled diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible access trace work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A cache reports no hits after telemetry ingestion failed. Show unknown rather than verified zero and expose no key material in the diagnostic. For the access trace boundary, assert the named invariant without changing owner state; record missing coverage separately.

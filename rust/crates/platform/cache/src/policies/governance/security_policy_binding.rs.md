<!-- Cache security policy binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the security policy binding contract for Cache `policies/governance`. The planned target `src/policies/governance/security_policy_binding.rs` appears in the pinned master at source line 2685.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For security policy binding, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use.

# Integration

~~~text
redacted counters and scoped operational decisions
   ↓
Cache security policy binding
   ↓
authorized admins and controlled diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible security policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A cache reports no hits after telemetry ingestion failed. Show unknown rather than verified zero and expose no key material in the diagnostic. Separately verify this security policy binding read model reports unavailable rather than making an unqualified owner result appear complete.

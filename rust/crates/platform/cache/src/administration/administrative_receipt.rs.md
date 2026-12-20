<!-- Administration / administrative receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the administrative receipt contract for Cache `administration`. The planned target `src/administration/administrative_receipt.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2561.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For administrative receipt, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
redacted counters and scoped operational decisions
   ↓
Administration / administrative receipt
   ↓
authorized admins and controlled diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible administrative receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/administration/administrative_receipt.rs, use an isolated fixture for this contract: For administrative receipt, preserve precise evidence ownership and scope, and sanitize observations. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

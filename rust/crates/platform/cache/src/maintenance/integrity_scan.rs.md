# Ownership

This file owns the integrity scan contract for Cache `maintenance`. The planned target `src/maintenance/integrity_scan.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2357.

Exact planned placement: [pinned master](../../CACHE-DESIGN.md) at source line 2357; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For integrity scan, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result.

Reconciliation rule: Maintenance scan report metadata retains examined item IDs and observed per-item result coverage without performing scanning or treating missing observations as valid.

# Integration

```text
redacted counters and scoped operational decisions
   ↓
integrity scan
   ↓
authorized admins and controlled diagnostics
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible integrity scan work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock catalog scan report covers A/B with valid A and missing B result. Report A observed valid and B unresolved, no cache mutation.

Apply [C07](../../CACHE-ACCEPTANCE-170.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

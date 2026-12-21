# Ownership

This file owns the maintenance policy contract for Cache `maintenance`. The planned target `src/maintenance/maintenance_policy.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2351.

Exact planned placement: [pinned master](../../CACHE-DESIGN.md) at source line 2351; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For maintenance policy, link the maintenance record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Reconciliation rule: Maintenance policy descriptor preserves declared maintenance cadence/version separately from recorded occurrence and result metadata, not an executable task.

# Integration

```text
redacted counters and scoped operational decisions
   ↓
maintenance policy
   ↓
authorized admins and controlled diagnostics
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible maintenance policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock policy P planned June 3, no occurrence evidence. Display planned cadence and occurrence unknown without scheduling.

Apply [C07](../../CACHE-ACCEPTANCE-170.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

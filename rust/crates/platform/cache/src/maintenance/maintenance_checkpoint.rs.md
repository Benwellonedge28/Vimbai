# Ownership

This file owns the maintenance checkpoint contract for Cache `maintenance`. The planned target `src/maintenance/maintenance_checkpoint.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2359.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. For maintenance checkpoint, pin the original scope and checkpoint. Stage incomplete or incompatible data; restored derived copies do not establish authority, freshness or writer eligibility.

# Integration

```text
redacted counters and scoped operational decisions
   ↓
maintenance checkpoint
   ↓
authorized admins and controlled diagnostics
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible maintenance checkpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C07](../../CACHE-ACCEPTANCE-170.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L2359). This file documents a planned module, not current runtime behavior. Extend [C07](../../CACHE-ACCEPTANCE-170.md#c07) with an isolated synthetic fixture:

Interrupt maintenance after one completed page and before next-page evidence. Resume from recorded scoped frontier and stable job ID. Only completed-page receipt advances the checkpoint; missing telemetry cannot imply a completed zero-work scan and no source records are altered.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.

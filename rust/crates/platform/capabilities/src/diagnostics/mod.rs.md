# Ownership

This file owns the diagnostics module surface contract for Capabilities `diagnostics`. The planned target `src/diagnostics/mod.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at pinned source line 2135.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. Expose the mapped local interfaces: `activation_trace.rs`, `compatibility_trace.rs`, `dependency_trace.rs`, `error_codes.rs`, `metrics_contract.rs`, `provider_trace.rs`, `redaction.rs`, `registry_health.rs`, `resolution_trace.rs`, `stale_evidence.rs`. Importing has no payment, authority, activation or execution side effects.

Diagnostics compose evidence for current generation, not stale success or generic failure.

# Integration

```text
scoped decision snapshot and synthetic verification records
   ↓
diagnostics module surface
   ↓
reconciliation, diagnostics and acceptance review
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible diagnostics module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `IdentityConflict`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `policy_revision`, `source_cursor`, `redacted_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Device check passes under G1; query G2 before new probe returns current unknown plus G1 history, not ready.

Original acceptance context: Apply [C07](../../CAPABILITIES-ACCEPTANCE-168.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

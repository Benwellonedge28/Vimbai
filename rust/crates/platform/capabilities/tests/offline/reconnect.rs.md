# Ownership

This file owns the reconnect verification fixture for Capabilities `tests/offline`. The planned target `tests/offline/reconnect.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2400.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. Use isolated synthetic reconnect fixtures and check scoped outcomes plus no unintended owner changes. Timing or simulation does not qualify production.

Reconnect fixture keeps old and new catalogue snapshots attributable to their source revisions.

# Integration

```text
scoped decision snapshot and synthetic verification records
   ↓
reconnect
   ↓
reconciliation, diagnostics and acceptance review
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible reconnect work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `IdentityConflict`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `policy_revision`, `source_cursor`, `redacted_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): After reconnect, fixture receives revision 4 following local revision 3; new reads use 4 while historical reads still identify 3.

Apply [C07](../../CAPABILITIES-ACCEPTANCE-168.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

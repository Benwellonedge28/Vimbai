# Ownership

This file owns the runtime verification fixture for Capabilities `tests/integration`. The planned target `tests/integration/runtime.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2364.

Exact repository placement verified against [pinned master](../../CAPABILITIES-DESIGN.md) line 2364 for `rust/crates/platform/capabilities/tests/integration/runtime.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. Use isolated synthetic runtime fixtures and check scoped outcomes plus no unintended owner changes. Timing or simulation does not qualify production.

Reconciliation rule: Runtime integration fixture observes requested capability profile and recorded execution outcome as separate metadata.

# Integration

```text
scoped decision snapshot and synthetic verification records
   ↓
runtime
   ↓
reconciliation, diagnostics and acceptance review
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible runtime work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `IdentityConflict`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `policy_revision`, `source_cursor`, `redacted_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock descriptor D references profile edition 1 and linked execution report names edition 2; fixture observes mismatch without claiming availability or execution.

Case trace: [c07](../../CAPABILITIES-ACCEPTANCE-168.md#c07).

Apply [C07](../../CAPABILITIES-ACCEPTANCE-168.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

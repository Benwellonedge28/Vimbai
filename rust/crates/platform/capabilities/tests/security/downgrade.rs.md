# Ownership

This file owns the downgrade verification fixture for Capabilities `tests/security`. The planned target `tests/security/downgrade.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2386.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:2386](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L2386).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. Use isolated synthetic downgrade fixtures and check scoped outcomes plus no unintended owner changes. Timing or simulation does not qualify production.

**File-specific invariant:** Synthetic compatibility test treats unsupported required edition as Unsupported rather than automatically adopting an older weaker edition.

# Integration

```text
scoped decision snapshot and synthetic verification records
   ↓
downgrade
   ↓
reconciliation, diagnostics and acceptance review
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible downgrade work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `IdentityConflict`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `policy_revision`, `source_cursor`, `redacted_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C07](../../CAPABILITIES-ACCEPTANCE-168.md#c07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Given current requirement E3 and available descriptor E2 without matching qualification, assert unsupported and current selected edition unchanged.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c07`. This is design qualification only; execution and owner acceptance remain NotRun.

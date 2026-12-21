# Ownership

This file owns the activation conflicts contract for Capabilities `concurrency`. The planned target `src/concurrency/activation_conflicts.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1835.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:1835](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L1835).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. For activation conflicts, pin the concurrency record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

**File-specific invariant:** Conflicting activation observations for same original capability and different editions remain unresolved; neither report can overwrite independently accepted state without matching owner result.

# Integration

```text
scoped decision snapshot and synthetic verification records
   ↓
activation conflicts
   ↓
reconciliation, diagnostics and acceptance review
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible activation conflicts work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two toy activation reports C edition 2 and 3 conflict with no owner qualification for either. Preserve both pending and prior edition 1 active.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c07`. This is design qualification only; execution and owner acceptance remain NotRun.

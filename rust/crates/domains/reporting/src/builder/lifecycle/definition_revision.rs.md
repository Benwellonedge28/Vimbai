# Ownership

This file owns the definition revision contract for Reporting `builder/lifecycle`. The planned target `src/builder/lifecycle/definition_revision.rs` appears in the [pinned master](../../../REPORTING-DESIGN.md) at source line 1766.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Fix scope, exact definition, schema and owned dependencies. Use a closed typed expression plan and reject cycles or unsupported capabilities; no arbitrary execution. A preview is not an issued report. Preserve the original definition revision source edition and compatible readers. A later revision cannot silently reinterpret an issued output or private audit history.

# Integration

```text
approved report definition and authorized referenced datasets
   ↓
definition revision
   ↓
compiled report composition plan
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible definition revision work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyMissing`, `DefinitionConflict`, `UnsupportedField`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `Scope`, `FieldRefs`, `TemplateEdition`, `DependencyPlan`, `ApprovalStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A](../../../REPORTING-ACCEPTANCE-155.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L1766). This file documents a planned module, not current runtime behavior. Extend [A](../../../REPORTING-ACCEPTANCE-155.md#a) with an isolated synthetic fixture:

Persist a scoped candidate definition revision whose dependency graph contains A to B to A, then refuse rendering before source reads. Keep the previous valid definition and never issue or publish the cyclic draft.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.

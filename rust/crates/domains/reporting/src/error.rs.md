# Ownership

This file owns the error contract for Reporting `src`. The planned target `src/error.rs` appears in the [pinned master](../REPORTING-DESIGN.md) at source line 3389.

Exact repository placement verified against [pinned master](../REPORTING-DESIGN.md) line 3389 for `rust/crates/domains/reporting/src/error.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Fix scope, exact definition, schema and owned dependencies. Use a closed typed expression plan and reject cycles or unsupported capabilities; no arbitrary execution. A preview is not an issued report. Carry error with the exact qualified src record. Do not infer another scope, source revision or owner outcome.

Reconciliation rule: A report compilation error carries the exact stage and definition revision but cannot imply that an edition was approved, issued or published.

# Integration

```text
approved report definition and authorized referenced datasets
   ↓
error
   ↓
compiled report composition plan
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyMissing`, `DefinitionConflict`, `UnsupportedField`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `Scope`, `FieldRefs`, `TemplateEdition`, `DependencyPlan`, `ApprovalStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A draft R1 has a schema diagnostic, while draft R2 has an unresolved source reference. Distinguish the diagnostic kinds and retain both drafts as unissued.

Case trace: [a](../REPORTING-ACCEPTANCE-155.md#a).

Apply [A](../REPORTING-ACCEPTANCE-155.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

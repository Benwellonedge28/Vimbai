<!-- Reporting capability resolution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability resolution contract for Reporting `definitions/compilation`. The planned target `src/definitions/compilation/capability_resolution.rs` appears in the pinned master at source line 580.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Fix scope, exact definition, schema and owned dependencies. Use a closed typed expression plan and reject cycles or unsupported capabilities; no arbitrary execution. A preview is not an issued report. Carry capability resolution with the exact qualified definitions / compilation record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
approved report definition and authorized referenced datasets
   ↓
Reporting capability resolution contract
   ↓
compiled report composition plan
~~~

# Scalability

No semantic limit is imposed on eligible capability resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyMissing`, `DefinitionConflict`, `UnsupportedField`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `Scope`, `FieldRefs`, `TemplateEdition`, `DependencyPlan`, `ApprovalStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A valid draft renders a preview, but an A→B→A dependency fails before reading data; neither output has approval or issuance. Verify the capability resolution result tracks its own scoped evidence; an unavailable owner result stays unresolved.

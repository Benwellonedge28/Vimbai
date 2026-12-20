<!-- Reporting definition version contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the definition version contract for Reporting `definitions`. The planned target `src/definitions/definition_version.rs` appears in the pinned master at source line 537.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no publication, authority change, financial effect or mutation of owner records.

# Invariants

Fix scope, exact definition, schema and owned dependencies. Use a closed typed expression plan and reject cycles or unsupported capabilities; no arbitrary execution. A preview is not an issued report. Preserve the original definition version source edition and compatible readers. A later revision cannot silently reinterpret an issued output or private audit history

# Integration

~~~text
approved report definition and authorized referenced datasets
   ↓
Reporting definition version contract
   ↓
compiled report composition plan
~~~

# Scalability

No semantic limit is imposed on eligible definition version work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `DependencyMissing`, `DefinitionConflict`, `UnsupportedField`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `DefinitionId`, `Revision`, `Scope`, `FieldRefs`, `TemplateEdition`, `DependencyPlan`, `ApprovalStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: A valid draft renders a preview, but an A→B→A dependency fails before reading data; neither output has approval or issuance. Check the definition version boundary against the named owner proof.

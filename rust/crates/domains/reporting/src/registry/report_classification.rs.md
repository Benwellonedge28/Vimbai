<!-- Reporting report classification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the report classification contract for Reporting `registry`. The planned target `src/registry/report_classification.rs` appears in the pinned master at source line 497.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no publication, authority change, financial effect or mutation of owner records.

# Invariants

Fix scope, exact definition, schema and owned dependencies. Use a closed typed expression plan and reject cycles or unsupported capabilities; no arbitrary execution. A preview is not an issued report. Preserve report classification with exact unit, scope, basis and time cutoff. Unknown or noncomparable inputs remain separate from verified zero

# Integration

~~~text
approved report definition and authorized referenced datasets
   ↓
Reporting report classification contract
   ↓
compiled report composition plan
~~~

# Scalability

No semantic limit is imposed on eligible report classification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `DependencyMissing`, `DefinitionConflict`, `UnsupportedField`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `DefinitionId`, `Revision`, `Scope`, `FieldRefs`, `TemplateEdition`, `DependencyPlan`, `ApprovalStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: A valid draft renders a preview, but an A→B→A dependency fails before reading data; neither output has approval or issuance. Check the report classification boundary against the named owner proof.

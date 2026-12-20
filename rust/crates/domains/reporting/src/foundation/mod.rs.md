<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `book_context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `jurisdiction_context.rs`, `observation_time.rs`, `organisation_context.rs`, `provenance.rs`, `reporting_context.rs`, `reporting_scope.rs`, `validation.rs`, `version.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 437.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Fix scope, exact definition, schema and owned dependencies. Use a closed typed expression plan and reject cycles or unsupported capabilities; no arbitrary execution. A preview is not an issued report. Expose only declared child interfaces: `book_context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `jurisdiction_context.rs`, `observation_time.rs`, `organisation_context.rs`, `provenance.rs`, `reporting_context.rs`, `reporting_scope.rs`, `validation.rs`, `version.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `book_context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `jurisdiction_context.rs`, `observation_time.rs`, `organisation_context.rs`, `provenance.rs`, `reporting_context.rs`, `reporting_scope.rs`, `validation.rs`, `version.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved report definition and authorized referenced datasets
   ↓
Src Foundation composition boundary
   ↓
compiled report composition plan
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyMissing`, `DefinitionConflict`, `UnsupportedField`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `Scope`, `FieldRefs`, `TemplateEdition`, `DependencyPlan`, `ApprovalStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valid draft renders a preview, but an A→B→A dependency fails before reading data; neither output has approval or issuance. Exercise the composition with the verified neighboring interfaces `book_context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `jurisdiction_context.rs`, `observation_time.rs`, `organisation_context.rs`, `provenance.rs`, `reporting_context.rs`, `reporting_scope.rs`, `validation.rs`, `version.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

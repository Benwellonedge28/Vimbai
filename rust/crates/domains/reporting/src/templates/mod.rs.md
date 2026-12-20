<!-- Src Templates module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named templates module interfaces, including `template_definition.rs`, `template_reference.rs`, `template_registry.rs`, `template_version.rs`. The pinned owner design declares `src/templates/mod.rs` at line 1779.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Fix scope, exact definition, schema and owned dependencies. Use a closed typed expression plan and reject cycles or unsupported capabilities; no arbitrary execution. A preview is not an issued report. Expose only declared child interfaces: `inheritance/`, `lifecycle/`, `localisation/`, `template_definition.rs`, `template_reference.rs`, `template_registry.rs`, `template_version.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `template_definition.rs`, `template_reference.rs`, `template_registry.rs`, `template_version.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved report definition and authorized referenced datasets
   ↓
Src Templates module boundary
   ↓
compiled report composition plan
~~~

# Scalability

No semantic limit is imposed on eligible templates module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyMissing`, `DefinitionConflict`, `UnsupportedField`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `Scope`, `FieldRefs`, `TemplateEdition`, `DependencyPlan`, `ApprovalStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valid draft renders a preview, but an A→B→A dependency fails before reading data; neither output has approval or issuance. In a synthetic composition fixture, import each previously qualified child (`template_definition.rs`, `template_reference.rs`, `template_registry.rs`, `template_version.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

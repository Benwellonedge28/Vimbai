<!-- Src Model interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `dashboard.rs`, `distribution.rs`, `report.rs`, `report_artifact.rs`, `report_definition.rs`, `report_instance.rs`, `report_request.rs`, `report_section.rs`, `report_snapshot.rs`, `report_status.rs`, `schedule.rs`, `subscription.rs`, `widget.rs`. The pinned owner design declares `src/model/mod.rs` at line 452.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Fix scope, exact definition, schema and owned dependencies. Use a closed typed expression plan and reject cycles or unsupported capabilities; no arbitrary execution. A preview is not an issued report. Expose only declared child interfaces: `dashboard.rs`, `distribution.rs`, `report.rs`, `report_artifact.rs`, `report_definition.rs`, `report_instance.rs`, `report_request.rs`, `report_section.rs`, `report_snapshot.rs`, `report_status.rs`, `schedule.rs`, `subscription.rs`, `widget.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `dashboard.rs`, `distribution.rs`, `report.rs`, `report_artifact.rs`, `report_definition.rs`, `report_instance.rs`, `report_request.rs`, `report_section.rs`, `report_snapshot.rs`, `report_status.rs`, `schedule.rs`, `subscription.rs`, `widget.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved report definition and authorized referenced datasets
   ↓
Src Model interface composition
   ↓
compiled report composition plan
~~~

# Scalability

No semantic limit is imposed on eligible model module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyMissing`, `DefinitionConflict`, `UnsupportedField`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DefinitionId`, `Revision`, `Scope`, `FieldRefs`, `TemplateEdition`, `DependencyPlan`, `ApprovalStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A valid draft renders a preview, but an A→B→A dependency fails before reading data; neither output has approval or issuance. For this module, compare closure over `dashboard.rs`, `distribution.rs`, `report.rs`, `report_artifact.rs`, `report_definition.rs`, `report_instance.rs`, `report_request.rs`, `report_section.rs`, `report_snapshot.rs`, `report_status.rs`, `schedule.rs`, `subscription.rs`, `widget.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

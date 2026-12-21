<!-- Src Resources interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `calculation_budget.rs`, `cpu_pressure_binding.rs`, `memory_pressure_binding.rs`, `request_body_budget.rs`, `resource_budget_binding.rs`, `resource_verification.rs`, `response_budget.rs`, `storage_pressure_binding.rs`, `workload_classification.rs`. The pinned owner design declares `src/resources/mod.rs` at line 3776.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. Expose only mapped local interfaces: `calculation_budget.rs`, `connection_budget.rs`, `cpu_pressure_binding.rs`, `memory_pressure_binding.rs`, `request_body_budget.rs`, `resource_budget_binding.rs`, `resource_context.rs`, `resource_verification.rs`, `response_budget.rs`, `storage_pressure_binding.rs`, `streaming_budget.rs`, `upload_budget.rs`, `workload_classification.rs`. Imports perform no work and confer no authority. Verify the declared composition of these previously qualified child contracts: `calculation_budget.rs`, `cpu_pressure_binding.rs`, `memory_pressure_binding.rs`, `request_body_budget.rs`, `resource_budget_binding.rs`, `resource_verification.rs`, `response_budget.rs`, `storage_pressure_binding.rs`, `workload_classification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
typed request envelope and authorized owner query response
   ↓
Src Resources interface composition
   ↓
read projection and controlled client continuation
~~~

# Scalability

No semantic limit is imposed on eligible resources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Round-trip a scoped precise amount without rounding. After scope is changed, the old continuation is refused rather than exposing a different Book. For this module, compare closure over `calculation_budget.rs`, `cpu_pressure_binding.rs`, `memory_pressure_binding.rs`, `request_body_budget.rs`, `resource_budget_binding.rs`, `resource_verification.rs`, `response_budget.rs`, `storage_pressure_binding.rs`, `workload_classification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

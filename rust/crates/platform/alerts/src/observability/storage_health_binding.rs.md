<!-- Observability / storage health binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the storage health binding contract for Alerts `observability`. The planned target `src/observability/storage_health_binding.rs` appears in the [pinned master](../../ALERTS-DESIGN.md) at source line 2182.

# Does not own

This file does not own event transport, notification delivery, workflow action dispatch, accounting, or financial remediation. No protected effect is executed here.

# Invariants

Risk flags and simulation are observations, not findings or instructions; evidence retains privacy scope. Confirmed status requires independent owner result, and import must preserve identities. For storage health binding, record the observability fact with effective scope and source edition. A request or transport result cannot advance independent business state. Emit only scoped read models or retained evidence. Evidence is not authority to contact anyone, trigger a workflow or perform a business action.

# Integration

~~~text
approved rule and allowed evidence projection
   ↓
Observability / storage health binding
   ↓
review, policy owners and authorized metrics
~~~

# Scalability

No semantic limit is imposed on eligible storage health binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `DisclosureDenied`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `tag_kind`, `evidence_ref`, `report_revision`, `simulation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/observability/storage_health_binding.rs, use an isolated fixture for this contract: For storage health binding, record the observability fact with effective scope and source edition. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.

<!-- Src Performance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `backpressure_requirements.rs`, `bulk_inspection_requirements.rs`, `condition_stream_requirements.rs`, `equipment_query_requirements.rs`, `meter_stream_requirements.rs`, `performance_evidence.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `scheduling_workload.rs`, `work_order_query_requirements.rs`. The pinned owner design declares `src/performance/mod.rs` at line 3304.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Fixtures test record state and evidence only, not equipment operation or control. Instrument bounded processing and preserve no-effect conditions. Expose the mapped local interfaces: `backpressure_requirements.rs`, `bulk_inspection_requirements.rs`, `condition_stream_requirements.rs`, `equipment_query_requirements.rs`, `meter_stream_requirements.rs`, `performance_evidence.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `scheduling_workload.rs`, `work_order_query_requirements.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `backpressure_requirements.rs`, `bulk_inspection_requirements.rs`, `condition_stream_requirements.rs`, `equipment_query_requirements.rs`, `meter_stream_requirements.rs`, `performance_evidence.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `scheduling_workload.rs`, `work_order_query_requirements.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
isolated safe synthetic records
   ↓
Src Performance interface composition
   ↓
maintenance compatibility and fixture review
~~~

# Scalability

No semantic limit is imposed on eligible performance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureUnavailable`, `NotRun`, `SafetyEvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fixture_id`, `expected_stage`, `observed_owner_ref`, `status_kind`, `budget_profile`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Run approved synthetic tests with a failed inspection after completed repair; authorized release stays blocked on every configured backend until the exact evidence exists. For this module, compare closure over `backpressure_requirements.rs`, `bulk_inspection_requirements.rs`, `condition_stream_requirements.rs`, `equipment_query_requirements.rs`, `meter_stream_requirements.rs`, `performance_evidence.rs`, `reconciliation_workload.rs`, `resource_requirements.rs`, `scheduling_workload.rs`, `work_order_query_requirements.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

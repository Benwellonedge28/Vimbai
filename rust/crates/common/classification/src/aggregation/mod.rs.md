## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Plans for adding up by category.

<!-- Src Aggregation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src aggregation module surface and declared child composition, including `allocation_plan.rs`, `drilldown_plan.rs`, `duplicate_membership.rs`, `membership.rs`, `partition.rs`, `rollup_plan.rs`, `validation.rs`. The pinned owner design declares `src/aggregation/mod.rs` at line 586.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

One-to-many or inexact mappings require explicit relationship and completeness. Hierarchy stages cannot double-count a member or make an inferred classification authoritative. Expose only the applicable mapped interfaces: `allocation_plan.rs`, `drilldown_plan.rs`, `duplicate_membership.rs`, `membership.rs`, `partition.rs`, `rollup_plan.rs`, `validation.rs`. Importing a module does not adopt a rule or change canonical records. Keep the previously verified interfaces `allocation_plan.rs`, `drilldown_plan.rs`, `duplicate_membership.rs`, `membership.rs`, `partition.rs`, `rollup_plan.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified source categories and approved crosswalk
   ↓
Src Aggregation composition boundary
   ↓
classification consumers and review
~~~

# Scalability

No semantic limit is imposed on eligible aggregation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingIncomplete`, `CycleDetected`, `NonEquivalent`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_code`, `target_code`, `mapping_revision`, `relationship_kind`, `coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups. Exercise the composition with the verified neighboring interfaces `allocation_plan.rs`, `drilldown_plan.rs`, `duplicate_membership.rs`, `membership.rs`, `partition.rs`, `rollup_plan.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

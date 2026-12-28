## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `Share`, `WHOLE` and `ConceptMapping::weighted` in `mappings/mapping.rs`; weights plan and never move money.

<!-- Src Mappings Allocation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation module interfaces, including `allocation_basis.rs`, `coverage.rs`, `validation.rs`, `weight.rs`, `weight_set.rs`. The pinned owner design declares `src/mappings/allocation/mod.rs` at line 557.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

One-to-many or inexact mappings require explicit relationship and completeness. Hierarchy stages cannot double-count a member or make an inferred classification authoritative. Expose only the applicable mapped interfaces: `allocation_basis.rs`, `coverage.rs`, `validation.rs`, `weight.rs`, `weight_set.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `allocation_basis.rs`, `coverage.rs`, `validation.rs`, `weight.rs`, `weight_set.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified source categories and approved crosswalk
   ↓
Src Mappings Allocation module boundary
   ↓
classification consumers and review
~~~

# Scalability

No semantic limit is imposed on eligible mappings / allocation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingIncomplete`, `CycleDetected`, `NonEquivalent`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_code`, `target_code`, `mapping_revision`, `relationship_kind`, `coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups. In a synthetic composition fixture, import each previously qualified child (`allocation_basis.rs`, `coverage.rs`, `validation.rs`, `weight.rs`, `weight_set.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

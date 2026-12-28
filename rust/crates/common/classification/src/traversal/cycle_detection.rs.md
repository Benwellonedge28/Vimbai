## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`find_cycle`: an iterative search that names a loop of broader links when there is one.

| Rule | Where it is tested |
| --- | --- |
| Nothing is broader than itself | `a_tree_has_one_broader_category_a_flat_scheme_none_and_nothing_is_broader_than_itself` in `registry/tests.rs` |

<!-- Classification cycle detection contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the cycle detection contract for Classification `traversal`. The planned target `src/traversal/cycle_detection.rs` appears in the pinned master at source line 484.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

One-to-many or inexact mappings require explicit relationship and completeness. Hierarchy stages cannot double-count a member or make an inferred classification authoritative. For cycle detection, bound the traversal record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
qualified source categories and approved crosswalk
   ↓
Classification cycle detection contract
   ↓
classification consumers and review
~~~

# Scalability

No semantic limit is imposed on eligible cycle detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingIncomplete`, `CycleDetected`, `NonEquivalent`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_code`, `target_code`, `mapping_revision`, `relationship_kind`, `coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups. Verify the cycle detection result tracks its own scoped evidence; an unavailable owner result stays unresolved.

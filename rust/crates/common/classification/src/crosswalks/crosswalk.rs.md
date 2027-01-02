## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`crosswalk` and `project`. A source comes to one target said to be the same (`Settled`), targets with their weights (`Weighted`), targets with no weights or not the same thing (`Unresolved`, none chosen), or `Unmapped`, which is not the same as mapping to nothing. Mappings are followed one step; a chain is never taken as equivalence, and two mappings for one source are refused. `project` puts subjects in target categories only when settled or weighted, so a subject whose source maps to two targets without weights is in neither and its amount is never counted twice (L02). Weights plan; they never move money.

| Rule | Where it is tested |
| --- | --- |
| One source mapped to two targets without weights stays unresolved and is counted in neither (L02) | `one_source_mapped_to_two_targets_without_weights_stays_unresolved_and_is_counted_in_neither` in `crosswalks/crosswalk.rs` |
| An exact mapping settles, a missing one is unmapped, and two for one source are refused | `an_exact_mapping_settles_a_missing_one_is_unmapped_and_two_for_one_source_are_refused` in `crosswalks/crosswalk.rs` |

<!-- Classification crosswalk contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the crosswalk contract for Classification `crosswalks`. The planned target `src/crosswalks/crosswalk.rs` appears in the pinned master at source line 576.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

One-to-many or inexact mappings require explicit relationship and completeness. Hierarchy stages cannot double-count a member or make an inferred classification authoritative. Record direction, source/target editions and mapping kind: exact, narrower, broader, partial or unmapped. An approximate link cannot authorize conversion or duplicated aggregation.

# Integration

~~~text
qualified source categories and approved crosswalk
   ↓
Classification crosswalk contract
   ↓
classification consumers and review
~~~

# Scalability

No semantic limit is imposed on eligible crosswalk work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingIncomplete`, `CycleDetected`, `NonEquivalent`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_code`, `target_code`, `mapping_revision`, `relationship_kind`, `coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups. Verify the crosswalk result tracks its own scoped evidence; an unavailable owner result stays unresolved.

## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`ConceptMapping`: a source category, its targets in one other edition with how each stands to it (`MappingRelation`), the evidence it came from, and weights when the source gives them. A weight is a `Share` in exact millionths, and the shares make exactly one whole. A mapping into its own edition, to nothing, or with no evidence is refused.

| Rule | Where it is tested |
| --- | --- |
| Weights must make one whole, and then each target carries its share | `weights_must_make_one_whole_and_then_each_target_carries_its_share` in `crosswalks/crosswalk.rs` |
| A mapping into its own edition or to nothing is refused | `a_mapping_into_its_own_edition_or_to_nothing_is_refused` in `crosswalks/crosswalk.rs` |

<!-- Classification mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the mapping contract for Classification `mappings`. The planned target `src/mappings/mapping.rs` appears in the pinned master at source line 529.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

One-to-many or inexact mappings require explicit relationship and completeness. Hierarchy stages cannot double-count a member or make an inferred classification authoritative. For mapping, preserve source and target identities and mapping edition. Exact, approximate, partial, ambiguous and unmapped results remain distinguishable.

# Integration

~~~text
qualified source categories and approved crosswalk
   ↓
Classification mapping contract
   ↓
classification consumers and review
~~~

# Scalability

No semantic limit is imposed on eligible mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingIncomplete`, `CycleDetected`, `NonEquivalent`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_code`, `target_code`, `mapping_revision`, `relationship_kind`, `coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups. Verify the mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.

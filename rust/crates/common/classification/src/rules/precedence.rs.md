## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: rules that place subjects in categories wait for a first user.

<!-- Classification precedence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the precedence contract for Classification `rules`. The planned target `src/rules/precedence.rs` appears in the pinned master at source line 602.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

One-to-many or inexact mappings require explicit relationship and completeness. Hierarchy stages cannot double-count a member or make an inferred classification authoritative. Return the approved precedence with authority reference, jurisdiction and effective interval. If valid scopes conflict or evidence is absent, return unresolved rather than choosing a winner.

# Integration

~~~text
qualified source categories and approved crosswalk
   ↓
Classification precedence contract
   ↓
classification consumers and review
~~~

# Scalability

No semantic limit is imposed on eligible precedence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingIncomplete`, `CycleDetected`, `NonEquivalent`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_code`, `target_code`, `mapping_revision`, `relationship_kind`, `coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups. Verify the precedence result tracks its own scoped evidence; an unavailable owner result stays unresolved.

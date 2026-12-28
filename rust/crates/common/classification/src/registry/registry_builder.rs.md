## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`EditionBuilder::build` checks an edition as a whole: one code per category, at most one broader category in a tree, none in a flat scheme, no category broader than itself through others, and links only between categories it holds.

| Rule | Where it is tested |
| --- | --- |
| A tree has one broader category, a flat scheme none, and nothing is broader than itself | `a_tree_has_one_broader_category_a_flat_scheme_none_and_nothing_is_broader_than_itself` in `registry/tests.rs` |

<!-- Classification registry builder contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the registry builder contract for Classification `registry`. The planned target `src/registry/registry_builder.rs` appears in the pinned master at source line 767.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. For registry builder, bound the registry record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
approved catalogue scheme and underlying semantic references
   ↓
Classification registry builder contract
   ↓
classification lookup
~~~

# Scalability

No semantic limit is imposed on eligible registry builder work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes. Verify the registry builder result tracks its own scoped evidence; an unavailable owner result stays unresolved.

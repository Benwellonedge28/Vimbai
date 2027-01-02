## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`SchemeEdition`, `ClassificationRegistry` and `ClassificationReference`. Editions are kept side by side and never changed; a reference names the scheme edition, the category and its code. `qualify` refuses a bare code that more than one scheme holds.

| Rule | Where it is tested |
| --- | --- |
| A code in two schemes is not answered by one of them silently | `a_code_in_two_schemes_is_not_answered_by_one_of_them_silently` in `registry/tests.rs` |

<!-- Classification registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the registry contract for Classification `registry`. The planned target `src/registry/registry.rs` appears in the pinned master at source line 765.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. For registry, bound the registry record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
approved catalogue scheme and underlying semantic references
   ↓
Classification registry contract
   ↓
classification lookup
~~~

# Scalability

No semantic limit is imposed on eligible registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes. Verify the registry result tracks its own scoped evidence; an unavailable owner result stays unresolved.

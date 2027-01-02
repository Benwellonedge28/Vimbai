## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`ClassificationConcept`: identity, code, labels by language, definition and `ConceptStatus`. A label belongs to an edition, so a renamed category keeps its old label in the old edition.

| Rule | Where it is tested |
| --- | --- |
| A renamed category keeps its old label in the old edition | `a_renamed_category_keeps_its_old_label_in_the_old_edition` in `registry/tests.rs` |

<!-- Classification concept contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the concept contract for Classification `concepts`. The planned target `src/concepts/concept.rs` appears in the pinned master at source line 415.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. For concept, bound the concepts record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
approved catalogue scheme and underlying semantic references
   ↓
Classification concept contract
   ↓
classification lookup
~~~

# Scalability

No semantic limit is imposed on eligible concept work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes. Verify the concept result tracks its own scoped evidence; an unavailable owner result stays unresolved.

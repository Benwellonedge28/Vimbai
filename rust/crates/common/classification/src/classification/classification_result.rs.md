## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`classify` and `ClassificationResult`: resolved, several (none chosen), only suggested, or unclassified, each said as itself.

| Rule | Where it is tested |
| --- | --- |
| A suggestion is never taken as settled and unclassified is said | `a_suggestion_is_never_taken_as_settled_and_unclassified_is_said` in `registry/tests.rs` |

<!-- Classification classification result contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the classification result contract for Classification `classification`. The planned target `src/classification/classification_result.rs` appears in the pinned master at source line 504.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Both scheme and edition are part of canonical classification; aliases cannot overwrite stable identity. Declare explicitly when a concept is ambiguous or unknown. For classification result, preserve source and target identities and mapping edition. Exact, approximate, partial, ambiguous and unmapped results remain distinguishable.

# Integration

~~~text
approved catalogue scheme and underlying semantic references
   ↓
Classification classification result contract
   ↓
classification lookup
~~~

# Scalability

No semantic limit is imposed on eligible classification result work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemeUnknown`, `CodeAmbiguous`, `AliasConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_id`, `code_id`, `edition_ref`, `namespace_id`, `alias_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes. Verify the classification result result tracks its own scoped evidence; an unavailable owner result stays unresolved.

## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`find_by_title`: without a body named, a title two bodies use is refused with both.

| Rule | Where it is tested |
| --- | --- |
| Two publishers with one title are not answered by the first (S01) | `two_publishers_with_one_title_are_not_answered_by_the_first` in `registry/tests.rs` |

<!-- Standards lookup contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the lookup contract for Standards `registry`. The planned target `src/registry/lookup.rs` appears in the pinned master at source line 834.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. For lookup, bound the registry record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
verified publisher identity and controlled catalogue records
   ↓
Standards lookup contract
   ↓
standards catalogue and common consumers
~~~

# Scalability

No semantic limit is imposed on eligible lookup work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two different publishers use the same title. Queries without an authority return ambiguity rather than selecting the first result. Verify the lookup result tracks its own scoped evidence; an unavailable owner result stays unresolved.

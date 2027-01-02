## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`StandardsRegistry`, checked as a whole: every issuer, standard and edition named is held, nothing is written twice, and no two editions of one standard apply from the same day. `bundled` holds the IFRS for SMEs Accounting Standard and its three editions, by reference. `with_own` adds a Book's own basis and nothing else. Its first user is the standard a Book reports under, in `rust/crates/platform/books/src/configuration/reporting_standard.rs`.

| Rule | Where it is tested |
| --- | --- |
| A Book may add its own basis and nothing else | `a_book_may_add_its_own_basis_and_nothing_else` in `registry/tests.rs` |

<!-- Standards registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the registry contract for Standards `registry`. The planned target `src/registry/registry.rs` appears in the pinned master at source line 830.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. For registry, bound the registry record to its stable identifier, edition and explicit scope. Unknown and missing source data cannot become authoritative defaults.

# Integration

~~~text
verified publisher identity and controlled catalogue records
   ↓
Standards registry contract
   ↓
standards catalogue and common consumers
~~~

# Scalability

No semantic limit is imposed on eligible registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two different publishers use the same title. Queries without an authority return ambiguity rather than selecting the first result. Verify the registry result tracks its own scoped evidence; an unavailable owner result stays unresolved.

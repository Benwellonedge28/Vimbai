## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is plain reads in `registry/registry.rs`; an index is not needed at the sizes held.

<!-- Standards jurisdiction index contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the jurisdiction index contract for Standards `registry/indexes`. The planned target `src/registry/indexes/jurisdiction_index.rs` appears in the pinned master at source line 844.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. For jurisdiction index, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

# Integration

~~~text
verified publisher identity and controlled catalogue records
   ↓
Standards jurisdiction index contract
   ↓
standards catalogue and common consumers
~~~

# Scalability

No semantic limit is imposed on eligible jurisdiction index work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two different publishers use the same title. Queries without an authority return ambiguity rather than selecting the first result. Verify the jurisdiction index result tracks its own scoped evidence; an unavailable owner result stays unresolved.

## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`AdoptionRecord` and `AdoptionMethod`: who adopted which edition for which place, when, and from when it applies there. It never applies there before that day. No adoption is bundled: which place adopted which edition waits for a source.

| Rule | Where it is tested |
| --- | --- |
| Adopted is not applicable | `an_edition_published_in_june_adopted_in_july_and_applying_in_august_is_not_used_in_july` in `registry/tests.rs` |

<!-- Standards adoption record contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the adoption record contract for Standards `adoption`. The planned target `src/adoption/adoption_record.rs` appears in the pinned master at source line 583.

# Does not own

This file does not own regulation, approval or verification of legal compliance, copyrighted source text, Accounting recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Publication, adoption, precedence and applicability are separate. Pin effective and knowledge times; do not infer statutory obligation or rewrite a prior close. For adoption record, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

# Integration

~~~text
approved adoption decision and source publication edition
   ↓
Standards adoption record contract
   ↓
applicability lookup and policy review
~~~

# Scalability

No semantic limit is imposed on eligible adoption record work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApplicabilityUnresolved`, `EditionConflict`, `AdoptionMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `edition_id`, `publication_ref`, `valid_from`, `recorded_at`, `precedence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An amendment is published in June, adopted in July and applies in August. A July historical report retains the earlier edition, and a reader cannot infer applicability before August. Verify the adoption record result tracks its own scoped evidence; an unavailable owner result stays unresolved.

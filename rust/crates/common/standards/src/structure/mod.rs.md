## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user names a standard and edition on a report, and needs none of this; requirements, conformance and amendments wait for a standard whose requirements may be held, which waits on permission from its publisher.

<!-- Src Structure interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `annex.rs`, `appendix.rs`, `chapter.rs`, `clause.rs`, `document_structure.rs`, `figure_reference.rs`, `footnote_reference.rs`, `paragraph.rs`, `part.rs`, `section.rs`, `structural_locator.rs`, `subclause.rs`, `table_reference.rs`. The pinned owner design declares `src/structure/mod.rs` at line 453.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A reference identifies a publication and edition; name similarity or catalogue presence is not authority or adoption. Keep absent and ambiguous IDs distinct. Expose only the applicable mapped interfaces: `annex.rs`, `appendix.rs`, `chapter.rs`, `clause.rs`, `document_structure.rs`, `figure_reference.rs`, `footnote_reference.rs`, `paragraph.rs`, `part.rs`, `section.rs`, `structural_locator.rs`, `subclause.rs`, `table_reference.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `annex.rs`, `appendix.rs`, `chapter.rs`, `clause.rs`, `document_structure.rs`, `figure_reference.rs`, `footnote_reference.rs`, `paragraph.rs`, `part.rs`, `section.rs`, `structural_locator.rs`, `subclause.rs`, `table_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified publisher identity and controlled catalogue records
   ↓
Src Structure interface composition
   ↓
standards catalogue and common consumers
~~~

# Scalability

No semantic limit is imposed on eligible structure module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityUnverified`, `UnknownEdition`, `AmbiguousReference`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `authority_ref`, `standard_id`, `edition_ref`, `semantic_owner`, `reference_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two different publishers use the same title. Queries without an authority return ambiguity rather than selecting the first result. For this module, compare closure over `annex.rs`, `appendix.rs`, `chapter.rs`, `clause.rs`, `document_structure.rs`, `figure_reference.rs`, `footnote_reference.rs`, `paragraph.rs`, `part.rs`, `section.rs`, `structural_locator.rs`, `subclause.rs`, `table_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

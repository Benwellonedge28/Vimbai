## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: sorting by language waits for the Unicode choice; no financial order depends on it.

<!-- Src Collation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accent_handling.rs`, `case_order.rs`, `collator.rs`, `comparison.rs`, `configuration.rs`, `numeric_order.rs`, `sort_key.rs`, `strength.rs`, `tailoring.rs`. The pinned owner design declares `src/collation/mod.rs` at line 1057.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Operate on an editioned display/search view, keeping original scalars, ranges and provenance. Neither collation nor normalization authorizes identity joins. Export the declared local interfaces: `accent_handling.rs`, `case_order.rs`, `collator.rs`, `comparison.rs`, `configuration.rs`, `numeric_order.rs`, `search/`, `sort_key.rs`, `strength.rs`, `tailoring.rs`, `versioning/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `accent_handling.rs`, `case_order.rs`, `collator.rs`, `comparison.rs`, `configuration.rs`, `numeric_order.rs`, `sort_key.rs`, `strength.rs`, `tailoring.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original text and a qualified profile
   ↓
Src Collation interface composition
   ↓
presentation, search and accessibility views
~~~

# Scalability

No semantic limit is imposed on valid collation public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Original text fidelity (NotRun). Precomposed and decomposed “é” may compare equal in a versioned search view; each original sequence, logical order and span remain recoverable; comparison does not join identities. For this module, compare closure over `accent_handling.rs`, `case_order.rs`, `collator.rs`, `comparison.rs`, `configuration.rs`, `numeric_order.rs`, `sort_key.rs`, `strength.rs`, `tailoring.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

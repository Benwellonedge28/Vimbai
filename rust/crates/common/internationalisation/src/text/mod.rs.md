## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet.

<!-- Src Text interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `annotated.rs`, `comparison.rs`, `language_runs.rs`, `line_endings.rs`, `multilingual.rs`, `normalised.rs`, `original.rs`, `punctuation.rs`, `representation.rs`, `script_runs.rs`, `transformations.rs`, `whitespace.rs`. The pinned owner design declares `src/text/mod.rs` at line 972.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Operate on an editioned display/search view, keeping original scalars, ranges and provenance. Neither collation nor normalization authorizes identity joins. Export the declared local interfaces: `annotated.rs`, `comparison.rs`, `language_runs.rs`, `line_endings.rs`, `multilingual.rs`, `normalised.rs`, `original.rs`, `punctuation.rs`, `representation.rs`, `script_runs.rs`, `transformations.rs`, `whitespace.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `annotated.rs`, `comparison.rs`, `language_runs.rs`, `line_endings.rs`, `multilingual.rs`, `normalised.rs`, `original.rs`, `punctuation.rs`, `representation.rs`, `script_runs.rs`, `transformations.rs`, `whitespace.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original text and a qualified profile
   ↓
Src Text interface composition
   ↓
presentation, search and accessibility views
~~~

# Scalability

No semantic limit is imposed on valid text public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Original text fidelity (NotRun). Precomposed and decomposed “é” may compare equal in a versioned search view; each original sequence, logical order and span remain recoverable; comparison does not join identities. For this module, compare closure over `annotated.rs`, `comparison.rs`, `language_runs.rs`, `line_endings.rs`, `multilingual.rs`, `normalised.rs`, `original.rs`, `punctuation.rs`, `representation.rs`, `script_runs.rs`, `transformations.rs`, `whitespace.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

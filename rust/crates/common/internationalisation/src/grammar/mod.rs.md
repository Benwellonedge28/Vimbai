## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: plural and gender forms wait for a first user.

<!-- Src Grammar interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `agreement.rs`, `features.rs`, `grammatical_case.rs`, `grammatical_gender.rs`, `grammatical_number.rs`, `noun_classes.rs`. The pinned owner design declares `src/grammar/mod.rs` at line 1153.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Select linguistic variants from declared operands and pinned rules. A grammatical numeral or performed inflection does not modify the exact value behind it. Export the declared local interfaces: `agreement.rs`, `features.rs`, `grammatical_case.rs`, `grammatical_gender.rs`, `grammatical_number.rs`, `inflection/`, `noun_classes.rs`, `pluralisation/`, `validation/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `agreement.rs`, `features.rs`, `grammatical_case.rs`, `grammatical_gender.rs`, `grammatical_number.rs`, `noun_classes.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original text and a qualified profile
   ↓
Src Grammar interface composition
   ↓
presentation, search and accessibility views
~~~

# Scalability

No semantic limit is imposed on valid grammar public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Original text fidelity (NotRun). Precomposed and decomposed “é” may compare equal in a versioned search view; each original sequence, logical order and span remain recoverable; comparison does not join identities. For this module, compare closure over `agreement.rs`, `features.rs`, `grammatical_case.rs`, `grammatical_gender.rs`, `grammatical_number.rs`, `noun_classes.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

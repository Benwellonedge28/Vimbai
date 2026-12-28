## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: no language held is written right to left.

<!-- Validation scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **validation** for `internationalisation/directionality`. Planned target `src/directionality/validation.rs` appears in the [pinned design](../../INTERNATIONALISATION-DESIGN.md) at source line 1032; no existing source is replaced. The pinned owner design declares `src/directionality/validation.rs` at line 1032.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Operate on an editioned display/search view, keeping original scalars, ranges and provenance. Neither collation nor normalization authorizes identity joins. Check validation without effects; identify the rejected element, compatible edition and reason before promotion.

# Integration

~~~text
original text and a qualified profile
   ↓
Validation scoped contract
   ↓
presentation, search and accessibility views
~~~

# Scalability

No semantic limit is imposed on valid validation inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Original text fidelity (NotRun). Precomposed and decomposed “é” may compare equal in a versioned search view; each original sequence, logical order and span remain recoverable; comparison does not join identities. File-specific observation to verify: Check validation without effects; identify the rejected element, compatible edition and reason before promotion. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.

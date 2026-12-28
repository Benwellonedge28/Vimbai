## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: sorting by language waits for the Unicode choice; no financial order depends on it.

<!-- Internationalisation token comparison contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **token comparison** for `internationalisation/collation/search`. Planned target `src/collation/search/token_comparison.rs` appears in the pinned design at source line 1072; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Operate on an editioned display/search view, keeping original scalars, ranges and provenance. Neither collation nor normalization authorizes identity joins. Carry token comparison as a typed element of the collation / search boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
original text and a qualified profile
   ↓
Internationalisation token comparison contract
   ↓
presentation, search and accessibility views
~~~

# Scalability

No semantic limit is imposed on valid token comparison inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Original text fidelity (NotRun).** Precomposed and decomposed “é” may compare equal in a versioned search view; each original sequence, logical order and span remain recoverable; comparison does not join identities. Verify the token comparison result tracks its own scoped evidence; an unavailable owner result stays unresolved.

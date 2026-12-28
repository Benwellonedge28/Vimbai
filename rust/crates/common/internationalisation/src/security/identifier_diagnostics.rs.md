## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: look-alike letters and hidden direction marks wait for the Unicode choice.

<!-- Internationalisation identifier diagnostics contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **identifier diagnostics** for `internationalisation/security`. Planned target `src/security/identifier_diagnostics.rs` appears in the pinned design at source line 1991; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Expose bounded diagnostic evidence about text handling without silently altering protected values or treating display equality as authorization. Carry identifier diagnostics as a typed element of the security boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
original text and a qualified profile
   ↓
Internationalisation identifier diagnostics contract
   ↓
presentation, search and accessibility views
~~~

# Scalability

No semantic limit is imposed on valid identifier diagnostics inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by original scalar sequence, explicit span unit and algorithm edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: use checked spans and bounded transformations; do not expose sensitive text in diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `InvalidEncoding`, `InvalidSpan`, `UnsupportedRule`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourceTextRef`, `rangeUnit`, `span`, `datasetEdition`, `algorithmEdition`, `derivedView`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Original text fidelity (NotRun).** Precomposed and decomposed “é” may compare equal in a versioned search view; each original sequence, logical order and span remain recoverable; comparison does not join identities. Verify the identifier diagnostics result tracks its own scoped evidence; an unavailable owner result stays unresolved.

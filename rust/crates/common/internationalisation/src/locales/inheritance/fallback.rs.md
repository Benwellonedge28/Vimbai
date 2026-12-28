## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`chain`: a language and its fallbacks, nearest first.

<!-- Fallback in internationalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the fallback rule and qualification boundary within locales. The pinned owner design declares `src/locales/inheritance/fallback.rs` at line 799.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Apply explicit profile and fallback precedence with a trace; an unsupported user preference cannot silently select a different authoritative value. Keep fallback candidates stable under input permutation; absence and equally qualified candidates must be distinguishable. Locale L child lacks a presentation pattern; inherited parent value is labelled with origin and edition. A missing parent does not silently choose an unrelated locale.

# Integration

~~~text
preferences and registered locale data
   ↓
Fallback in internationalisation
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid fallback inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Locale L child lacks a presentation pattern; inherited parent value is labelled with origin and edition. A missing parent does not silently choose an unrelated locale.

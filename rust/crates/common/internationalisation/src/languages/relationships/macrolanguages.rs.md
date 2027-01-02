## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: a language is a `LocaleDefinition`; names of languages in other languages wait for a first user.

<!-- Internationalisation macrolanguages contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **macrolanguages** for `internationalisation/languages/relationships`. Planned target `src/languages/relationships/macrolanguages.rs` appears in the pinned design at source line 643; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Treat canonical tag, original spelling, alias, variety and historical status as distinct; resolve against a pinned dataset, preserving unknown or conflicting values. Carry macrolanguages as a typed element of the languages / relationships boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
preferences and registered locale data
   ↓
Internationalisation macrolanguages contract
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid macrolanguages inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Locale negotiation (NotRun).** An explicit supported locale supersedes defaults. An unsupported request records configured fallback with a trace; a fallback cycle blocks deployment. Verify the macrolanguages result tracks its own scoped evidence; an unavailable owner result stays unresolved.

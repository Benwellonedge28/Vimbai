## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`LocaleDefinition` (tag, its name in itself, its fallback, how it writes numbers), `NumberSymbols` (decimal point, group separator, minus, group sizes such as 3 then 2, the fewest digits before grouping) and `CodePlacement`.

<!-- Internationalisation definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **definition** for `internationalisation/locales`. Planned target `src/locales/definition.rs` appears in the pinned design at source line 789; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply explicit profile and fallback precedence with a trace; an unsupported user preference cannot silently select a different authoritative value. Carry definition as a typed element of the locales boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
preferences and registered locale data
   ↓
Internationalisation definition contract
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid definition inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Locale negotiation (NotRun).** An explicit supported locale supersedes defaults. An unsupported request records configured fallback with a trace; a fallback cycle blocks deployment. Verify the definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.

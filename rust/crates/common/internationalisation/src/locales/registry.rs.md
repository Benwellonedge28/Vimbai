## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`LocaleRegistry`, checked as a whole: one first language, every fallback held, no loop, and every language able to write a number. `bundled` holds English, French, Portuguese and Spanish, with India's English, Canada's French, Portugal's Portuguese and Mexico's Spanish, whose numbers are written differently. A language not held is an error; falling back is a choice the caller makes.

| Rule | Where it is tested |
| --- | --- |
| A language that falls back to itself through others is refused | `a_language_that_falls_back_to_itself_through_others_is_refused` in `locales/registry.rs` |
| A language not held is an error, and a region writes numbers its own way or its parent's | `a_language_not_held_is_an_error_and_a_region_writes_numbers_its_own_way_or_its_parents` in `locales/registry.rs` |

<!-- Internationalisation registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **registry** for `internationalisation/locales`. Planned target `src/locales/registry.rs` appears in the pinned design at source line 791; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply explicit profile and fallback precedence with a trace; an unsupported user preference cannot silently select a different authoritative value. Carry registry as a typed element of the locales boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
preferences and registered locale data
   ↓
Internationalisation registry contract
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid registry inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Locale negotiation (NotRun).** An explicit supported locale supersedes defaults. An unsupported request records configured fallback with a trace; a fallback cycle blocks deployment. Verify the registry result tracks its own scoped evidence; an unavailable owner result stays unresolved.

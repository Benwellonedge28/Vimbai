## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`negotiate`: the first language asked for that is held, or its shorter form, or the fallback the caller names, with a trace of every step. With no fallback named nothing is chosen, and the system's own language is never used.

| Rule | Where it is tested |
| --- | --- |
| A language asked for and held is used before any default | `a_language_asked_for_and_held_is_used_before_any_default` in `tests/conformance/locale_resolution.rs` |
| A region not held falls to its language and says so | `a_region_not_held_falls_to_its_language_and_says_so` in `tests/conformance/locale_resolution.rs` |
| Nothing held uses the named fallback with a trace, and with none named nothing is chosen | `nothing_held_uses_the_named_fallback_with_a_trace_and_with_none_named_nothing_is_chosen` in `tests/conformance/locale_resolution.rs` |

<!-- Internationalisation matching contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **matching** for `internationalisation/negotiation`. Planned target `src/negotiation/matching.rs` appears in the pinned design at source line 871; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply explicit profile and fallback precedence with a trace; an unsupported user preference cannot silently select a different authoritative value. Keep matching candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

# Integration

~~~text
preferences and registered locale data
   ↓
Internationalisation matching contract
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid matching inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Locale negotiation (NotRun).** An explicit supported locale supersedes defaults. An unsupported request records configured fallback with a trace; a fallback cycle blocks deployment. Verify the matching result tracks its own scoped evidence; an unavailable owner result stays unresolved.

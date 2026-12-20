<!-- Internationalisation identifier contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **identifier** for `internationalisation/locales`. Planned target `src/locales/identifier.rs` appears in the pinned design at source line 788; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply explicit profile and fallback precedence with a trace; an unsupported user preference cannot silently select a different authoritative value. Validate identifier in its namespace and edition; compare qualified references rather than bare labels.

# Integration

~~~text
preferences and registered locale data
   ↓
Internationalisation identifier contract
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid identifier inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Locale negotiation (NotRun).** An explicit supported locale supersedes defaults. An unsupported request records configured fallback with a trace; a fallback cycle blocks deployment. Verify the identifier result tracks its own scoped evidence; an unavailable owner result stays unresolved.

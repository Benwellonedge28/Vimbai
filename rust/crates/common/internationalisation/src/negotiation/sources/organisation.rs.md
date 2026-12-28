## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is the list of tags the caller gives `negotiate`; the app gives the person's choice, then the phone's language.

<!-- Internationalisation organisation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **organisation** for `internationalisation/negotiation/sources`. Planned target `src/negotiation/sources/organisation.rs` appears in the pinned design at source line 879; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Apply explicit profile and fallback precedence with a trace; an unsupported user preference cannot silently select a different authoritative value. Carry organisation as a typed element of the negotiation / sources boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
preferences and registered locale data
   ↓
Internationalisation organisation contract
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid organisation inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Locale negotiation (NotRun).** An explicit supported locale supersedes defaults. An unsupported request records configured fallback with a trace; a fallback cycle blocks deployment. Verify the organisation result tracks its own scoped evidence; an unavailable owner result stays unresolved.

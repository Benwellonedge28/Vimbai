## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet.

<!-- Spoken number patterns in internationalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the spoken number patterns rule and qualification boundary within accessibility. The pinned owner design declares `src/accessibility/spoken_number_patterns.rs` at line 1713.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Render user-supplied presentation fields without guessing missing parts, asserting a legal name, geocoding or silently changing the underlying record. Keep spoken number patterns separate from canonical identity, retaining profile edition, input origin and ambiguity. In an explicitly supplied locale fixture, 0.05 renders its two fractional digits without becoming 0.5. Preserve the original exact value and configured speaking basis.

# Integration

~~~text
supplied values and validated language resources
   ↓
Spoken number patterns in internationalisation
   ↓
localized document or user interface
~~~

# Scalability

No semantic limit is imposed on valid spoken number patterns inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** In an explicitly supplied locale fixture, 0.05 renders its two fractional digits without becoming 0.5. Preserve the original exact value and configured speaking basis.

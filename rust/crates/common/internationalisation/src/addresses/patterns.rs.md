## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: addresses are shown as given.

<!-- Patterns in internationalisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the patterns rule and qualification boundary within addresses. The pinned owner design declares `src/addresses/patterns.rs` at line 1667.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting.

# Invariants

Render user-supplied presentation fields without guessing missing parts, asserting a legal name, geocoding or silently changing the underlying record. Keep patterns separate from canonical identity, retaining profile edition, input origin and ambiguity. A synthetic locale placing postal code before city renders those fields in that order, but a missing postal code is omitted visibly rather than fabricated.

# Integration

~~~text
supplied values and validated language resources
   ↓
Patterns in internationalisation
   ↓
localized document or user interface
~~~

# Scalability

No semantic limit is imposed on valid patterns inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** A synthetic locale placing postal code before city renders those fields in that order, but a missing postal code is omitted visibly rather than fabricated.

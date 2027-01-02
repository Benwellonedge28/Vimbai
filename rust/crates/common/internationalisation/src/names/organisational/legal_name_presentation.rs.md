## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: people's names are shown as given.

<!-- Internationalisation legal name presentation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **legal name presentation** for `internationalisation/names/organisational`. Planned target `src/names/organisational/legal_name_presentation.rs` appears in the pinned design at source line 1643; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Render user-supplied presentation fields without guessing missing parts, asserting a legal name, geocoding or silently changing the underlying record. Keep legal name presentation separate from canonical identity, retaining profile edition, input origin and ambiguity.

# Integration

~~~text
supplied values and validated language resources
   ↓
Internationalisation legal name presentation contract
   ↓
localized document or user interface
~~~

# Scalability

No semantic limit is imposed on valid legal name presentation inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Messages and names (NotRun).** An incompatible placeholder schema blocks rendering instead of changing exact arguments. A mononym and partial address render only supplied fields. Verify the legal name presentation result tracks its own scoped evidence; an unavailable owner result stays unresolved.

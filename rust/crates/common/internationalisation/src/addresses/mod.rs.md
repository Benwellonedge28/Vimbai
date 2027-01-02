## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: addresses are shown as given.

<!-- Src Addresses interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `formatting.rs`, `incomplete_addresses.rs`, `international_presentation.rs`, `line_order.rs`, `patterns.rs`, `postal_presentation.rs`, `rural_presentation.rs`, `script_preferences.rs`, `validation.rs`. The pinned owner design declares `src/addresses/mod.rs` at line 1665.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Render user-supplied presentation fields without guessing missing parts, asserting a legal name, geocoding or silently changing the underlying record. Export the declared local interfaces: `formatting.rs`, `incomplete_addresses.rs`, `international_presentation.rs`, `line_order.rs`, `patterns.rs`, `postal_presentation.rs`, `presentation_fields.rs`, `rural_presentation.rs`, `script_preferences.rs`, `validation.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `formatting.rs`, `incomplete_addresses.rs`, `international_presentation.rs`, `line_order.rs`, `patterns.rs`, `postal_presentation.rs`, `rural_presentation.rs`, `script_preferences.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
supplied values and validated language resources
   ↓
Src Addresses interface composition
   ↓
localized document or user interface
~~~

# Scalability

No semantic limit is imposed on valid addresses public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Messages and names (NotRun). An incompatible placeholder schema blocks rendering instead of changing exact arguments. A mononym and partial address render only supplied fields. For this module, compare closure over `formatting.rs`, `incomplete_addresses.rs`, `international_presentation.rs`, `line_order.rs`, `patterns.rs`, `postal_presentation.rs`, `rural_presentation.rs`, `script_preferences.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

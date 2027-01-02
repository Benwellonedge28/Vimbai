## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: a language is a `LocaleDefinition`; names of languages in other languages wait for a first user.

<!-- Src Languages interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aliases.rs`, `autonyms.rs`, `coverage.rs`, `definition.rs`, `exonyms.rs`, `metadata.rs`, `registry.rs`, `status.rs`. The pinned owner design declares `src/languages/mod.rs` at line 631.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Treat canonical tag, original spelling, alias, variety and historical status as distinct; resolve against a pinned dataset, preserving unknown or conflicting values. Export the declared local interfaces: `aliases.rs`, `autonyms.rs`, `coverage.rs`, `custom/`, `definition.rs`, `exonyms.rs`, `historical/`, `metadata.rs`, `registry.rs`, `relationships/`, `resolution/`, `status.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `aliases.rs`, `autonyms.rs`, `coverage.rs`, `definition.rs`, `exonyms.rs`, `metadata.rs`, `registry.rs`, `status.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
preferences and registered locale data
   ↓
Src Languages interface composition
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid languages public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Locale negotiation (NotRun). An explicit supported locale supersedes defaults. An unsupported request records configured fallback with a trace; a fallback cycle blocks deployment. For this module, compare closure over `aliases.rs`, `autonyms.rs`, `coverage.rs`, `definition.rs`, `exonyms.rs`, `metadata.rs`, `registry.rs`, `status.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

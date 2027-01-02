## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is the list of tags the caller gives `negotiate`; the app gives the person's choice, then the phone's language.

<!-- Src Negotiation Sources interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `device.rs`, `document.rs`, `explicit.rs`, `organisation.rs`, `protocol.rs`, `user.rs`. The pinned owner design declares `src/negotiation/sources/mod.rs` at line 875.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Apply explicit profile and fallback precedence with a trace; an unsupported user preference cannot silently select a different authoritative value. Export the declared local interfaces: `device.rs`, `document.rs`, `explicit.rs`, `organisation.rs`, `protocol.rs`, `user.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `device.rs`, `document.rs`, `explicit.rs`, `organisation.rs`, `protocol.rs`, `user.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
preferences and registered locale data
   ↓
Src Negotiation Sources interface composition
   ↓
localized presentation
~~~

# Scalability

No semantic limit is imposed on valid negotiation / sources public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by explicit preference and approved fallback ranking. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound chains, detect cycles and exclude private device preferences from diagnostics. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnsupportedLocale`, `InheritanceCycle`, `AmbiguousLocale`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `sourcePreference`, `originalTag`, `canonicalTag`, `datasetEdition`, `resolutionTrace`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Locale negotiation (NotRun). An explicit supported locale supersedes defaults. An unsupported request records configured fallback with a trace; a fallback cycle blocks deployment. For this module, compare closure over `device.rs`, `document.rs`, `explicit.rs`, `organisation.rs`, `protocol.rs`, `user.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.

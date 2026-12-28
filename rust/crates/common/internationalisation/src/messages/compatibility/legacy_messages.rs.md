## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is nothing yet: there are no older messages to carry over.

<!-- Internationalisation legacy messages contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **legacy messages** for `internationalisation/messages/compatibility`. Planned target `src/messages/compatibility/legacy_messages.rs` appears in the pinned design at source line 1458; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Render only validated typed arguments and approved catalogue entries with provenance; no expression execution, hidden writes or changes to identifiers. Compare original and resolved legacy messages representations. Halt on semantic loss and retain original historic evidence.

# Integration

~~~text
supplied values and validated language resources
   ↓
Internationalisation legacy messages contract
   ↓
localized document or user interface
~~~

# Scalability

No semantic limit is imposed on valid legacy messages inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Messages and names (NotRun).** An incompatible placeholder schema blocks rendering instead of changing exact arguments. A mononym and partial address render only supplied fields. Verify the legacy messages result tracks its own scoped evidence; an unavailable owner result stays unresolved.

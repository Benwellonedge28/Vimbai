## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`render`: the message in the language asked or its nearest fallback, saying which; amounts in the language's writing. A value the message needs and was not given stops it: an amount is never shown as nothing or zero.

| Rule | Where it is tested |
| --- | --- |
| A message is written in the language asked with the amount in its writing | `a_message_is_written_in_the_language_asked_with_the_amount_in_its_writing` in `tests/interoperability/message_catalogues.rs` |
| A missing amount stops the message rather than showing zero | `a_missing_amount_stops_the_message_rather_than_showing_zero` in `tests/interoperability/message_catalogues.rs` |

<!-- Internationalisation resolution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **resolution** for `internationalisation/messages`. Planned target `src/messages/resolution.rs` appears in the pinned design at source line 1442; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Render only validated typed arguments and approved catalogue entries with provenance; no expression execution, hidden writes or changes to identifiers. Keep resolution candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

# Integration

~~~text
supplied values and validated language resources
   ↓
Internationalisation resolution contract
   ↓
localized document or user interface
~~~

# Scalability

No semantic limit is imposed on valid resolution inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Messages and names (NotRun).** An incompatible placeholder schema blocks rendering instead of changing exact arguments. A mononym and partial address render only supplied fields. Verify the resolution result tracks its own scoped evidence; an unavailable owner result stays unresolved.

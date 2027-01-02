## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is nothing, on purpose: an amount is shown with its code, because a symbol such as `$` names many currencies.

<!-- Internationalisation currency symbols contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **currency symbols** for `internationalisation/formatting/monetary`. Planned target `src/formatting/monetary/currency_symbols.rs` appears in the pinned design at source line 1274; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Format only a typed input using explicit locale and purpose. Keep display/range endpoints outside any financial, measurement, date or identifier mutation path. Keep currency symbols separate from canonical identity, retaining profile edition, input origin and ambiguity.

# Integration

~~~text
typed value or original candidate text
   ↓
Internationalisation currency symbols contract
   ↓
presentation and domain review
~~~

# Scalability

No semantic limit is imposed on valid currency symbols inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by exact input and qualified locale, currency or unit. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound parser tokens and output allocation; no silent truncation or partial strict success. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `AmbiguousInput`, `InvalidSyntax`, `UnsupportedPrecision`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `inputKind`, `exactValueRef`, `localeSnapshot`, `sourceSpan`, `evidenceRef`, `status`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Exact presentation and parsing (NotRun).** Format 123456789012345678901.550001 under two fixture locales. Canonical bytes are identical. Ambiguous locale or currency gives candidates; trailing unconsumed content fails strict parsing. Verify the currency symbols result tracks its own scoped evidence; an unavailable owner result stays unresolved.

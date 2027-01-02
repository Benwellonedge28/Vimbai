## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: dates, amounts with codes and measurements are not read from text yet.

<!-- Internationalisation unit candidates contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **unit candidates** for `internationalisation/parsing/measurements`. Planned target `src/parsing/measurements/unit_candidates.rs` appears in the pinned design at source line 1383; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Return an inspectable parse candidate or typed issue. Require full consumption and explicit selection when multiple meanings remain; successful parse is not approval. Carry unit candidates as a typed element of the parsing / measurements boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
typed value or original candidate text
   ↓
Internationalisation unit candidates contract
   ↓
presentation and domain review
~~~

# Scalability

No semantic limit is imposed on valid unit candidates inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by exact input and qualified locale, currency or unit. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound parser tokens and output allocation; no silent truncation or partial strict success. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `AmbiguousInput`, `InvalidSyntax`, `UnsupportedPrecision`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `inputKind`, `exactValueRef`, `localeSnapshot`, `sourceSpan`, `evidenceRef`, `status`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Exact presentation and parsing (NotRun).** Format 123456789012345678901.550001 under two fixture locales. Canonical bytes are identical. Ambiguous locale or currency gives candidates; trailing unconsumed content fails strict parsing. Verify the unit candidates result tracks its own scoped evidence; an unavailable owner result stays unresolved.

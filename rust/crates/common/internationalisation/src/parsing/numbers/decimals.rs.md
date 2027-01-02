## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`read_number`: strict, every character read, separators only in their places. `read_in_any` answers only when every language held reads the text as one number, so `1,234` is refused with both readings.

| Rule | Where it is tested |
| --- | --- |
| One comma two three four needs a language | `one_comma_two_three_four_needs_a_language` in `tests/financial_presentation/ambiguous_amounts.rs` |
| A misplaced separator or anything left over is refused | `a_misplaced_separator_or_anything_left_over_is_refused` in `tests/financial_presentation/ambiguous_amounts.rs` |
| The same amount written in English and in Portuguese reads as one amount | `the_same_amount_written_in_english_and_in_portuguese_reads_as_one_amount` in `tests/financial_presentation/monetary_roundtrip.rs` |
| A minus reads back as the same negative amount | `a_minus_sign_reads_back_as_the_same_negative_amount_and_minus_nothing_is_nothing` in `tests/financial_presentation/negative_amounts.rs` |

<!-- Internationalisation decimals contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **decimals** for `internationalisation/parsing/numbers`. Planned target `src/parsing/numbers/decimals.rs` appears in the pinned design at source line 1363; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Return an inspectable parse candidate or typed issue. Require full consumption and explicit selection when multiple meanings remain; successful parse is not approval. Carry decimals as a typed element of the parsing / numbers boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
typed value or original candidate text
   ↓
Internationalisation decimals contract
   ↓
presentation and domain review
~~~

# Scalability

No semantic limit is imposed on valid decimals inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by exact input and qualified locale, currency or unit. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound parser tokens and output allocation; no silent truncation or partial strict success. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `AmbiguousInput`, `InvalidSyntax`, `UnsupportedPrecision`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `inputKind`, `exactValueRef`, `localeSnapshot`, `sourceSpan`, `evidenceRef`, `status`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Exact presentation and parsing (NotRun).** Format 123456789012345678901.550001 under two fixture locales. Canonical bytes are identical. Ambiguous locale or currency gives candidates; trailing unconsumed content fails strict parsing. Verify the decimals result tracks its own scoped evidence; an unavailable owner result stays unresolved.

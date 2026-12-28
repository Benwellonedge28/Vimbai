## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`format_number` with `Places`: every digit, at least so many places (zeros added, trailing zeros left off, nothing else), or rounded for show half away from zero with `dropped` set. The figure itself never changes.

| Rule | Where it is tested |
| --- | --- |
| A tiny number is written and read back unchanged in every language | `a_tiny_number_is_written_and_read_back_unchanged_in_every_language` in `tests/financial_presentation/exact_decimals.rs` |
| A number rounded for show is marked shortened and left as it was | `a_number_rounded_for_show_is_marked_shortened_and_left_as_it_was` in `tests/financial_presentation/display_precision.rs` |
| Trailing zeros past the places are left off and nothing else is | `trailing_zeros_past_the_places_are_left_off_and_nothing_else_is` in `tests/financial_presentation/display_precision.rs` |

<!-- Internationalisation decimals contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **decimals** for `internationalisation/formatting/numbers`. Planned target `src/formatting/numbers/decimals.rs` appears in the pinned design at source line 1264; no existing source is replaced.

# Does not own

This file does not own canonical Money, currency or unit definitions, jurisdiction, authentication, business records or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Format only a typed input using explicit locale and purpose. Keep display/range endpoints outside any financial, measurement, date or identifier mutation path. Carry decimals as a typed element of the formatting / numbers boundary; distinguish absent data, explicit values and failed qualification.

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

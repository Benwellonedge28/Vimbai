# compatibility/legacy_decimal_text.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The amount is exact and the old text is kept letter for letter (LDT-01 to LDT-04) | `the_amount_is_exact_and_the_old_text_is_kept` |
| Nothing unreadable becomes zero, and an enormous exponent is refused at once (LDT-05, LDT-06) | `nothing_unreadable_becomes_zero` |

LDT-07, on journal amounts that are already stored, is done when Ledger Core moves over.

Design only. The Rust file does not exist and every test is **NotRun**. Required by FC-106 in
[RECONCILED-REQUIREMENTS.md](../../RECONCILED-REQUIREMENTS.md). It replaces the planned `legacy_float.rs`: see "How the two halves
fit together" in [COMMON-DESIGN.md](../../COMMON-DESIGN.md).

## Purpose and scope

Read an old amount from its **original text** and keep that text. `1.00` and `1` are the same amount but not the same bytes, and
old hashes were taken over the bytes.

It also takes over what `legacy_float.rs` was to do: accept old records whose numbers were written by a binary float, without using
a float to read them. `legacy_decimal.rs` decides what a value means under a named old format; this file handles its text.

## Interface (names provisional)

`parse_legacy_decimal_text(text, format, budget) -> Result<LegacyDecimal, ConversionError>`

`LegacyDecimal` holds the exact `Money`, the untouched original text, the format it was read under, and whether the text is known to
be the original source or was printed from a float.

## Rules

- Input is text, never a number type. JSON must be read so that the digits survive; once a parser has made an `f64`, the original
  is lost and this file must not be given a reprint of it as if it were the original.
- Accept only the grammar of the named format, including an exponent where that format wrote one. Refuse NaN and infinity.
- Text printed from a float converts exactly **as printed** and is marked as such. The amount the user first typed is unknown, and
  nothing may claim to have recovered it.
- Missing, null, empty and zero stay four different outcomes. Nothing becomes zero by default.
- Check the exponent against the budget before expanding it, so `1e999999999` cannot exhaust memory.
- Writing always uses the current format. This file only reads.

Errors: `UnknownFormat`, `Malformed`, `NotFinite`, `Missing`, `BudgetExhausted`. Errors give the position, not the amount.

## Needs first

`numeric/decimal/parsing.rs`, `encoding/canonical/decimal.rs`, `validation/resource_budget.rs`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| LDT-01 | `1.00` | amount 1, text `1.00` kept |
| LDT-02 | `9007199254740993` | exact, not rounded to an even neighbour |
| LDT-03 | `0.1` marked as printed from a float | exactly 0.1, marked "as printed" |
| LDT-04 | `1e-7` under a format that allows exponents | exact |
| LDT-05 | `1e999999999` with a small budget | `BudgetExhausted` before expansion |
| LDT-06 | empty, `null`, `NaN`, `12,5` | four errors, none zero |
| LDT-07 | Stored legacy journal amounts | original text reproduced byte for byte |

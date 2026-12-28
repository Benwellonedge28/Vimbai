# tests/suite.rs and the test files it runs

Design only. None of these Rust files exists. One page covers them because they share one program and one rule for expected results. The list
comes from section 84 of [INTERNATIONALISATION-DESIGN.md](../INTERNATIONALISATION-DESIGN.md).

`tests/suite.rs` is added here. Cargo builds only files directly inside `tests/`, so without it the files in the folders below would never run.
It names every one of them and fails if one is missing or has no case.

| Folder | File | Must show |
| --- | --- | --- |
| `conformance/` | `language_tags.rs` | Tags parse and normalise as the published BCP 47 examples do; bad tags are refused |
| | `locale_resolution.rs` | The chosen locale and every fallback step are reported; the host's locale is never used |
| | `unicode_normalisation.rs`, `unicode_segmentation.rs` | The published Unicode test files pass for the pinned version |
| | `bidirectional_text.rs` | The published bidi test file passes |
| | `collation.rs` | The published collation test passes; sort order never decides a financial order |
| | `numbering_systems.rs`, `plural_rules.rs` | The published CLDR samples pass |
| `financial_presentation/` | `exact_decimals.rs`, `large_amounts.rs` | 0.0000001 and a 40-digit amount print and read back unchanged |
| | `currency_patterns.rs` | "$" alone does not name a currency |
| | `negative_amounts.rs` | Minus signs and brackets read back as the same negative amount |
| | `display_precision.rs` | 1.234567 shown as 1.23 leaves the amount as it was and is marked as shortened |
| | `ambiguous_amounts.rs` | `1,234` without a locale is reported as ambiguous |
| | `monetary_roundtrip.rs` | `1,234.50` in en-US and `1.234,50` in de-DE are the same amount |
| | `semantic_preservation.rs` | Changing language changes no account, amount or posting |
| `interoperability/` | `canonical_wire_values.rs` | Stored and sent amounts are the same in every locale |
| | `flutter_conformance.rs` | Rust produces the shared expected file that the app is tested against |
| | `message_catalogues.rs`, `dataset_compatibility.rs` | An unknown catalogue or data version is refused |
| `historical/` | `locale_snapshots.rs`, `terminology_versions.rs`, `reproducibility.rs` | An old report shows the same text; a missing edition is reported, not replaced by the latest |
| `security/` | `confusables.rs`, `bidi_controls.rs` | Look-alike letters and hidden direction marks in an identifier are flagged; its bytes are not changed |
| | `malformed_unicode.rs`, `mixed_digits.rs` | Broken text, and digits from two scripts in one number, are refused |
| | `recursive_patterns.rs`, `resource_exhaustion.rs` | A pattern that refers to itself, or very long input, stops with an error |
| `concurrency/` | `independent_contexts.rs`, `shared_snapshots.rs`, `concurrent_formatting.rs` | Two locales in use at once never mix; results match a single-threaded run |
| `compatibility/` | `legacy_messages.rs`, `legacy_numeric_helpers.rs`, `dataset_migrations.rs` | Today's output is unchanged until each user has moved |
| `property/` | `canonicalisation.rs`, `deterministic_resolution.rs` | Doing it twice changes nothing; the same input gives the same result |
| | `exact_decimal_preservation.rs`, `formatting_parsing.rs` | Any amount shown in full reads back equal |
| `regression/` | `currency_fallback.rs` | An unknown currency does not get two decimal places |
| | `ambiguous_separators.rs`, `ambiguous_dates.rs` | `03/04/2026` without a convention is reported as ambiguous |
| | `locale_isolation.rs` | One request's locale does not reach another |

Expected results come from published Unicode and CLDR files or are worked out by hand. The code under test never writes them. Every case is
**NotRun**.

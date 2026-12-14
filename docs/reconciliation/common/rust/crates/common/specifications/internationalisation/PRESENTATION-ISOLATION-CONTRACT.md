# Presentation Isolation Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md` blob `027a0a043adc0c03874e80f8c0e63d54b5bc2bbc`. Opening section inspected only; full comparison pending.

## Ownership
Presentation never owns financial identity, posting, canonical encoding or accounting policy.

## Interface
Input: Typed canonical value, locale edition, display or parse policy.
Output: Display text or validated typed parse candidate.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Ambiguous separators or currency symbols require clarification; never commit parsed text directly. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test RTL, alternate digits, ambiguous separators, locale switching and unchanged canonical hashes. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the internationalisation reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.

## Batch 115 — Internationalisation interface closure

Fresh complete source: `rust/crates/common/src/numbers.rs`, blob `527a3822d8574b88cd0b90a815371336839bcd29`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`. `round_dp` uses f64 formatting and parsing, passes nonfinite values through and returns original on parse failure; `money` fixes two places; `python_float` is legacy narrative formatting. Preserve consolidated helpers during migration; do not use them as canonical exact presentation or monetary policy.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-238 | `src/internationalisation/compatibility/mod.rs` | Expose compatibility contracts without implicit locale defaults. |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | Pin locale data, Unicode and formatting algorithm editions; missing edition prevents exact reproduction. |
| FC-240 | `src/internationalisation/currency/mod.rs` | Expose currency presentation only; no exchange or arithmetic. |
| FC-241 | `src/internationalisation/currency/presentation.rs` | Use qualified currency identity and display quantum; distinguish display rounding from stored value; disambiguate symbols. |
| FC-242 | `src/internationalisation/dates/mod.rs` | Expose calendar presentation only. |
| FC-243 | `src/internationalisation/dates/presentation.rs` | Format typed dates with explicit calendar, zone and locale; never infer ambiguous dates. |
| FC-244 | `src/internationalisation/locale/identity.rs` | Preserve canonical locale identity and explicit fallback chain; unsupported locale typed failure. |
| FC-245 | `src/internationalisation/locale/mod.rs` | Expose immutable locale context and data references. |
| FC-246 | `src/internationalisation/mod.rs` | Facade excludes canonical wire encoding, accounting policy and monetary arithmetic. |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Format exact decimals with explicit digit set, grouping and precision; no float coercion. |
| FC-248 | `src/internationalisation/numbers/mod.rs` | Expose separate display and parse interfaces with typed errors. |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Validate grouping, sign, digits and decimal separator against selected grammar; ambiguous input requires explicit locale; return exact decimal. |
| FC-250 | `src/internationalisation/text/direction.rs` | Isolate interpolated text for bidirectional rendering; never change canonical identifier bytes. |
| FC-251 | `src/internationalisation/text/messages.rs` | Use versioned message templates, typed placeholders and locale plural rules; no silent missing placeholder. |
| FC-252 | `src/internationalisation/text/mod.rs` | Expose text presentation contracts; UI owns rendering and accessibility. |

### Presentation isolation

Locale context pins language, script, region, numbering system, calendar, data edition and fallback policy. Canonical decimal, currency identity, instant and identifier remain unchanged. Display rounding is explicitly lossy and must never be parsed back as the authoritative value. Exact input parsing uses explicit locale grammar and returns a typed decimal or ambiguity/error. For example 1,234 can mean 1234 or 1.234 depending on grammar; never guess. Currency symbols are not unique identities. Unicode normalization of display text must not normalize canonical IDs without identity-owner policy. Bidirectional isolation belongs to presentation; reject prohibited controls in identifier input according to the authoritative identity contract. Messages use typed placeholders, plural rules and explicit fallback; no fabricated translation. Historical replay pins linguistic resources and formatter edition. Missing offline resources return unavailable or explicitly labelled fallback; no network dependency for installed resources. Currency owns denomination, Calendar owns time semantics, numerical foundation owns arithmetic, Wire owns canonical encoding, UI owns accessibility, Ledger Core owns commitment. No new edges.

### Verification and pending acceptance

Executed 1,206 Python Decimal round trips for signed integers -100..100 scaled by 0, 2 or 6 decimal places, with dot or comma decimal separators and no grouping. All passed. This is a restricted reference arithmetic/presentation check, not a production locale parser, Unicode, plural, bidi or Rust test. Pending acceptance: invalid grouping, mixed scripts, ambiguous locale, missing currency, unsupported locale, historical edition missing, ambiguous civil date, bidi isolation, plural categories, missing placeholders, resource exhaustion. FC-485–487 remain specification/vector/test anchors; no readiness promotion. All 16 specialist foundations now have targeted second-pass review documents; this is coverage, not closure. All 187 incomplete prerequisite statuses retained.

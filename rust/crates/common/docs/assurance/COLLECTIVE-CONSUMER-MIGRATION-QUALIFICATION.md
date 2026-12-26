# Batch 119 — Collective consumer migration qualification

Status: proposed gates, no consumer qualified for cutover. Fresh complete source rust/crates/common/src/document_money.rs, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob fabb46fc940676e3b61a220314d82361ecbcc5a0. Numeric JSON rate uses as_f64 then to_string; unsupported JSON types and blank strings become None; null and missing become None; positive parsed Money required; named_currency trims and uppercases without registry validation. Preserve rejection of nonpositive rates and shared interpretation. Module documentation names invoicing and ledger; actual call sites not freshly verified.

## Consumer cohorts (not exhaustive)
| Consumer | Evidence level | Migration contract | Blocking acceptance evidence |
|---|---|---|---|
| Ledger Core | CE-01 manifest | Money identity; canonical bytes | lib/cdylib builds; historical hash fixtures; no kernel changes |
| Ledger Services | CE-02 manifest | typed posting inputs | duplicate submission, atomic failure, book isolation |
| Accounting | CE-03 manifest; Batch113 standards excerpt | explicit framework, rate and policy revisions | journal proposal and arbitrary-window statement comparisons |
| Treasury FX | CE-04 manifest; Batch98 exports | Money reexport; qualified FX and model APIs | type assignment, rate direction, option parity and tails |
| Wire | CE-05 manifest | exact decimal lexemes and versioned schemas | old/new decoding, malformed/null distinction, six-decimal boundary |
| Invoicing | document_money module documentation only | qualified document currency and rate | locate actual callers; compare invoice and posting interpretations |
| Taxation | Batch111 rates source | historical jurisdiction and rate selection | unknown rate rejection; inclusive-end migration; gross/net conservation |
| Inventory | Batch114 historical design excerpt only | typed quantity and commodity evidence | fresh consumer inspection; stock and cost reconciliation |
| Analytics | Batch112 historical design excerpt only | classification references and Statistics | fresh source inventory; historical metric comparisons |

## Document rate boundary
Preserve original lexeme and schema edition. Missing optional rate, explicit null (if schema allows), malformed value, nonpositive rate, unavailable currency and valid positive rate must have distinct outcomes. A rate has source and target currencies, direction, effective time and provenance; do not silently infer parity or invert without explicit policy. Numeric JSON lexemes must be decoded before lossy conversion; already rounded historical input cannot be reconstructed. Keep old reader for historical reproduction, not for accepting new invalid input. Accounting owns rate selection; Wire owns external decoding; Common owns checked rate semantics. No new graph edges admitted.

## Cutover protocol
1. Inventory imports, reexports, features, targets, persisted schemas and offline client versions; unknown consumers block retirement.
2. Freeze valid legacy fixtures, canonical bytes and policy/reference editions. Classify intended corrections separately from regressions.
3. Introduce checked API behind qualified compatibility facade, one canonical type identity. Shadow calculations are read-only and cannot post.
4. Compare exact values, error categories, rounding residuals and historical replay. Record fixture digest, build configuration and approval. Any unexplained delta blocks switch.
5. Switch explicit versioned cohorts only after compilation and conformance. Atomic commit remains with authoritative service; retries use existing idempotency contract.
6. Roll back routing/code only, never rewrite committed financial facts. Preserve old readers and evidence; unsupported offline versions fail explicitly.
7. Retire legacy export only after full inventory, supported target builds, offline compatibility and independent approval.

## Executed reference checks
603 Python Decimal exact string round trips (201 signed integers × scales 0,2,6); one counterexample demonstrating loss through binary float for 9007199254740993.123456. These are not Rust, JSON parser, rate-selection or migration tests. All nine cohort gates remain unverified. 187 incomplete contracts, 312 anchors and 573 provisional edges unchanged. D4 unverified.

## Batch 123 — Lossless Wire representation qualification

Fresh complete source: `rust/crates/common/src/document_money.rs`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `fabb46fc940676e3b61a220314d82361ecbcc5a0`. Numeric exchange rates pass through as_f64 and to_string; unsupported types and empty strings become absent. Null and missing are also absent. Positive-rate validation exists and must be preserved. Currency normalization is trim/uppercase, not identity validation. This is a Common boundary helper, not a fresh inspection of Wire itself. Batch 122 money.rs evidence remains applicable.

### Normative proposal

Wire owns schema-specific decoding and canonical external bytes; Common owns reusable decimal/integer/text primitives and Money semantics. Preserve exact numeric lexemes before generic JSON conversion, or require decimal strings on new authoritative schemas. Reject malformed types, duplicate object keys, nonfinite tokens and unsupported schema editions. Distinguish missing, null, invalid and explicit zero; optional null policy must be schema-defined. Preserve six-place boundary where explicitly required, never silently truncate higher precision: reject or explicitly quantise under approved policy with residual evidence. Rate precision is independently specified. Preserve original committed bytes and schema edition; canonicalization of new records must not rewrite historical commitments. Canonical decimal rules must define sign, zero, exponent, trailing zeros and scale semantics; numeric equality does not imply byte equality. Require explicit field ordering, UTF-8 and normalization policy, framing and version binding. Never normalize identifiers merely because presentation text can be normalized. Unknown fields must follow edition-specific reject/preserve rules. Bound input bytes, nesting, exponent and coefficient work through caller budgets before expansion; return typed failure without partial authoritative result. Offline replay uses original schema and reference editions. No reverse dependency from Common to Wire or Ledger Core. No new graph edges or status promotion.

### Acceptance gates

Exact large integer and fractional input; tiny and huge exponents under qualified budgets; negative zero policy; malformed and absent fields distinct; duplicate keys rejected before map collapse; unknown edition rejected; stable canonical bytes across targets; historical commitment unchanged; interrupted decoding no partial posting; resource exhaustion typed; compatibility adapters preserve original evidence. Actual Rust parser features, Wire call sites, canonical byte vectors and offline migration remain unverified.

| Contract | Registered path | Required qualification |
|---|---|---|
| FC-005 | `src/numeric/decimal/canonical.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-032 | `src/monetary/conversion/exact.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-092 | `src/encoding/canonical/decimal.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-093 | `src/encoding/canonical/integer.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-094 | `src/encoding/canonical/ordering.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-095 | `src/encoding/canonical/text.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-096 | `src/encoding/structured/extraction.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-097 | `src/encoding/structured/presence.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-098 | `src/encoding/structured/validation.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-117 | `src/encoding/canonical/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-118 | `src/encoding/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-119 | `src/encoding/structured/mod.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |
| FC-431 | `tests/encoding/cases.rs` | Apply relevant lexical, presence, exactness or canonical encoding requirements; bind exported interface and verify consumer evidence. |

Executed 1210 Python Decimal/JSON assertions: 201 signed values × three scales × two decoding routes, plus four large/exponent lexemes. All passed. This is a restricted reference model, not Rust or canonical byte conformance.


## Batch 141 — Consumer compatibility

Fresh Ledger Core manifest confirms direct Common dependency and lib/cdylib targets; actual imports and ABI remain unverified. Nine cohort-specific stop conditions and recovery requirements recorded in `assurance/CONSUMER-COMPATIBILITY-CUTOVER-QUALIFICATION.md`. Zero cutovers admitted. No changes to Ledger Core, canonical register or dependency status.


## Batch 175 — G5 migration qualification

See `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md`. Fresh pinned Common lib.rs confirms twelve public modules, three reexported symbols and seven root functions. Nine inherited consumer cohorts remain unqualified. Preserve Money identity, historical bytes and legacy adapters until approved cutover. No source changes, Rust execution, dependency admission or gate closure.

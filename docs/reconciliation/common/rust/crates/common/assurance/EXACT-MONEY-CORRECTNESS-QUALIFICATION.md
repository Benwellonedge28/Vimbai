# Exact Money correctness qualification

## Batch 122 — Exact Money correctness qualification

Fresh source: `rust/crates/common/src/money.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`, opening 23,000 characters including all arithmetic implementations and most tests. Preserve BigDecimal-backed Money and exact string serialization. Existing tests were read, not run.

### Concrete counterexamples

- Weighted allocation of 2 minor units across three equal weights: each share 2/3 rounds to 1; sum 3, leftover -1. The loop adds 1 to a part and subtracts 1 from leftover, moving away from zero indefinitely. Do not execute this unbounded loop. Negative 1 across three equal weights similarly starts with leftover -1.
- All-zero weights: 3 minor units across two recipients yields rounded base 2, spare -1; the bounded loop increments both parts, yielding 3+3=6 instead of 3. Negative weights are silently clamped and empty weights return empty even for nonzero amount.
- `over` and `ratio_pct` return zero on zero denominator; `Div` directly delegates to BigDecimal with no local guard. Exact dependency failure behaviour not tested. `over` rounds to 34 decimal places, not 34 significant digits; upstream division precision must also be qualified.
- `from_json` and `amount_of` use `as_f64().unwrap_or(0.0)`; null and missing become zero. Deserialize takes a different numeric path; exact lexical preservation depends on parser configuration. Preserve strict strings, isolate legacy input, do not silently reinterpret persisted records.
- `round` clamps negative scale to zero; `pow10` loops by scale; exponent and precision resource limits require explicit caller budgets, checked arithmetic and typed failure. Arbitrary precision is not infinite memory.

### Proposed checked allocation contract

Quantise once under explicit currency quantum and rounding policy, return quantisation residual separately. Convert target to integer quantum count. Reject negative weights, duplicate recipient IDs, empty nonzero allocation and all-zero weights unless an explicit equal-weight policy is selected. Use absolute target, exact rational quotas, integer floors, and distribute the bounded remainder by descending fractional remainder with stable recipient identity tie-break. Restore sign. Zero-weight recipients receive zero. Complexity O(n log n) comparisons, O(n) storage, subject to operand size and budget. No loop proportional to monetary magnitude. Require exact sum, sign symmetry, quota error less than one quantum and deterministic ordering. Reference test uses positional keys only; stable-ID permutation and resource failures remain pending.

### Interface and failure semantics

Checked arithmetic returns typed errors for invalid scale, undefined operation, budget exhaustion and incompatible currency context. Nonterminating division returns exact rational or explicitly rounded result with residual/enclosure; no implicit 34-place policy. Currency owns denomination, numerical foundation owns generic arithmetic, Money owns amount semantics, Wire owns lexical decoding, Accounting owns recognition, Ledger Core owns commitment. Preserve historical encoding and migrate call sites before retiring unchecked operators. No new edges or status promotions.

### Registered Money contract scope

| ID | Path | Qualification |
|---|---|---|
| FC-024 | `src/monetary/representation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-031 | `src/monetary/arithmetic/division.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-032 | `src/monetary/conversion/exact.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-034 | `src/monetary/conversion/quantized.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-035 | `src/monetary/allocation/proportional.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-036 | `src/monetary/allocation/weighted.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-037 | `src/monetary/allocation/remainder.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-039 | `src/monetary/validation/amount.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |
| FC-041 | `src/monetary/validation/scale.rs` | Bind applicable checked arithmetic, precision, allocation or representation requirements above; verify exact exported signature and consumer evidence before admission. |

Executed 13776 exact Fraction allocation cases (1–4 recipients, weights 0–3 excluding all-zero, targets −20…20), four invariant assertions per case plus internal remainder bound. All passed. This is a synthetic reference algorithm, not a Rust test or proof of arbitrary resource behaviour. All 187 incomplete contracts retain status.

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


## Batch 144 — Fresh Money audit

See `assurance/MONEY-SOURCE-CORRECTIVE-CONTRACTS.md` for 11 corrective contract groups grounded in the complete pinned Money source, including bounded allocation, strict decoding, checked division and resource policy. No Rust tests or source changes; G2 remains open.


## Batch 145 — Signed allocation

See `assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md` for exact quota algorithm, proof, policy, complexity and 13776 executed Python reference cases. Rust and consumer qualification pending; G2 open.


## Batch 146 — Monetary Wire boundary

See `assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md` for fresh document_money.rs evidence, exact decoding, schema-specific quantisation, canonical encoding proposal and 1210 Python reference assertions plus two negative checks. Wire implementation and historical compatibility remain unverified; G2 open.


## Batch 147 — Undefined arithmetic and fallback elimination

Twelve interface groups reconciled in `assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md`; fresh currencies.rs evidence and inherited source findings separated. Strict failure and optional absence contracts, migration and acceptance vectors proposed. No implementation or readiness promotion.


## Batch 172 — G2 qualification

See `assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md`. Fresh pinned money.rs source; ten corrective groups and explicit Rust acceptance requirements. G2 remains open; no Rust execution or source modification.

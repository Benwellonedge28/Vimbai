# Canonical primitive encoding — Common

Status: proposed normative design; implementation and historical compatibility qualification pending. Controls CO-20, DA-35 and FC-084–FC-110. Scope: generic primitive bytes, not ledger commitment schemas.

## 1. Versioned encoding contract
Every caller selects an explicit schema and encoding version. The encoder accepts validated typed values and returns bytes or a typed failure. The decoder accepts bytes and the selected version and returns a validated value or failure. For supported canonical values, decode(encode(x)) = x under declared semantic equality; strict canonical decoding additionally requires encode(decode(b)) = b. Historical decoding is separate and retains original bytes. Unknown versions are rejected, never mapped to the latest version.

## 2. Proposed decimal and integer grammar
For a new value-canonical decimal format, use ASCII digits, optional leading minus, optional decimal point followed by digits; no exponent, plus sign, grouping, whitespace or locale substitution. Zero is `0`; remove redundant leading integer zeros and trailing fractional zeros; negative zero canonicalizes to zero. Integers use the same grammar without a decimal point. These choices are proposals for a new format only, not amendments to existing wire or ledger formats. Scale-sensitive evidence must be separately encoded under an explicit scale-preserving schema. No float conversion or rounding is permitted. Expansion of exponent-form source values, if supported by a separate parser, must obey explicit resource budgets and preserve exact value.

## 3. Text and structure
Use validated UTF-8 with exact code point preservation by default; normalization requires a named versioned policy. Binary fields use explicit base64 or hexadecimal variants; leading zero bytes survive. Structured schemas distinguish missing, null and present; reject duplicate keys before ordering. A new canonical map schema may sort unique UTF-8 key bytes lexicographically; this is not authority to change existing JSON or commitment ordering. Field framing must be unambiguous: a schema must specify length framing or an unambiguous grammar before activation. No generic concatenation of variable-length fields is a valid commitment schema.

## 4. Digest boundary
A digest binds algorithm identity and bytes. SHA-256 uses a reviewed implementation and standard output; incremental hashing must equal one-shot hashing for every partition. An interrupted stream is a failure. A matching digest establishes byte equality evidence under the selected algorithm, not signer identity, authorization or financial validity. Ledger-core owns commitment framing, history and proof semantics; Common must not recreate them.

## 5. Failure and resource model
Reject malformed encoding, unsupported versions, duplicate fields, invalid UTF-8, invalid padding and exhausted budgets with distinct typed failures. Do not emit successful partial bytes or substitute default zero. Streaming output must be staged or explicitly marked incomplete until finalization. Diagnostics identify field category and safe position without disclosing sensitive values.

## 6. Historical compatibility
Keep original bytes, format identifier and provenance together. Re-encoding is a new representation, never a substitute for historical digest verification. Historical rounding or numeric ambiguity must be explicitly reported. Existing six-decimal journal interchange and historical ledger schemas remain unchanged until approved migration. No new grammar is activated merely by this specification.

## 7. Conformance vectors
| Case | Expected result |
|---|---|
| Decimal 001.2300 via permissive exact parser | New value-canonical bytes `1.23`; strict canonical decoder rejects original lexeme |
| Decimal -0.00 | Canonical `0`; historical bytes retained if applicable |
| Decimal 0.0000001 | Exact canonical bytes, no truncation |
| Integer -1 | Distinct from `1` |
| Hex 00ff | Bytes 0x00, 0xff |
| Duplicate structured amount key | Rejection |
| Missing vs null vs zero | Three distinct states |
| SHA-256 empty input | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
| Interrupted stream | No successful digest |
| Unknown version | Unsupported-format failure |

Independent conformance must verify exact byte vectors, partition invariance, malformed inputs, bounded resource failure and cross-platform reproducibility. Actual test execution and source-level verification remain pending.


## Batch 53 — Foundational integrity

FI-01 and FI-07 require streaming digest compatibility, explicit encoding version and historical golden vectors; encoding and digest ownership remain distinct.


## Batch 68 — Interoperability
IC-01/03/05/09/11 add explicit schema tuple negotiation, critical extension handling and original-byte digest preservation. No historical grammar change. See `assurance/INTEROPERABILITY-QUALIFICATION.md` (relative to Common root).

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


## Batch 146 — Monetary Wire boundary

See `assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md` for fresh document_money.rs evidence, exact decoding, schema-specific quantisation, canonical encoding proposal and 1210 Python reference assertions plus two negative checks. Wire implementation and historical compatibility remain unverified; G2 open.

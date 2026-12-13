# Batch 103 — Canonical identity and evidence closure

Source evidence from preceding Batch 103 inspection, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`: `src/ids.rs` blob `15163aa4bfbf170f18c5845733a2be5b1c3f4512`; `src/hash.rs` blob `d594ca880ce8314235789b428afc40426067b420`. Clock XOR process counter and forced UUID markers do not establish random UUIDv4 or distributed uniqueness. Hash implementation copies entire input; streaming and checked length required. No new source fetch in this completion step.

## Individual contract dispositions

| Contract | Registered path | Required qualification |
|---|---|---|
| FC-053 | `src/primitives/identifiers/representation.rs` | Equality includes namespace and type; reject cross-scope substitution. |
| FC-054 | `src/primitives/identifiers/namespace.rs` | Scope descriptor is not permission evidence. |
| FC-055 | `src/primitives/identifiers/parsing.rs` | Versioned strict decoding; reject trailing bytes. |
| FC-056 | `src/primitives/identifiers/validation.rs` | Structural validation does not prove existence. |
| FC-057 | `src/primitives/identifiers/generation.rs` | Injected entropy; fail closed on entropy failure; storage enforces uniqueness. |
| FC-058 | `src/primitives/versions/representation.rs` | Immutable revision identity; never overwrite historical content. |
| FC-084 | `src/cryptography/digest/algorithm.rs` | Explicit algorithm identifier and supported version. |
| FC-085 | `src/cryptography/digest/representation.rs` | Digest bytes bound to algorithm; no implicit truncation. |
| FC-086 | `src/cryptography/digest/validation.rs` | Reject incorrect digest length and unknown algorithm. |
| FC-087 | `src/cryptography/hashing/sha256.rs` | Preserve SHA-256 output; qualify against independent implementation. |
| FC-088 | `src/cryptography/hashing/streaming.rs` | Incremental update/finalize; bounded memory; checked length. |
| FC-089 | `src/cryptography/hashing/verification.rs` | Verify digest against expected algorithm and bytes; not issuer trust. |
| FC-092 | `src/encoding/canonical/decimal.rs` | Canonical exact decimal profile; preserve historical profile bytes. |
| FC-093 | `src/encoding/canonical/integer.rs` | Canonical integer encoding with explicit signedness. |
| FC-094 | `src/encoding/canonical/ordering.rs` | Deterministic field ordering; reject duplicate keys before canonicalization. |
| FC-095 | `src/encoding/canonical/text.rs` | Explicit Unicode profile; no silent normalization of identifiers. |
| FC-096 | `src/encoding/structured/extraction.rs` | Typed extraction; no implicit defaults. |
| FC-097 | `src/encoding/structured/presence.rs` | Distinguish missing, null and present. |
| FC-098 | `src/encoding/structured/validation.rs` | Validate schema version before interpreting content. |
| FC-107 | `src/compatibility/legacy_identifier.rs` | Legacy identifier adapter; never relabel as random UUIDv4. |
| FC-150 | `src/hash.rs` | Legacy hash facade; retain historical bytes and output. |
| FC-273 | `src/contracts/identity/revisions.rs` | Bind contract revision to predecessor and immutable terms. |
| FC-283 | `src/financial_instruments/history/revisions.rs` | Bind instrument revision to immutable terms and effective time. |
| FC-297 | `src/economic_events/evidence/provenance.rs` | Occurrence provenance binds issuer, schema and evidence digest. |
| FC-301 | `src/economic_events/identity/occurrence.rs` | Occurrence identity distinct from content digest and idempotency key. |
| FC-370 | `src/market_data/observations/identity.rs` | Observation identity scoped by source and series. |
| FC-377 | `src/market_data/selection/evidence.rs` | Selection evidence includes cutoff, policy and observation revisions. |
| FC-380 | `src/market_data/series/revisions.rs` | Corrections retain prior series revisions. |
| FC-387 | `src/valuation/inputs/evidence.rs` | Measurement inputs bind immutable evidence and model version. |

## Authority and acceptance
Common owns typed identity, canonical encoding and digest primitives; runtime supplies entropy; storage enforces durable uniqueness; security verifies issuer authority; sync orchestrates conflicts; Ledger Core owns financial commitment. Same scoped ID and same content may replay under an explicit idempotency policy; changed content conflicts. Clock rollback and restart must not cause reuse. Missing historical revisions fail explicitly. Streaming chunk boundaries must not alter digest. Unknown schema fails closed. Resource exhaustion cannot report verification success. Valid digest does not prove authorization. Preserve original canonical bytes across upgrades. All dispositions are proposed design requirements, not admitted dependency edges or executable closure.

## Reference verification
Executed 36 Python hashlib one-shot versus streaming comparisons (9 lengths × 4 chunk sizes), all passed. This is a reference property check, not a test of Vimbai Rust hashing or an independent cryptographic implementation comparison. No Rust tests run.

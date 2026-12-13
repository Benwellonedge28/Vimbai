# Interoperability and canonical representation qualification — Batch 68

Status: proposed design, not executable evidence. Extends CANONICAL-ENCODING and PORTABLE-CONFORMANCE without replacing historical formats. Source evidence: prior pinned inspection of Common Money serde and from_json, hash::sha256_hex, and Wire consumer evidence in MONETARY-CONSUMER-QUALIFICATION. No fresh source inspection in this batch.

## IC-01 — Canonical serialization

**Owner:** Common encoding.

**Contract:** Select schema and edition before decoding; strict mode requires byte-identical re-encoding. Keep permissive import separate.

**Failure:** Duplicate keys, ambiguous framing or noncanonical bytes fail strict decoding.

**Acceptance vector:** Canonical decimal 1.23 accepted; 001.2300 rejected in strict mode.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-02 — Lossless monetary representation

**Owner:** Common Money; Wire boundary.

**Contract:** Use exact decimal strings; preserve scale evidence separately. Six-place journal boundary is not an internal rounding policy.

**Failure:** Reject excess nonzero digits at journal boundary and reject float fallback.

**Acceptance vector:** 9007199254740993 round trips exactly; 0.0000001 remains exact internally but fails journal boundary.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-03 — Schema identity and versioning

**Owner:** Common schema contract; adapter registry.

**Contract:** Envelope identifies namespace, schema edition and encoding edition independently; registry maps explicit supported tuples.

**Failure:** Unknown tuple is unsupported; never infer latest.

**Acceptance vector:** Same payload under two editions selects distinct decoders.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-04 — Backward compatibility

**Owner:** Consumer migration and adapters.

**Contract:** Maintain pinned legacy decoder and original bytes; migrate into typed value with transformation evidence.

**Failure:** Ambiguous legacy values require review, not default zero.

**Acceptance vector:** Legacy null amount does not silently become canonical zero.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-05 — Forward compatibility

**Owner:** Schema owner and adapters.

**Contract:** Classify extension fields as critical or noncritical in the schema; retain opaque noncritical bytes only where framing permits.

**Failure:** Unknown critical extension blocks semantic processing.

**Acceptance vector:** Unknown critical field rejects; noncritical field survives relay unchanged.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-06 — Cross-language interoperability

**Owner:** Portable conformance.

**Contract:** Publish language-neutral byte vectors, exact integer and rational string representations, error identifiers and schema editions.

**Failure:** Unsupported numeric range is explicit; never narrow to native integer.

**Acceptance vector:** Rust and independent Python oracle agree on signed 80-digit integer bytes.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-07 — Cross-platform determinism

**Owner:** Common and conformance.

**Contract:** Pin UTF-8 policy, byte order, ordering, calendar editions and rounding; exclude host locale and native memory layout.

**Failure:** Invalid UTF-8 or unsupported target configuration fails.

**Acceptance vector:** Same map encoded on little- and big-endian targets yields identical bytes.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-08 — External financial format mapping

**Owner:** Wire and integrations adapters.

**Contract:** Map external fields to typed canonical values with source schema, units, provenance and explicit unmapped fields; Common does not parse entire external business formats.

**Failure:** Unmapped required financial meaning blocks import.

**Acceptance vector:** ISO 20022 amount and currency remain distinct; unsupported qualifier is retained or rejected per mapping policy.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-09 — Unknown field and extension handling

**Owner:** Schema owner.

**Contract:** Reject duplicate keys before map construction; distinguish absent, null, zero and opaque extensions. Never normalize signed source bytes.

**Failure:** Duplicate amount field fails even if values agree.

**Acceptance vector:** Missing, null and zero produce three distinct typed states.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-10 — Offline data exchange

**Owner:** Sync and Runtime; Common envelope semantics.

**Contract:** Bind payload to schema and reference editions; stage complete payload before activation; preserve original bytes and provenance.

**Failure:** Missing edition or incomplete transfer blocks semantic activation.

**Acceptance vector:** Interrupted import leaves prior verified snapshot active.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-11 — Cryptographic representation integrity

**Owner:** Common digest; Security trust; Ledger Core commitments.

**Contract:** Hash exact original bytes with declared algorithm; migration creates separate digest and linkage; never substitute re-encoded bytes for historical proof.

**Failure:** Digest mismatch or unsupported algorithm fails; digest alone is not authentication.

**Acceptance vector:** Whitespace change alters source digest even if parsed values match.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## IC-12 — Independent interoperability verification

**Owner:** Portable conformance.

**Contract:** Run independent encoders and decoders against pinned positive, negative, migration and resource vectors; record target, compiler and feature set.

**Failure:** Missing or skipped required case blocks qualification.

**Acceptance vector:** Independent implementations agree on bytes and typed rejection for duplicate fields.

**Evidence gate:** independent fixture with schema edition, original bytes, expected typed outcome and actual result; not run.

## Migration and activation sequence
1. Inventory existing producer/consumer formats and exact historical bytes; pin source commits and schema editions.
2. Register explicit supported tuples and build strict and legacy decoders separately. Preserve original data before transformation.
3. Validate mappings for currency, units, temporal semantics and reference identities. Report every unmapped critical field.
4. Compare old and new consumer results using independent fixtures; never rewrite historical commitments to make tests pass.
5. Stage rollout with explicit capability negotiation; retain old decoder until all consumers are qualified. Rollback selects prior supported edition without deleting evidence.

## Ownership and scope
Common owns primitive representation and semantic contracts, not transport sessions, external format parsers, synchronization, storage transactions, signature trust or ledger commitment schemas. External examples (ISO 20022, XBRL, CSV) are adapter qualification targets, not claims of existing support. No new FC paths or dependency edges admitted. All IC contracts are release blockers where applicable; D4 remains unverified.


## Batch 75 — Migration qualification

MR-09 requires old readers and versioned offline compatibility; no silent historical reencoding. See `assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` relative to Common root.

# documents.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The documents of a Book, and the lists of them.

| Rule | Where it is tested |
| --- | --- |
| A list up to a day includes what was stored during that day. Until 2026-12-27 it stopped at the start of it | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |

**Contract:** TRUST7-122 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/src/documents.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind scoped stable document revision and digest before authorizing adoption; preserve older immutable revisions.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DocumentRevisionProofMissing prevents adoption. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-122-A1

Equal label with different payload creates no overwrite of pinned original. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Qualify original bytes and separate preview/OCR

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8e0e4e1da24fc29f0ba169a6d399ed9d833cd81b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Documents owner, Multimodal owns suggestions

**Typed input and preconditions:** ArtifactId, BinaryDigest, verified media type, retention state and BookScope; pinned extension classification, byte dedupe, image-only preview and placeholder OCR..

**Required result:** Retain legacy shapes; qualified receipt binds inspected original bytes and distinct derivative/version. Withhold deleted payload consistent with retention policy.

**Failure/no-effect boundary:** File extension and placeholder text alone cannot establish verified media or extracted financial fields.

**Acceptance cases (NotRun):**

- B112-08-A: Eligible image bytes/file digest qualify custody while placeholder remains unverified.
- B112-08-B: Supported extension without verified bytes cannot issue a qualified byte receipt.


## Decoded document custody before admission

### Ownership

This file owns custody of exact complete document bytes and dedupe result.

### Does not own

This file does not own OCR, approval or releasing incomplete upload.

### Invariants

Legacy upload digests supplied base64 text. Qualified custody requires complete decoded bytes, exact scoped operation and declared media checks. Equivalent encodings of identical bytes are not a different custody effect. Incomplete range may be resumed, never published, and foreign-scope dedupe cannot disclose existence.

### Integration

~~~text
Versioned authorized upload manifest and decoded bytes
   ↓
Decoded document custody before admission
   ↓
Document custody and capture intake
~~~

### Scalability

Stream bounded decoding and independent readback of full bytes.

### Determinism

Pin original scope, operation and decoded artifact identity.

### Resource safety

Reject malformed ranges without exposing names or titles.

### Errors

BlobIncomplete, DecodeFailed, UnsupportedMedia, ContentConflict.

### Serialization

Operation/artifact IDs, encoded/decoded lengths, content evidence and status.

### Testing

**Proposed; NotRun.** Two thirds of upload remain staged; completed equivalent legal encoding in same scope resolves one active artifact.

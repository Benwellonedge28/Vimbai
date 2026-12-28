

# Book synchronization v2 wire contract

D2 for end-to-end activation. The isolated sequence codec below is D4. Source baseline is 0801fdb6807c99f985a6a8ace878cf9de42345c6. Existing entry routes are POST /books/{id}/entries/push and GET /books/{id}/entries. Hosted Flutter adds its existing /book-sync mount.

## Version and scope

Use the proposed Vimbai-Sync-Protocol header with exact value 2 on entry routes and echo it in v2 responses. Verify gateway passthrough before activation. If v2 cannot be served, return 406 with zero effects. An omitted selector retains the legacy parser during rollout. Duplicate selectors or conflicting Book path and header selectors are malformed. Reauthorize actor, deployment, Book and registered device before data or receipt disclosure. Push reads its command only from the JSON body. Once a v2 mutation is sent the client resolves it with v2 and the same operation identity, even after a transport error.

## Exact sequence codec

Decode a JSON string or query value using ASCII grammar 0|[1-9][0-9]* with complete byte consumption. Accumulate with checked multiplication by ten and addition of each digit. Maximum is 9223372036854775807, matching the signed integer representation of both SQL providers. Reject number tokens, whitespace, leading zeros, signs, decimal points, non-ASCII digits, exponent notation and overflow. Serialize unpadded decimal text. Zero denotes the start of history. Allocated entry sequences start at one. A checked successor at maximum refuses the write without modifying state. This isolated codec can be implemented independently of the envelope or route rollout. See [codec vectors](protocol-v2-vectors.json).

## Push request

| Field | Rule |
|---|---|
| batch_id | Client-stable lowercase hyphenated UUID, persisted before the initial send. |
| device_id | Exact existing issued ID validated against the authenticated context. |
| entries | Ordered array under negotiated count and byte budgets. Can be empty after admission. |

Each entry contains entry_id (same UUID syntax), envelope (canonical padded RFC 4648 base64), and optional claim. Decode under a byte budget, then require canonical re-encoding. Envelope bytes must pass the approved authenticated-envelope verifier, whose suite is still under review. Claim is exactly record_key and revision, with revision using the sequence codec. Null is invalid. Claim values and presence must match verified envelope metadata. The operation registry owns which classes may omit claims or permit recorded stale replacement. Refuse duplicate properties, unknown fields and repeated entry IDs within the request. An empty authorized push returns a durable empty receipt with no sequence change.

## Receipt and fingerprint

Success returns batch_id, committed_high_water and ordered entries. Each result has entry_id, sequence, envelope_sha256 (64 lowercase hexadecimal digits), disposition (accepted or already_committed), optional record_revision and boolean replaced_stale_nonfinancial. Batch replay returns the original stored result, including dispositions and high-water. A new batch reusing an identical scoped entry returns its original assignment and replacement flag with already_committed. Divergent immutable content anywhere in the batch rejects the whole operation.

The request fingerprint uses the shared SHA-256 provider. Prefix ASCII vimbai.sync.push.v2 followed by byte zero. Every variable field is framed by a four-byte unsigned big-endian byte count, then its bytes. Frame deployment ID, actor ID, Book ID, device ID and batch ID as exact validated UTF-8. Then write a four-byte unsigned big-endian entry count. For each entry, frame entry ID and exact decoded envelope bytes, then write byte 0 for no claim or byte 1 followed by framed authenticated record-key UTF-8 and canonical revision UTF-8. Check lengths and count before hashing. The immutable entry fingerprint has ASCII domain vimbai.sync.entry.v2 followed by byte zero, framed deployment ID, Book ID, actor ID and device ID, then the same entry encoding. The envelope digest is SHA-256 of its raw decoded bytes. The fingerprints bind replay identity. Envelope authenticity is verified separately.

## Pull

The first request supplies after and optional positive decimal limit under negotiated constraints. Continuation supplies only the opaque cursor plus optional limit. Choose committed high-water H under the same read snapshot as the authorized Book lookup. Require after <= H. Read committed sequences in (after,H], in increasing order, with at most limit plus one rows. Output snapshot_high_water, entries, page_end, has_more and next_cursor. Each entry has entry_id, sequence, device_id, author_id, envelope and envelope_sha256. Empty page_end equals after. Otherwise page_end is the last returned sequence. Emit continuation only when another in-snapshot row exists. Detect any discontinuity or impossible end below H and refuse without advancing a cursor. Never activate against unexplained historical gaps.

Bind opaque cursor state to deployment, actor, Book, device, contract version, generation, prior page end, high-water, expiry and authority revision. Revalidate authorization at each continuation. On expiry or valid cutover invalidation, restart from the highest locally applied contiguous sequence. Never store H itself as the device applied position unless entries through H were committed locally.

## Error and acceptance contracts

| Result | HTTP | Client action |
|---|---:|---|
| Invalid schema or conflicting selectors | 400 | Leave durable outbox unchanged. |
| Unauthenticated or unauthorized | 401 or 403 | Revalidate eligible authority before retry. |
| Unsupported version | 406 | Resolve compatibility before sending a new batch. |
| Changed replay, stale revision or expired cursor | 409 | Use typed error code to distinguish reconciliation from cursor restart. |
| Oversized work | 413 | Form a smaller new batch only after proving the first request uncommitted. |
| Inconsistent history, unavailable authority or unknown outcome | 503 | Preserve queue and reauthorize before exact replay or protected repair. |

Stable errors carry a code and redacted detail. Test JSON and query sequences across Rust/Dart, semantic digest equality under JSON property reorder, different digests for scope/body changes, missing or invalid claims, scoped retries and interrupted cursor application. The [provider design](store-contract.md) owns writes and read snapshots. Activation still needs the production envelope/key profile, provider mutations and gateway/mobile integration. No runtime tests or freeze are claimed.

# shared.rs design contract

**Contract:** TRUST6-020 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/shared.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Define backend-neutral scope and codec behavior producing exact typed records; keep unsupported required versions unqualified.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoredRecordVersionUnsupported cannot be silently normalized. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-020-A1

Equivalent malformed typed fixture fails in same semantic class across two qualified backends. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Keep shared purchase custody separate from membership admission

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3023366ff91ec887d2e3b67914599c8458152404`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Book-keyed storage; upstream service owns tenant/grant verification

**Typed input and preconditions:** BookScope, ActorId, current membership proof, revision and immutable supplier reference; pinned SharedRecords only filters Book and explicitly relies on caller gate..

**Required result:** Validate current actor and Book binding for protected reads/writes before shared path, and preserve writer identity as event fact not ownership substitution.

**Failure/no-effect boundary:** No support for untrusted Book selector or user-scope fallback. Same vendor ID across Books stays separate.

**Acceptance cases (NotRun):**

- B114-05-A: Eligible member reads scoped shared receipt under current grant.
- B114-05-B: Different Book with same vendor display reference cannot read or change original record.


## Reconciled implementation contract: Shared source evidence

### Ownership

This file owns scoped contract and observable outcome at struct SharedRecords.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

Require a verified Book membership decision before selecting shared scope; no fallback from unavailable grant to caller row. Pinned source observation: Module distinguishes shared Book records from per-caller records.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Shared source evidence
   ↓
Caller or reviewer of the scoped result
~~~

### Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

### Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence. Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

### Testing

**Proposed; NotRun.** SR08 (NotRun): Recovered copy contains former owner and old device epoch Expected: Read only for authorized users; new activation authority required; old epoch cannot write.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.

---

## Reconciled contract: rust/crates/adapters/database/src/shared.rs

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## rust/crates/adapters/database/src/shared.rs

Status: D2 candidate; unclaimed local design draft. Target D4.

Source: `0801fdb6807c99f985a6a8ace878cf9de42345c6` / `3023366ff91ec887d2e3b67914599c8458152404`. Review scope: complete file. Proposed interfaces are not existing APIs.

### Authority and integration
SharedRecords owns Book-keyed CRUD, not membership decisions. Existing create/get/list/where_eq/everywhere/update/delete accept raw Book IDs; clean rejects user_id, create overwrites book_id and accepts supplied id, update strips scope fields. Existing tests use MemoryGraph only. Preserve shared ownership distinct from personal Records and platform identity records.

### Proposed contract
Use opaque AuthorizedBookOperation issued by tenancy/authorization, binding deployment, Book, principal, action, record kind and membership revision. Graph transaction boundary validates revision before mutation. Do not introduce a second membership registry. create validates schema and immutable fields, assigns collision-resistant ID or validates authorized imported ID, stamps trusted time, inserts under unique scoped key. update uses expected revision and rejects identity/scope changes rather than silently dropping them. get/list/where_eq enforce scoped predicates and allowlisted property names. everywhere is restricted to purpose-specific membership discovery with verified subject and paginated results; never expose generic cross-Book search to clients. Stable cursor binds scope, query and snapshot revision. Budget exhaustion returns explicit incomplete result, never an authorization success.

### Transaction and recovery
Membership check and write must serialize against revocation using the canonical store transaction or revision fence. If adapter cannot guarantee this, refuse protected mutations. Audit outbox and receipt commit with mutation; retry only with matching operation ID and digest. Offline local membership is authoritative only for local scope; remote revocation freshness is policy-bound. No global lock across independent Books required. Safe Rust; redact fields and avoid logging payloads. Migration inventories callers and replaces raw access incrementally, keeping legacy wrappers internal until verified.

### Acceptance
S1 wrong Book cannot read row. S2 revoked membership cannot commit subsequent mutation. S3 concurrent revocation and write have a valid serial order. S4 immutable id cannot be patched. S5 duplicate scoped ID conflicts. S6 cross-Book enumeration requires explicit authority. S7 pagination never silently truncates authorization evidence. S8 audit failure rolls back mutation. S9 offline grant cannot imply remote permission. S10 legacy MemoryGraph tests retained where secure, plus real adapter tests. Freeze requires Graph and tenancy consumer review.

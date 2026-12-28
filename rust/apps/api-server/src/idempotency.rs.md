# idempotency.rs design contract

**Contract:** TRUST8-005 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/idempotency.rs). Pinned source sampled (7a85dadefc77ed46c11a18134c5a7d8917502468). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Bind tenant/Book, operation, canonical digest and identity to original durable outcome; resolve unknown responses separately.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RequestDigestConflict or OutcomeUnknown never allows fresh replay with changed inputs. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-005-A1

Drop original reply, retry exact same operation and observe one receipt/effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Derive write outcome from independent owner

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7a85dadefc77ed46c11a18134c5a7d8917502468`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Transport guard claims request; business owner confirms effect

**Typed input and preconditions:** Scoped route fingerprint, Book/principal, operation ID, immutable payload and optional effect receipt; pinned opt-in guard can retain in-progress claim or replay response..

**Required result:** Classify exact replay, request conflict, in progress and committed separately; current restriction applies to receipt disclosure; effect proof only from owner.

**Failure/no-effect boundary:** A response claim or expiry cannot justify a substitute operation or infer receipt. Legacy opt-in does not make protected writes unguarded.

**Acceptance cases (NotRun):**

- B109-01-A: Response lost after durable effect: exact original receipt resolved from owner without duplicate.
- B109-01-B: Changed request with same key conflicts; owner effect history is untouched.


## HTTP retry status versus durable domain receipt

### Ownership

This file owns API request claim and safe scoped replay of its representation.

### Does not own

This file does not own committing a domain effect or undoing a valid commit on cancellation.

### Invariants

Legacy claim-before-work and stored response remain compatibility. Protected writes persist a canonical original owner intent binding before effect admission. A stale in-flight HTTP claim is not proof of failure or success: query original owner outcome and return committed receipt, authorized denial or unresolved. Never restart a protected write under a new ID after lost reply.

### Integration

~~~text
Scoped write and original authority receipt
   ↓
HTTP retry status versus durable domain receipt
   ↓
HTTP clients and verified retry responses
~~~

### Scalability

Bound retained replay representations without truncating a cached answer into authoritative result.

### Determinism

Bind route schema, scope, authenticated actor and semantically relevant request inputs to the original operation.

### Resource safety

Recheck read authority on replay and prevent private result leakage after revocation.

### Errors

IntentConflict, EffectUnresolved, ReplayScopeDenied.

### Serialization

Request/owner operation IDs, request class and safe outcome with typed receipt reference.

### Testing

**Proposed; NotRun.** A durable ledger commit loses reply and client cancels. Original retry returns one receipt after owner lookup; no undo and no second write.


## Canonical future module surface reconciliation (NotRun)

The planned companion `rust/apps/api-server/src/idempotency/mod.rs.md` is reconciled here, retaining the pinned active flat implementation only. The direct planned child descriptors are `claim_binding.rs`, `middleware.rs`, `operation_identity_binding.rs`, `recovery/mod.rs`, `replay_binding.rs`, `request_fingerprint.rs`, `request_key.rs`, `resolution/mod.rs`, `response_receipt.rs`, `scope_binding.rs`. The nested root is not created. Preserve existing public interface and compatibility until separately qualified migration.

### Ownership

This file owns the idempotency module surface contract for Api Server `idempotency`. The planned target `src/idempotency/mod.rs` appears in the [pinned master](../API-SERVER-DESIGN.md) at source line 3398.

### Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

### Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. Expose only mapped local interfaces: `claim_binding.rs`, `middleware.rs`, `operation_identity_binding.rs`, `recovery/`, `replay_binding.rs`, `request_fingerprint.rs`, `request_key.rs`, `resolution/`, `response_receipt.rs`, `scope_binding.rs`. Imports perform no work and confer no authority. Keep the [existing flat module](idempotency.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved original business intent and durable owner evidence
   ↓
idempotency module surface
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible idempotency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [A04](../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### Distinct planned acceptance A04 (NotRun)

Given ten inert interface descriptions, a supplied original operation O1 and reported outcome Unknown despite a response observation, preserve all ten descriptors and the Unknown status. No middleware execution, operation creation or receipt lookup occurs; the flat module remains active.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/apps/api-server/src/idempotency.rs` to the master-planned future façade `rust/apps/api-server/src/idempotency/mod.rs` (master `rust/apps/api-server/API-SERVER-DESIGN.md:3398`). The current flat module remains the single active implementation. Current source SHA-256: `2eda737db09bd636a8012a8fbd8568c9b3066bba1b35d08ff6b0a613c2d915e7`, predecessor design SHA-256: `e43313f5e04214fb1a4a370cd7a9318b3e52de1422edbdcd51e08443631878b6`. The current owner contract describes: Bind tenant/Book, operation, canonical digest and identity to original durable outcome; resolve unknown responses separately.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `idempotency.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `CLAIM` (L41), `guard` (L50), `guard_with_query` (L55), `CLAIM_LIFETIME_SECONDS` (L350).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
idempotency flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`middleware.rs.md`](idempotency/middleware.rs.md) (SHA-256 `c1efa9ae46e54a644b3b525dac217f3981f4f5e0e730d071431a8497e0eac323`).
- [`request_key.rs.md`](idempotency/request_key.rs.md) (SHA-256 `c65646ba4d63c037ddd027f4030bb01689040235699feca796762a64e537766e`).
- [`operation_identity_binding.rs.md`](idempotency/operation_identity_binding.rs.md) (SHA-256 `b5025d82e3b3cb3d04deac593c4c30886a57cf48bcbc3c54d4764308a0af654d`).
- [`request_fingerprint.rs.md`](idempotency/request_fingerprint.rs.md) (SHA-256 `1df0cf7593c41c823a87d679070c616fb11a8ac4d6144ae393ee860443d312f4`).
- [`scope_binding.rs.md`](idempotency/scope_binding.rs.md) (SHA-256 `bc90d52487e027ccea6f13399b68341944dea14c35b565cc7624cee9774ec612`).
- [`claim_binding.rs.md`](idempotency/claim_binding.rs.md) (SHA-256 `09accfc7a09c8a170aaab961fd30599907149086f67dc725a506df2e636d5d89`).
- [`replay_binding.rs.md`](idempotency/replay_binding.rs.md) (SHA-256 `3d8b1d0538e19bba1db8513a00815c54b2b55ae5a522070dcae78af932885d96`).
- [`response_receipt.rs.md`](idempotency/response_receipt.rs.md) (SHA-256 `cca1abdb22788d2a073328b6d4f02f4a681dfab927be1e34e4f341917be614e2`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-1902 (NotRun).** Compare the pinned `CLAIM` declaration at source line 41 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: No local test function was identified by the source inventory; trace existing consumers and test targets before cutover. No source migration, build, or runtime acceptance was performed.

---

## Reconciled contract: HTTP replay versus transactional sync receipts

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## HTTP replay versus transactional sync receipts

### 14.1 Document identity

**Work package** HTTP replay versus transactional sync receipts · P2, P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/idempotency.rs` · **Design path** `rust/apps/api-server/src/idempotency.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5fe0029da13ad7628b3f01b3036044d71fef1b59` · **Review** Current claim, fingerprint, replay and update flow and lib.rs composition reviewed.

**Authority and responsible component** API middleware owns legacy HTTP matching. Semantic sync storage owns durable write receipts.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Preserve the legacy HTTP middleware contract while making v2 replay authoritative only through scoped durable command receipts.

### 14.3 Existing implementation

The generic middleware records separate claim and outcome rows keyed by headers and request fingerprint. It wraps the tenancy-guarded records router in lib.rs. Earlier claims may therefore be considered outside that guarded router. The separate writes do not prove atomic sync effects.

### 14.4 Architectural design

Select the semantic replay path only for recognized versioned sync commands. Move required admission ahead of any protected cached result. Durable receipt lookup and projection reauthorize all replay.

### 14.5 Directory and file structure

idempotency.rs owns compatibility wrapping. API composition owns placement; sync storage owns the atomic receipt and fingerprint.

### 14.6 File-level specifications

Route-class-aware dispatch chooses legacy HTTP replay or the authenticated sync handler. The latter passes the structured command fingerprint and scoped batch identity to the semantic port.

### 14.7 Behavioural contracts

Authorize first. Do not run both claim systems for the same v2 command. Return exact v2 receipt on authorized identical replay. An unresolved state cannot be synthesized from a stale in-progress HTTP claim.

### 14.8 Data contracts

Keep legacy claim keys and status compatibility. V2 receipts use storage-scoped actor, device, Book and batch key plus immutable digest.

### 14.9 Financial invariants

Legacy response caching cannot establish posting, durable synchronization or correctness after restart.

### 14.10 Error handling

Redact internal claim errors. Expired authority or scope mismatch discloses no receipt. Map uncertain commit to typed recoverable failure.

### 14.11 Integration

Align route metadata, tenant middleware order and operation identity parsing. Validate local, hosted and sync middleware composition with protected effects and reads.

### 14.12 Migration

Inventory legacy clients and claims. Change only recognized v2 routing first. Reconcile historical uncertain outcomes before a client switches formats for new operations.

### 14.13 Security and privacy

Require current session, membership and action evidence on replay. Keep cached response bodies protected and bounded and no credential logs.

### 14.14 Resource management

Enforce stream/decode limits before storage access. Bound legacy cached bodies and apply configured receipt retention only with replay horizon evidence.

### 14.15 Implementation sequence

Specify route marker and auth extraction → implement semantic receipt integration → validate protected read ordering → run compatibility and replay tests.

### 14.16 Verification

Plan v2_skips_legacy_claim_writes, admission_precedes_cached_result, and timeout_replays_only_the_same_semantic_command.

### 14.17 Acceptance criteria

D4 remains pending confirmed router composition and receipt transaction port. Release requires no unauthorized cache disclosure and no double handling of the same request.

### 14.18 Outstanding decisions

No changes to current middleware behavior have been made.

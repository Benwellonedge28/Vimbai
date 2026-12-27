# records.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| `POST /books` keeps the `currency` it is sent. Until 2026-12-27 it was ignored and every Book kept dollars | `apps/api-server/tests/money_of_the_book_http.rs`: `a_book_in_yen_sells_in_whole_yen`, `a_book_in_dinars_sells_to_the_third_decimal_place` |
| An unknown currency is refused before anything is written | `a_book_is_not_opened_in_money_nobody_knows` |
| `GET /currencies/catalogue` answers from `vimbai_currency` and says which money has ended and what replaced it | `the_catalogue_says_which_money_has_ended` |

**Contract:** TRUST7-004 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs). Pinned source sampled (f52bb25cf1e97594c0075e41950c32098ef6230b). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Keep read/write authorization, trusted scope, query cut and owner acceptance distinct. Protected resource absence and inaccessible results stay safely non-disclosing.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecordScopeNotQualified before owner mutation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-004-A1

Same label under two Books: foreign view and edit touch neither record. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Apply typed scope at every record boundary

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f52bb25cf1e97594c0075e41950c32098ef6230b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Engine owns scope enforcement and Records effects

**Typed input and preconditions:** Authenticated principal context, Book ID, declared route membership mode and owner policy evidence; pinned distinguishes user and Book scope helpers..

**Required result:** Keep Book-only versus user routes and preserved prefixes; validate effective context for protected records; join to same-scope receipt where effect asserted.

**Failure/no-effect boundary:** Do not use route presence, path scope or permissive default as grant or data result.

**Acceptance cases (NotRun):**

- B109-04-A: Approved user-only route works without Book where declared; Book-only route requires Book authority.
- B109-04-B: Authorized access to Book A does not admit unrelated Book B record.


## Batch 111 readiness rider: Keep transport acknowledgment separate from offline owner receipt

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f52bb25cf1e97594c0075e41950c32098ef6230b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Record routes and separate ledger owner

**Typed input and preconditions:** Scoped request, route version and original operation ID; pinned retains prefixed routes and uses trusted request context..

**Required result:** Route alias compatibility preserved; typed outcome distinguishes provisional, unknown, committed and replica-applied.

**Failure/no-effect boundary:** No promotion to financial posting from scope or HTTP success.

**Acceptance cases (NotRun):**

- B111-17-A: Authorized draft response exposes provisional status only.
- B111-17-B: Unavailable backend leaves outcome unresolved and retry uses original ID.


## Reconciled implementation contract: POS report aliases: unbucketed legacy totals do not claim full coverage

### Ownership

This file owns Own the scoped HTTP route evidence and unchanged alias/shape compatibility of the two registered POS sales summary routes.

### Does not own

This file does not own taking persistence, exact money arithmetic, verified Inventory availability, external POS API behavior, settlement, or Ledger posting.

### Invariants

Both aliases call the same scoped handler and merge query/body via existing helper. The owner service reads at most 5000 rows before device/date filtering and echoes group_by instead of actually building time buckets. Legacy totals use rounded float display; do not claim interval completeness, per-bucket computations or settled funds without independent versioned coverage/evidence.

### Integration

~~~text
Authorized synthetic Book scope, fixed device ID, query/body precedence fixture and exact stored taking candidates
   ↓
POS report aliases: unbucketed legacy totals do not claim full coverage
   ↓
Existing POS sales-summary route readers and a proposed separately versioned exact owner-evidence projection
~~~

### Scalability

Hold legacy shape and verify a bounded 5001-row isolated fixture merits incomplete coverage; do not extend legacy lists or silently retrofit claims

### Determinism

Pin same Book, device, date endpoints and graph snapshot for both aliases; preserve existing merge precedence and timestamp treatment

### Resource safety

Read-only test fixtures; no provider traffic, active sales, settlements, or inventory effects; keep foreign Book IDs out of errors

### Errors

Legacy 200 plus a group_by string is display-only and not a completeness verdict; new readiness state must distinguish unknown scope/cut from genuinely empty qualified results

### Serialization

Legacy JSON numeric totals and group_by echo unchanged; separate proposed exact decimal amounts, scope/cut and coverage tag in an explicitly versioned shape

### Testing

**Proposed; NotRun.** On the anchored scoped-route rider, compare both aliases for matching fields with query/body and group_by cases, exact preserved source cuts and a synthetic row beyond the bounded list. Assert no posted/settled inferences and mark fixture NotRun.

---

## Reconciled contract: Book synchronization HTTP adaptation

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Book synchronization HTTP adaptation

### 14.1 Document identity

**Work package** Book synchronization HTTP adaptation · P2, P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/records.rs` · **Design path** `rust/apps/api-server/src/records.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `9a4157eaf1488c58343ebae77b0c220d67e4bae2` · **Review** Book membership, device, entry and nearby route registration and scope helpers checked. Whole file was not inspected.

**Authority and responsible component** API records owns transport scope and projection. Domain and store own sync semantics.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Map approved v2 entry requests, Book membership and device routes to verified engine commands.

### 14.3 Existing implementation

Book handlers extract Book from path and scope_of from headers. Push merges body and query, and pull parses query through merged_request. Device and membership routes coexist on the same record router.

### 14.4 Architectural design

Resolve one authoritative path Book, compare any selector, and pass private actor context and parsed typed request. Put protected admission ahead of replay and domain dispatch.

### 14.5 Directory and file structure

Document only the Book route family in this supplement. Scope middleware, generic idempotency, wire decoders and sync commands each retain ownership.

### 14.6 File-level specifications

Use decode_push_v2 and decode_pull_v2 adapters returning a validated DTO; route to sync application port and project the typed receipt or page.

### 14.7 Behavioural contracts

Reject duplicated selectors, unknown v2 or invalid body before scope-sensitive state changes. Respond to v2 protocol marker and errors consistently. Legacy paths remain separate parser behavior.

### 14.8 Data contracts

In v2 preserve exact sequence text and endpoint-defined fields. Scope data comes from verified context and request path, never merged JSON or query identity.

### 14.9 Financial invariants

API response describes confirmed receipt. It cannot substitute for financial domain authorization or locally applied cursor.

### 14.10 Error handling

Use stable transport codes and no sensitive provider details. No legacy successful body may masquerade as v2.

### 14.11 Integration

Qualify hosted Go mount rewrite, direct engine, local runtime and dedicated sync runtime. Existing tests exercise normal records serving.

### 14.12 Migration

Measure legacy consumers, stage version negotiation and classify unsupported clients. Drain existing legacy operations before enforcing retired semantics.

### 14.13 Security and privacy

Do not rely on raw identity headers for final authorization. Reject scope inconsistencies and bind all responses to current actor/Book.

### 14.14 Resource management

Use profile admission budgets and one bounded body parse with checked frame sizes and exact sequences.

### 14.15 Implementation sequence

Land normalized scope and decoder, then typed storage and receipt path, then compatibility and runtime tests.

### 14.16 Verification

Plan v2_push_does_not_merge_query, book_path_header_must_agree, revoked_actor_cannot_replay_receipt, and protocol_marker_survives_each_runtime.

### 14.17 Acceptance criteria

D4 for this route family requires actual gateway forwarding and version registration, storage port signature and tested wire/authority integration.

### 14.18 Outstanding decisions

Whole-file records spec remains pending. Current adapter and tenant migration are proposals. No runtime tests.

# records.rs design contract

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

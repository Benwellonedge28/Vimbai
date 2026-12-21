# service_bank_feed.rs design contract

**Batch 072 implementation handoff reconciliation.** Preserve existing feed runtime routes and behavior; a feed acknowledgement is not an authoritative complete statement. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-013 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/service_bank_feed.rs). Pinned source sampled (f903db83cedfef6378d9ee36992a6de4fb19c088). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Verify source profile, dedup by original scoped position and digest, route authorized observation through feed owner, never direct post.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankFeedEvidenceConflict prevents overwrite or posting. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-013-A1

Exact replay yields original observation; changed digest under same position refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Preserve Bank Feed service prefix and noncustodial scope

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f903db83cedfef6378d9ee36992a6de4fb19c088`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway routing and Banking domain

**Typed input and preconditions:** Versioned route identity, HTTP method, BookScope, original prefix, provider evidence; pinned mounts with full prefix to avoid overlap..

**Required result:** Preserve each scoped route contract and owner receipts; a sync response reports observation, not reconciliation, posting or settlement.

**Failure/no-effect boundary:** No namespace stripping to choose a neighboring domain. No outward financial transfer or clearing claim.

**Acceptance cases (NotRun):**

- B109-06-A: Bank-feed rules and neighboring service rules each resolve their original owner.
- B109-06-B: A synced transaction without matched Accounting receipt remains observed only.


## Reconciled source-bound implementation handoff (NotRun)

Pinned source [service_bank_feed.rs](service_bank_feed.rs) line 252. The pinned sync history route delegates the supplied record query to the service owner.

Required invariant: The read-side history record preserves the original sync operation identity, observed status and independent owner result; no read implies complete import or journal posting.

Proposed acceptance (NotRun): Two sync-history records have identical timestamps but distinct operation IDs, one observation is incomplete; return both separately without treating them as applied postings.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/api-server/src/service_bank_feed.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/service_bank_feed.rs). Start at the pinned review anchor **type GraphState**, line 29; an anchor is not a verified runtime effect.

#### Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Revision 20, source observation at 2187ba166dcc (Git blob f903db83cedfef6378d9ee36992a6de4fb19c088): The bank feed adapter exposes legacy statuses from the domain; route success is not a durable completion result.

Proposed protected behavior: Leave legacy paths addressable. Protected endpoints construct scope from authorized connection and server-owned Book context, bind operation digest, and return a statement or observation receipt pointer only after qualified readback. Lookups after reconnect use original keys and current reader authority.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

#### Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/service_bank_feed.rs
   ↓
qualified view or downstream adapter
```

#### Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

#### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

#### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

#### Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

#### Serialization

Protected representation: Return batch cut and item disposition counts separately, including Unresolved. Never pass full provider payloads into diagnostic errors.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

#### Testing

Proposed acceptance IDs IE04, IE06, IE19 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

#### service_bank_feed.rs design contract

**Batch 072 implementation handoff reconciliation.** Preserve existing feed runtime routes and behavior; a feed acknowledgement is not an authoritative complete statement. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-013 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/service_bank_feed.rs). Pinned source sampled (f903db83cedfef6378d9ee36992a6de4fb19c088). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Verify source profile, dedup by original scoped position and digest, route authorized observation through feed owner, never direct post.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankFeedEvidenceConflict prevents overwrite or posting. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-013-A1

Exact replay yields original observation; changed digest under same position refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Preserve Bank Feed service prefix and noncustodial scope

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f903db83cedfef6378d9ee36992a6de4fb19c088`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway routing and Banking domain

**Typed input and preconditions:** Versioned route identity, HTTP method, BookScope, original prefix, provider evidence; pinned mounts with full prefix to avoid overlap..

**Required result:** Preserve each scoped route contract and owner receipts; a sync response reports observation, not reconciliation, posting or settlement.

**Failure/no-effect boundary:** No namespace stripping to choose a neighboring domain. No outward financial transfer or clearing claim.

**Acceptance cases (NotRun):**

- B109-06-A: Bank-feed rules and neighboring service rules each resolve their original owner.
- B109-06-B: A synced transaction without matched Accounting receipt remains observed only.


---

#### F0458 · rust/apps/api-server/src/service_bank_feed.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/service_bank_feed.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/service_bank_feed.rs.md)

Source Git blob: f903db83cedfef6378d9ee36992a6de4fb19c088. Companion SHA-256: bf13c9f66f2f180c7b21372056b1f60be0398bd1e46c2976966485f4614140fa.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [type GraphState, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/service_bank_feed.rs#L29)
- [fn through, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/service_bank_feed.rs#L32)
- [fn organization, L44](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/service_bank_feed.rs#L44)

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

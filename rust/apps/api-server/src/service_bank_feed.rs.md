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

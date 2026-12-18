# ledger_http.rs design contract

**Contract:** TRUST9-011 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/ledger_http.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compare immutable accepted journal and durable receipt through HTTP under exact qualified scope.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LedgerHttpStatusMismatch if request success lacks owner outcome. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-011-A1

Lose ACK and resolve original; foreign same-label ledger remains nondisclosed. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Separate arithmetic API results and storage outcomes

[Review scope](../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8652463b41b01c9adffd6fd6ba9f3937f2937d8f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger HTTP qualification lane

**Typed input and preconditions:** Pinned validation fixtures check balanced versus one-cent difference; require actual named recovery input for new gate..

**Required result:** Assert legacy arithmetic and independent isolated actual stored records as separate evidence categories.

**Failure/no-effect boundary:** Scripted graph and matching status prove no persistence or receipt.

**Acceptance cases (NotRun):**

- B110-23-A: Balanced validation succeeds with recovery NotRun.
- B110-23-B: Bad balance is rejected with original synthetic ledger unchanged.

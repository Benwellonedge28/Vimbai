# statement.rs design contract

**Contract:** TRUST8-066 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/statement.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Generate scoped reproducible statement with exact ordered lineage and explicit coverage.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostStatementIncomplete withholds certified total if mandatory pool unavailable. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-066-A1

Direct 7 and overhead 3 yield 10; unknown overhead does not become 0. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Publish cost statement on immutable qualified source cuts

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `194a60b49ed279773a6a4488c20585f3d237ca3e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing derives, Reporting/Accounting approve

**Typed input and preconditions:** StatementId, opening/closing stock cuts, eligible purchases/carriage, exact units and source revisions; pinned derives COGS and can append expense rows..

**Required result:** Preserve compatibility but bind a protected statement revision and total to named validated inputs; duplicate expense operation resolves original evidence.

**Failure/no-effect boundary:** Do not silently revise previous cost statement or infer COGS from unqualified closing quantity.

**Acceptance cases (NotRun):**

- B113-23-A: Eligible stocks and purchases reproduce exact gross profit with independent receipts.
- B113-23-B: Identical figure derived from unavailable closing count cannot qualify publication.

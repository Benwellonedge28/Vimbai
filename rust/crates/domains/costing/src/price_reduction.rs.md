# price_reduction.rs design contract

**Contract:** TRUST8-065 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/price_reduction.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Calculate proposed modeled price from exact effective base and approved reduction context; rounding separate and no catalogue write.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PriceRuleScopeMismatch refuses operation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-065-A1

10% of 125 yields exact 12.5 reduction and 112.5 estimate only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Keep margin recommendations advisory

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e723fa2233cac22b2cec545c2e2e08fc6b8dbdde`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing advisory owner

**Typed input and preconditions:** PriceRevision, exact scenario, CostCut and compatible quantity; pinned reports null break-even with nonpositive contribution..

**Required result:** Return exact comparative value and explicit impossible break-even when appropriate, without trigger or repricing.

**Failure/no-effect boundary:** Recommendations never alter price catalog, stock or recognized margin.

**Acceptance cases (NotRun):**

- B113-22-A: Fractional input stays exact on qualified basis.
- B113-22-B: Nonpositive contribution is impossible break-even, not zero necessary sales.

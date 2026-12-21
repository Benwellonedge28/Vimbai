# File companion: gateway/go/middleware/circuit_breaker.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/middleware/circuit_breaker.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Keep upstream admission separate from business result

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d865e6b5cc9c1c030bd52292ac1586c49cdc4faa`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway resilience owner

**Typed input and preconditions:** Pinned standalone predicate has specific fallback sample/ratio semantics and open wrapper returns unavailable..

**Required result:** Record named breaker policy and distinguish rejected before dispatch from attempted/unknown. Test assembled call graph separately from helper.

**Failure/no-effect boundary:** An open breaker response does not confirm that a separate earlier attempt had no effect.

**Acceptance cases (NotRun):**

- B109-14-A: Synthetic low sample stays below legacy trip threshold under its documented policy.
- B109-14-B: Once breaker is open a new fixture call is rejected before dispatch; existing unknown operation stays unresolved.


## Implementation upgrade

Circuit-open responses describe admission to the downstream service, not reversal or cancellation of previous successful effects; preserve any prior exact receipt obtainable independently.

## Proposed acceptance (NotRun)

Mock successful write with receipt R, then use repeated read failures to open breaker. New operation refuses before downstream call; original operation still resolves to R through designated test read path.

# File companion: gateway/go/middleware/auth_test.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/middleware/auth_test.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Retain anonymous and scoped actor regression cases

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fbc8a704f42c7bc1cba0c395bf7cdeb774b58541`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway qualification owner

**Typed input and preconditions:** Pinned test source exercises engine token, open-route treatment and unauthenticated identity door..

**Required result:** Test defined compatibility contracts independently from applied business effects; include distinct valid Book selector and access evidence cases.

**Failure/no-effect boundary:** No requirement that a passing auth-layer test provides verified Book membership.

**Acceptance cases (NotRun):**

- B109-18-A: Valid authenticated fixture keeps requested Book selector separate from grant result.
- B109-18-B: Ordinary public fixture invokes only declared handler with no verified actor.

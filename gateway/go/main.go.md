# File companion: gateway/go/main.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/main.go). [Gateway design](GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Separate scoped routing, retry and durable effect

[Review scope](../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3406cedc9ab01ff607cbadcdc38e3e5542608e5a`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway transport; domain owner confirms effects

**Typed input and preconditions:** Pinned constructs route proxies and per-target breaker with buffered per-attempt behavior; inputs route revision, method, operation identity and retry policy..

**Required result:** Resolve route rewrite exactly and retry only authorized replay-safe operations; unknown mutation goes to same-ID outcome lookup.

**Failure/no-effect boundary:** Do not reconstruct a fresh mutation or equate successful proxy with commit.

**Acceptance cases (NotRun):**

- B109-11-A: Two prefixes sharing target retain separate rewrite policy.
- B109-11-B: Timed-out synthetic write requires original outcome lookup without a second effect.


## Implementation upgrade

A request-body replay buffer is not an idempotency guarantee. Refuse an automatic second write invocation after an uncertain first write unless the owner supports reconciliation under its original operation.

## Proposed acceptance (NotRun)

Mock owner records a document then returns a retryable failure. Gateway returns unknown with original operation reference; mock write count remains one while independent lookup confirms original record.

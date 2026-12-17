# File companion: gateway/go/middleware/ratelimit.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/middleware/ratelimit.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Local capacity limits are not entitlements

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `51329b3c87ba63d90f0aa9858be14d2aa4c77e06`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway traffic control

**Typed input and preconditions:** Pinned per-client token buckets with stale cleanup, route overrides and headers; declare actual traffic grouping and local deployment..

**Required result:** Retain compatible headers and local attribution; admission remains separate from validated actor and Book policy. Document local scope.

**Failure/no-effect boundary:** No distributed quota or durable grant inferred from local counters.

**Acceptance cases (NotRun):**

- B109-16-A: Synthetic exhausted bucket refuses without downstream dispatch.
- B109-16-B: Two instances with passing local counters do not establish global quota.

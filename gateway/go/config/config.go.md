# File companion: gateway/go/config/config.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/config/config.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Record resolved routes and explicit prefix policy

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `4e429d882a5cc372f48a7de641f6befa85393495`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway configuration owner

**Typed input and preconditions:** Pinned merges dynamic service catalog and observes optional StripPrefix; inputs ConfigRevision, catalog digest and RouteId..

**Required result:** Preserve explicit false versus omitted and produce exact route manifest or bounded unavailable state for dependent routes.

**Failure/no-effect boundary:** Startup success cannot certify a missing or invalid catalog.

**Acceptance cases (NotRun):**

- B109-09-A: Explicit false remains distinguishable from omitted in test resolution.
- B109-09-B: Unavailable catalog prevents qualified dependent-route readiness without pretending unrelated routes vanished.


## Implementation upgrade

Preserve absent strip_prefix as the documented legacy default while treating explicit false as distinct. File read or JSON failure must not be interpreted as a successful empty new route edition.

## Proposed acceptance (NotRun)

Load three mock registries: omitted field yields true, explicit false yields false, invalid JSON retains last qualified catalogue and alerts configuration health rather than clearing routes.

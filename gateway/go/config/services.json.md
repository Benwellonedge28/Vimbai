# File companion: gateway/go/config/services.json

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/config/services.json). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Version the gateway-engine route catalog

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `39757ec9167adda8064550ad16ed2536019e24d0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway config coordinated with owner services

**Typed input and preconditions:** Pinned catalog records service name, path, target, port, auth and optional prefix; inputs exact retained digest and compatibility mapping..

**Required result:** Validate each approved public route resolves one expected owner/rewrite across packaged gateway and engine manifests. Keep named scope explicit.

**Failure/no-effect boundary:** Catalog entry never proves a route was actually served or grants a caller permission.

**Acceptance cases (NotRun):**

- B109-10-A: Synthetic route with preserved prefix reaches matching owner fixture only.
- B109-10-B: Packaged engine and gateway have differing route manifest digests: hold cutover pending qualified compatibility.


## Implementation upgrade

Preserve the existing historical prefix policy for the two calculation-api costing aliases; catalogue entry describes route identity and does not certify backend readiness.

## Proposed acceptance (NotRun)

Read the absorption-costing and absorption-costing-statement routes under mock startup. Keep both distinct preserved prefixes while unavailable calculation backend reports not ready, not route missing.

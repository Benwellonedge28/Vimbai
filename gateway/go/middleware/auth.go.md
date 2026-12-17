# File companion: gateway/go/middleware/auth.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/middleware/auth.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Forward verified actor context without inventing grants

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1184d99a8a1e4d26f2c3b6ce0c2808a0ef9d32cf`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway authentication transport; Identity and Tenancy authorities separate

**Typed input and preconditions:** Pinned clears caller identity headers before routing and projects claims for authenticated requests..

**Required result:** Keep public path anonymous and authenticated actor linked to trusted credential output; fresh Book access and commit proof required independently.

**Failure/no-effect boundary:** Public route cannot carry a verified actor by default and claim role alone is not a grant.

**Acceptance cases (NotRun):**

- B109-17-A: Valid approved synthetic credential produces expected verified actor.
- B109-17-B: Ordinary anonymous public identity request has no downstream verified actor.

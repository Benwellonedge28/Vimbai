# File companion: gateway/go/utils/jwt.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/utils/jwt.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Preserve access token compatibility without granting membership

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `74ddb5c73370d639b1096ac381241eb06950d6cf`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity verification and gateway adapter

**Typed input and preconditions:** Pinned current sub and legacy user_id handling, expiry checks and refresh exclusion..

**Required result:** Resolve supported access credential to one typed actor and apply current Book policy independently.

**Failure/no-effect boundary:** Expiry or refresh-only purpose yields no actor for business resource. No token in fixture logs.

**Acceptance cases (NotRun):**

- B109-21-A: Current authorized synthetic access fixture resolves its expected sub.
- B109-21-B: Naturally expired access fixture supplies no actor.

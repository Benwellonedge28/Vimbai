# File companion: gateway/go/utils/jwt_test.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/utils/jwt_test.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Cover old and new credential purposes explicitly

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `54a8b98b3b57e0bb364640539f9f5b4cfcf12a6b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway qualification owner

**Typed input and preconditions:** Pinned fixtures specify modern sub, legacy user_id, nameless refusal, refresh exclusion and expiry..

**Required result:** Keep compatibility tests with synthetic keys and assert purpose, expected actor identity and non-production-only fixture inputs.

**Failure/no-effect boundary:** Test coverage is not run evidence or Book membership proof.

**Acceptance cases (NotRun):**

- B109-22-A: Valid synthetic older access shape still identifies the expected principal.
- B109-22-B: A normal valid fixture refresh credential works only on its separately scoped exchange contract, not business access.

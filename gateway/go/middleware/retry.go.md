# File companion: gateway/go/middleware/retry.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/gateway/go/middleware/retry.go). [Gateway design](../GO-GATEWAY-DESIGN.md).


## Batch 109 readiness rider: Distinguish standalone retry helper from wired proxy

[Review scope](../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9bf9db7ccd4f71b8faadf3e9c2063a713b9d3b13`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway transport owner

**Typed input and preconditions:** Pinned wrapper retries selected returned error classes with capped backoff and is distinct from main proxy handling..

**Required result:** Keep bounded read retries under declared policy and original scope; qualified mutation requires owner replay semantics, not transport optimism.

**Failure/no-effect boundary:** Wrapper nil return is not independent evidence of downstream status classification, attempted count or commitment.

**Acceptance cases (NotRun):**

- B109-15-A: Nonretryable typed result stops next attempt.
- B109-15-B: Assembled proxy replay test uses observed attempt records, not standalone helper result.


## Implementation upgrade

The legacy middleware calls the same downstream handler again based on error status even though it cannot reset a committed response. Restrict retry to a separately qualified replayable operation, and never append a second response to already exposed bytes.

## Proposed acceptance (NotRun)

Mock read emits one chunk and then returns retryable status. Assert no duplicate first chunk or repeated operation after bytes were exposed; report partial explicitly. With zero output and qualified read, mock may retry cleanly.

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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [gateway/go/utils/jwt_test.go:62](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/gateway/go/utils/jwt_test.go#L62).

Observed source: The pinned test declaration separates refresh purpose from access purpose. It does not show that this test ran or that actual credentials are safe.

Required boundary: Test evidence must bind intended purpose, expected refusal and observed status; keep unexecuted test distinct from verified refusal and never record sensitive token values.

**File-specific proposed acceptance (NotRun):** Synthetic test report references TestARefreshTokenIsNotAnAccessToken, expected refusal and absent execution evidence. Report NotRun; a later isolated result needs matching source revision and no protected effect. No live token or authentication. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns verification fixture and assertions in [`gateway/go/utils/jwt_test.go`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt_test.go). Start at the pinned review anchor **func signed**, line 12; an anchor is not a verified runtime effect.

## Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob 54a8b98b3b57e0bb364640539f9f5b4cfcf12a6b): Token utilities have dedicated tests.

Proposed readiness behavior: Use synthetic claims and expiry checks; verify refusal before owner dispatch.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
gateway/go/utils/jwt_test.go
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

## Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Use test-only data and deterministic fixture encoding; do not change production serialization.

## Testing

Proposed acceptance IDs GW02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0407 · gateway/go/utils/jwt_test.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt_test.go) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt_test.go.md)

Source Git blob: 54a8b98b3b57e0bb364640539f9f5b4cfcf12a6b. Companion SHA-256: a9e68df782e85b9e2861427c7dd06bb17c93ff0cbf6fc4a47740a701d5b706d0.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/go.mod): application/module review. Review type: test. Static source verified; runtime NotRun.

#### Review anchors

- [func signed, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt_test.go#L12)
- [func TestTheEngineSubjectNamesTheCaller, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt_test.go#L21)
- [func TestAnOlderTokenKeepsNamingItsOwnUser, L41](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt_test.go#L41)

Local test declarations located: 5; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

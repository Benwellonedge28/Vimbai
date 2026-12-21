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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [gateway/go/middleware/auth_test.go:70](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/gateway/go/middleware/auth_test.go#L70).

Observed source: The pinned test declaration explicitly distinguishes a client-supplied identity label from a verified caller. Its declaration is not execution evidence.

Required boundary: The test report must record the expected unqualified subject outcome separately from the actual observed result; typed refusal and zero protected effects are required before any success claim.

**File-specific proposed acceptance (NotRun):** Synthetic fixture report names TestAClientCannotNameItsOwnUser with expected unauthenticated state and no execution result. Keep NotRun; a recorded pass additionally requires the matching source revision and no protected effect evidence. No live credentials or requests. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns verification fixture and assertions in [`gateway/go/middleware/auth_test.go`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth_test.go). Start at the pinned review anchor **func authToken**, line 16; an anchor is not a verified runtime effect.

## Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob fbc8a704f42c7bc1cba0c395bf7cdeb774b58541): Tests explicitly verify injecting caller from token and refusing forged identification.

Proposed readiness behavior: Add assertions that optional auth/route change never broadens scope or retain stale identity.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
gateway/go/middleware/auth_test.go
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

Proposed acceptance IDs GW02, GW03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0400 · gateway/go/middleware/auth_test.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth_test.go) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth_test.go.md)

Source Git blob: fbc8a704f42c7bc1cba0c395bf7cdeb774b58541. Companion SHA-256: d4e884fd7a13b0d16733c5b4a26e92c922a855bcabb7e660e771aa06f1417f6a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/go.mod): application/module review. Review type: test. Static source verified; runtime NotRun.

#### Review anchors

- [func authToken, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth_test.go#L16)
- [func TestTheCallerIsNamedDownstreamFromTheToken, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth_test.go#L28)
- [func TestAClientCannotNameItsOwnUser, L70](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth_test.go#L70)

Local test declarations located: 4; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

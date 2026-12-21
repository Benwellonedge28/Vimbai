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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [gateway/go/middleware/ratelimit.go:14](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/gateway/go/middleware/ratelimit.go#L14).

Observed source: The pinned middleware declares a configurable resource-admission limit and enablement field; this is an operational resource guard, not a product semantic limit.

Required boundary: Represent admission allowance, bounded deferral and exhaustion as distinct results based on configured resource budgets. Missing trusted client context cannot mean unlimited resources; resource diagnostics must not expose client identity or request contents.

**File-specific proposed acceptance (NotRun):** For an isolated fixture, a fictional workload has a configured budget of two work items; observed capacity is unavailable for a third. Return typed resource deferral, retain the two prior accepted observations, and no admission result for protected action. No load test or live endpoint. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`gateway/go/middleware/ratelimit.go`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/ratelimit.go). Start at the pinned review anchor **type RateLimitConfig**, line 14; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob 51329b3c87ba63d90f0aa9858be14d2aa4c77e06): Limiter uses configured defaults and token-bucket behavior.

Proposed readiness behavior: Scope quotas to authenticated actor/device and trusted edge, distinguish overload unadmitted from uncertain started request.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
gateway/go/middleware/ratelimit.go
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs GW04, GW05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0404 · gateway/go/middleware/ratelimit.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/ratelimit.go) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/ratelimit.go.md)

Source Git blob: 51329b3c87ba63d90f0aa9858be14d2aa4c77e06. Companion SHA-256: 6a6cc73aba627d5a2de266ea931f4a8ce3087974942e5b6147cf97c3b3c70dfb.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/go.mod): application/module review. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [type RateLimitConfig, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/ratelimit.go#L14)
- [func LoadRateLimitConfig, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/ratelimit.go#L31)
- [func getEnv, L50](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/ratelimit.go#L50)

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

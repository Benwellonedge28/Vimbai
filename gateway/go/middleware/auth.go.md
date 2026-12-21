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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [gateway/go/middleware/auth.go:13](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/gateway/go/middleware/auth.go#L13).

Observed source: The pinned gateway declares an authentication middleware; its comments distinguish independently verified caller context from untrusted request data.

Required boundary: Identity evidence is supplied only by authorized verification; absent or unverified identity must not become a downstream authenticated subject. Refusal has no downstream protected effect and never discloses credential contents.

**File-specific proposed acceptance (NotRun):** In an isolated synthetic request fixture, one request has a qualified fictional caller context and another has no verified identity. Assert the latter yields an unauthenticated result and no protected service effect, with no credential values in diagnostics. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`gateway/go/middleware/auth.go`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth.go). Start at the pinned review anchor **func AuthMiddleware**, line 13; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob 1184d99a8a1e4d26f2c3b6ce0c2808a0ef9d32cf): Middleware strips caller headers then writes verified token context.

Proposed readiness behavior: Ensure trusted principal extraction and token scope; optional-auth route cannot keep client-supplied caller identity.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
gateway/go/middleware/auth.go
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

Proposed acceptance IDs GW02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0399 · gateway/go/middleware/auth.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth.go) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth.go.md)

Source Git blob: 1184d99a8a1e4d26f2c3b6ce0c2808a0ef9d32cf. Companion SHA-256: b42d8c3a2d1b5fc07cca792fe10649bd92f1853f544393cdccfebc04aa6cdb49.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/go.mod): application/module review. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [func AuthMiddleware, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth.go#L13)
- [func stripCallerHeaders, L60](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth.go#L60)

Conventional test candidates, not confirmed coverage: [auth_test.go](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/middleware/auth_test.go).

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

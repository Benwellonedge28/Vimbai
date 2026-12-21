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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [gateway/go/utils/jwt.go:11](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/gateway/go/utils/jwt.go#L11).

Observed source: The pinned source declares a typed claims representation that includes distinct intended token purposes. Representation alone does not establish verification or permission.

Required boundary: A claim descriptor is never proof of a verified caller; an inappropriate purpose or unknown qualification must remain unqualified. Diagnostics never contain token bytes or sensitive claims.

**File-specific proposed acceptance (NotRun):** Two synthetic claim-report descriptors share a fictional subject label but one has no independent qualification and the other is a non-access purpose. Both are unqualified for protected actions; no credentials generated or consumed and no protected effect. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`gateway/go/utils/jwt.go`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt.go). Start at the pinned review anchor **type Claims**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob 74ddb5c73370d639b1096ac381241eb06950d6cf): Gateway keeps separate JWT utilities, not membership logic.

Proposed readiness behavior: Require expected token context and authorized issuer; invalid or stale session can't become business grant.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
provider input or owner evidence
   ↓
gateway/go/utils/jwt.go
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

## F0406 · gateway/go/utils/jwt.go

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt.go) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt.go.md)

Source Git blob: 74ddb5c73370d639b1096ac381241eb06950d6cf. Companion SHA-256: 96916da3f6859be41668781937771bec0853f0b37e5f40d1a4053e81a261503d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/go.mod): application/module review. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [type Claims, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt.go#L11)
- [func ValidateToken, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt.go#L22)

Conventional test candidates, not confirmed coverage: [jwt_test.go](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/gateway/go/utils/jwt_test.go).

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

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

---

## Reconciled contract: Hosted ingress identity context

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Hosted ingress identity context

### 14.1 Document identity

**Work package** Hosted ingress identity context · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `gateway/go/middleware/auth.go` · **Design path** `gateway/go/middleware/auth.go.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `1184d99a8a1e4d26f2c3b6ce0c2808a0ef9d32cf` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Go gateway owns hosted transport authentication. Platform identity owns verification policy and API owns authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Validate hosted request transport credentials against an approved issuer profile and forward only verified identity context.

### 14.3 Existing implementation

AuthMiddleware strips named identity headers, applies a prefix-based public exemption, parses bearer, calls utils.ValidateToken and publishes identity, role and permission headers. main.go registers it before BookContextMiddleware. The current interface forwards user attributes in headers.

### 14.4 Architectural design

Use exact registered route and method classification, a configured issuer and allowed access credential types. Send an audience-bound service assertion with verified subject and security revision, or use an approved mutually authenticated forwarding context. Engine validates the trust boundary independently.

### 14.5 Directory and file structure

auth.go owns ingress auth and sanitation. config and utils/jwt.go own configured policy/verification. book_context.go uses the same authenticated context. API tenancy gate owns protected scope checks.

### 14.6 File-level specifications

Propose a verified principal object in Echo context with subject, issuer, audience, expiry, session, strength and authority revision. Verification errors map to typed middleware errors. The forwarded envelope binds canonical route/method/deployment and no raw claim is treated as current permission.

### 14.7 Behavioural contracts

Strip reserved fields first, resolve route classification, accept anonymous only for explicit public method/route, otherwise verify identity, and forward to the next middleware with private context. Ensure asserted metadata cannot be accidentally preserved through aliases.

### 14.8 Data contracts

Selectors are transport inputs. Verified claims are evidence about identity, with authorization sourced from current policy. Use compatible claim fields only while authenticated transport is qualified.

### 14.9 Financial invariants

Ingress has no financial mutation authority. Book admission and scoped transaction rules are required before posting.

### 14.10 Error handling

Refuse missing/bad credentials with redacted 401, unsupported trust profile with startup/config error and unavailable verifier with bounded refusal. Do not return raw verifier errors.

### 14.11 Integration

main.go registers admission before book lookup. Use existing HTTP test harness and implement end-to-end engine assertion validation. Hosted and local routes share the same protected classifications.

### 14.12 Migration

Inventory callers depending on raw headers. Transition only to the approved verified forwarding profile, with both old and new transports audited until deprecation.

### 14.13 Security and privacy

Protect reserved headers at every entry, verify issuer/audience/kind/freshness, use a pinned upstream service identity and preserve redaction. Treat role/permission claims as compatibility metadata until scoped policy says otherwise.

### 14.14 Resource management

Apply configurable header, token and verification budgets. Avoid unnecessary per-request parsing and bound any cache by issuer and policy version.

### 14.15 Implementation sequence

Register route and proof contracts → configure verifier → enforce context transport → migrate downstream consumers → execute hosted API conformance.

### 14.16 Verification

Plan public_route_still_strips_reserved_headers, wrong_token_kind_does_not_enter_protected_route, and observed_authentication_precedes_membership. Use a nonproduction verifier and actual middleware order.

### 14.17 Acceptance criteria

D4 requires approved token/forwarding profiles and complete exact route classification. Integration requires direct API protection and safe audience-bound transport evidence.

### 14.18 Outstanding decisions

Confirm hosted key and trust configuration and transition plans with identity and API. No tests or freeze.

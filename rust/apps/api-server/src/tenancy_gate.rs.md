# tenancy_gate.rs design contract

**Contract:** TRUST7-005 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/tenancy_gate.rs). Pinned source sampled (07be3420b4a726b306ac9cc1e6a1fad4ec355f24). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Resolve membership, tenant and Book with current owning authorities before protection handoff. Client metadata cannot set scope.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TenancyGateDenied stops dispatch. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-005-A1

Revoke membership just before mutation and observe no owner effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Current scope drives protected HTTP admission

### Ownership

This file owns trusted caller and Book-context handoff to independent owner authorization.

### Does not own

This file does not own issuing Book grants, accepting payment as membership, or making a ledger decision.

### Invariants

Maintain ordinary legacy routing and protected owner checks. In a protected route, authentication and paid entitlement do not imply current Book membership. Pass current, independently authorized scope to the owner. Denials and stale membership must not reveal titles, counts, existence or prior cached response.

### Integration

~~~text
Authenticated scoped request and current Tenancy evidence
   ↓
Current scope drives protected HTTP admission
   ↓
Protected handler and typed access error
~~~

### Scalability

Bound context resolution and do not reuse permissions between Books; current owner gate still required.

### Determinism

Pin requested Book, actor and capability for one operation; evaluate changed membership at new decision point.

### Resource safety

Suppress forbidden metadata on denial and avoid caching protected decisions beyond permitted currency.

### Errors

BookContextUnavailable, CurrentMembershipDenied, ScopeMismatch.

### Serialization

Authenticated scope handle, route capability and minimized denial code.

### Testing

**Proposed; NotRun.** Authenticated paid user loses Book role: protected request returns denial without title, record count or metadata.

---

## Reconciled contract: rust/apps/api-server/src/tenancy_gate.rs

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## rust/apps/api-server/src/tenancy_gate.rs

Status: D2 candidate; local unclaimed design draft. Target D4.
Source commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `2672cbf8894508c994d7099e58799c8520e21f2b`. Full source inspected in Batch 368. Proposed contracts below are not implemented or frozen.

### Ownership and evidence
`guard(router, graph)` wraps `check`; `book_door` serves membership lookup. `check` skips paths using `starts_with` on BOOK_LESS, passes missing identity or Book headers and NotFound to downstream handlers, and trusts gateway-injected headers. Membership answer reads same headers. Upstream stripping and downstream enforcement not yet inspected; no deployed bypass claimed. Owns request-level tenancy enforcement, not authentication, role policy or storage ownership.

### Proposed contract
Route manifest classifies each canonical method/path as Public, AuthenticatedUnscoped, BookScoped or InternalMembership. Default unknown denied; exact segment matching after one canonical normalization; reject ambiguous encoding. `check` obtains opaque verified principal from trusted middleware extension, never raw caller headers. Resolve requested Book to canonical tenant scope and verify membership against revisioned authoritative tenancy snapshot. BookScoped missing principal -> 401, missing scope -> 400, denied or inaccessible Book -> uniform policy-defined 403/404, unavailable authority -> 503, no handler execution. Internal membership requires authenticated service identity and explicit delegated purpose; cannot be public identity route. Public routes cannot mutate protected state without separate verified capability. Pass typed scope and membership revision downstream; mutation rechecks revisions under transaction/fencing to prevent check/use race. Gateway strips untrusted identity headers; direct engine access must enforce same boundary. Membership alone never implies permission; RBAC/ABAC and operation-specific checks still required. Offline local authority allowed only for local scope with valid policy; remote stale grants cannot silently extend. Redact internal refusal detail, record bounded protected audit evidence. No global failure propagation; per-tenant resource budgets.

### Acceptance and freeze
TG01 prefix lookalike not exempt. TG02 missing principal refused on scoped route. TG03 forged identity headers ignored. TG04 missing Book refused. TG05 cross-tenant Book refused. TG06 nonexistent Book cannot reach mutation. TG07 unavailable store denies access. TG08 membership revoked between check and commit prevents mutation. TG09 direct API and gateway parity. TG10 internal membership endpoint requires service authorization. TG11 valid membership without action permission denied. TG12 offline local scope works without remote dependency. Freeze requires actual route manifest, gateway header handling, tenancy access and transactional consumer audit.


### Batch 386 — API route admission and tenancy enforcement

#### 14.1 Document identity

**Work package** API route admission and tenancy enforcement · P2, P6, P8

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/tenancy_gate.rs` · **Design path** `rust/apps/api-server/src/tenancy_gate.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `2672cbf8894508c994d7099e58799c8520e21f2b` · **Review** Complete tenancy gate. Relevant router, idempotency and tenancy access control inspected. Whole API route catalogue pending.

**Authority and responsible component** API server. Tenancy owns membership under ADR-010. Identity owns authenticated principals. Storage commits receipts under ADR-007.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Own appraisal of the verified request context before a record handler and before any receipt lookup. Tenancy owns organisation/Book membership, identity owns the verified actor and storage owns commit-time fencing.

#### 14.3 Existing implementation

`guard` wraps only the record router. `check` uses string prefixes in BOOK_LESS and reads identity/Book headers. Missing fields and a tenancy NotFound continue to the handler. `book_door` exposes a membership view operating from headers. `routed` wraps `tenancy_gate::guard` within idempotency and pagination layers despite the comment describing the opposite order. `idempotency::relevant` can return an existing claim before calling the inner handler and creates its claim in a separate write. ADR-010 prescribes organisation membership for organisation Books, but `tenancy::access::allows` still falls back to per-Book memberships when organisation membership does not grant access. Treat the latter as a material governance discrepancy.

#### 14.4 Architectural design

Classify every registered route/method with an explicit enforcement policy: public, authenticated without Book, Book operation, internal membership lookup, or approved public verification. The cluster gateway verifies transport/identity ingress and forwards authenticated context with a service proof. The local gateway supplies the same context through a server-only extension. The API validates that context before protected routing and consumes the canonical tenancy answer.

#### 14.5 Directory and file structure

`tenancy_gate.rs` owns route admission. Router composition in `lib.rs` determines ordering. `records.rs` and route descriptors resolve canonical target and operation. `idempotency.rs` adapts the legacy HTTP envelope during the receipt migration. `platform/tenancy/src/access.rs` owns membership precedence. Go and Rust gateway adapters must implement the applicable trust-boundary profile.

#### 14.6 File-level specifications

Propose `authorize(ctx: &AuthenticatedContext, route: &RegisteredRoute, target: &ResolvedScope, command: Option<&NormalizedCommand>) -> Result<Admission, Refusal>`. `Admission` is a private transport extension with a scoped read grant or pending command evaluation marker. After validation, an authorized mutation plan carries its storage grant and immutable revision references. Membership queries for gateways use an internal authenticated route and a minimal decision projection.

#### 14.7 Behavioural contracts

Register exact method plus route patterns, including dynamic segment types, before dispatch. Resolve target once from its authoritative path relation. If multiple allowed selectors are present, require equality, otherwise fail. Authenticate ingress → resolve route/scope → authorize membership and action → inspect or issue an authorized receipt → dispatch, with approval and commit fences inside the mutation path. Missing store or ambiguous scope denies protected operations. Reauthorize any receipt disclosure against current policy.

#### 14.8 Data contracts

Carry deployment, subject, session, audience, canonical target, operation ID, policy, membership and resource revisions, delegation expiry and trace ID within server-controlled context. Distinguish resource-not-found and unavailable internally and project the approved public error semantics. Header fields remain compatibility selectors only.

#### 14.9 Financial invariants

A membership decision allows evaluation of the requested action. It cannot post. Mutations recheck action and scope, and then storage checks the authoritative grant and period/chain revision. Receipt replay must disclose only what the currently authorized actor is entitled to read.

#### 14.10 Error handling

Return 401 when authenticated context is required and unavailable, an approved scoped denial/404 for unauthorized or absent targets, and typed unavailable for an indeterminate protected check. Refuse malformed conflicting selectors before any receipt lookup. Redact scopes and credentials where policy prohibits disclosure.

#### 14.11 Integration

Apply the same route matrix to gateway, direct API, local runtime and sync mount. Gate both protected reads and writes before other middleware that can reveal stored results. Make websocket subscription and resubscription explicit policy checks. Ensure product tests hit normal served routes, including optional graph startup profiles.

#### 14.12 Migration

Inventory legacy consumers and compare old and proposed route decisions. Maintain an explicit mapping of legacy roles and Book relationships without silently widening access. Resolve ADR-010 membership fallback or record an accepted amendment before changing behavior. Transition legacy idempotency claims cautiously and reauthorize replay projection.

#### 14.13 Security and privacy

Reject unauthenticated internal forwarding and unsigned identity assertions. Use issuer/audience/expiry verification where context crosses processes. Keep application-only extension constructors private. Preserve session revocation under caches and sync; policy reads and storage writes use bounded freshness rules.

#### 14.14 Resource management

Validate path/header/body budgets, apply admission backpressure before DB work and propagate cancellation. Internal membership results have bounded TTL and revision binding; current revision is authoritative at commit. Static route classes describe protocol structure.

#### 14.15 Implementation sequence

Inventory actual routes and ADR conflict → agree context and route matrix → enforce context before receipt handling → bridge RBAC/ABAC per approved operation → migrate receipt persistence → verify hosted/local/sync parity.

#### 14.16 Verification

Plan `unknown_route_has_no_protected_dispatch`, `direct_request_requires_verified_context`, `membership_precedes_receipt_read`, `mismatched_scope_writes_nothing`, `former_member_cannot_read_receipt` and `book_owned_by_org_uses_approved_membership_authority`. Add trace-based tests that observe actual middleware invocation order and protected effects.

#### 14.17 Acceptance criteria

D4 requires signed-off route matrix, context adapter, ADR membership resolution, replay lifecycle and audited diagnostics. Implementation acceptance requires entry-point tests with no protected effects after refusal, verified middleware order, and correct status projection. Operational readiness requires cache and revocation behavior under outages and restarts.

#### 14.18 Outstanding decisions

Conflict ADR-010 versus fallback is unresolved. Keep discussion and testing behind proposal status. Also map the full route and WebSocket set and confirm internal membership transport. No runtime tests or freeze.

## As built, 2027-01-02

`check` now also refuses a change to the Book from a role that only reads it (a viewer or an auditor of a Book no organisation owns), using `Access::may_write`. A change is every method but GET, HEAD and OPTIONS, except a POST whose last address word is in `READS_BY_POST` (query, search, compare, calculate and the like). Addresses about the caller's own account (`/mfa-auth`) are left to their handlers. Before this a viewer's empty request was accepted at about a hundred addresses, among them creating accounts and funds, declaring dividends and deleting automation rules. `rust/apps/api-server/tests/every_address_refuses_a_stranger.rs` walks every published address as a viewer.

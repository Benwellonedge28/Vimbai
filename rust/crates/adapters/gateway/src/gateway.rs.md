# gateway.rs design contract

**Contract:** TRUST7-029 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/gateway/src/gateway.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Route only declared public requests without identity; protected effect needs scoped trusted actor and current owner admission. Forward sanitized context.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GatewayContextUnqualified stops protected delegation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-029-A1

Expected public sign-in allowed, malformed context on protected route yields zero owner dispatch. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/gateway/src/gateway.rs:32](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/src/gateway.rs#L32).

Observed source: Pinned Gateway records a separate unserved mount inventory, distinct from served mounts; the source declaration is not proof of readiness.

Required boundary: Preserve distinction between published catalogue entries and the supplied deployment-profile availability grade. A declared but unserved entry must remain unavailable, without implicit dispatch or effect.

**File-specific proposed acceptance (NotRun):** Compare two fictitious mount descriptors one Served and one Unserved in a toy inventory. A static report distinguishes them and Unserved does not qualify a dispatch; no real route names, configuration, credential or network calls.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/gateway/src/gateway.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/src/gateway.rs). Start at the pinned review anchor **const OPEN**, line 23; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob a7b31bc8c3d1bd1f651cfede4bacc71f5fcf1dda): Adapter implements trusted gateway behavior for local runtime, without duplicating membership query.

Proposed readiness behavior: Strip externally supplied verified headers and bind authenticated identity before local bearer scope resolution.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

## Integration

```text
qualified upstream component input
   ↓
rust/crates/adapters/gateway/src/gateway.rs
   ↓
declared downstream component or operator
```

## Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

## Testing

Proposed acceptance IDs GW02, GW03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0652 · rust/crates/adapters/gateway/src/gateway.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/src/gateway.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/src/gateway.rs.md)

Source Git blob: a7b31bc8c3d1bd1f651cfede4bacc71f5fcf1dda. Companion SHA-256: 43a74e06fa2c20f2268733ed53191b6d7066f9838dc3c30a45f10d210c2ce809.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/Cargo.toml): vimbai_gateway. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const OPEN, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/src/gateway.rs#L23)
- [struct Gateway, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/src/gateway.rs#L26)
- [fn check, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/gateway/src/gateway.rs#L37)

#### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Local gateway request trust and composition

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Local gateway request trust and composition

### 14.1 Document identity

**Work package** Local gateway request trust and composition · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/gateway/src/gateway.rs` · **Design path** `rust/crates/adapters/gateway/src/gateway.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `a7b31bc8c3d1bd1f651cfede4bacc71f5fcf1dda` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Rust gateway adapter owns local verified request context. API/tenancy own protected authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Standardize local-runtime and sync-server request validation, path mapping and transport context without duplicating tenancy or identity policy.

### 14.3 Existing implementation

`check` skips authentication using OPEN prefixes, verifies bearer tokens with a shared secret on other paths, asks engine membership when a Book header arrives, rejects unserved mounts, injects user header and rewrites path. OPEN returns before identity header sanitation. The membership subrequest calls the records router. Source shows signed token validation, with no explicit credential kind check in this function.

### 14.4 Architectural design

Sanitize reserved headers at entry, including public routes. Match service operation exactly after safe path mapping. Verify credential category through the shared identity interface. Carry private verified context to the engine. Treat caller Book data as selector rather than proof.

### 14.5 Directory and file structure

`gateway.rs` applies the adapter. `addresses.rs` supplies validated mapping. API defines route metadata, membership and receipt checks. Local-runtime/sync compose private context.

### 14.6 File-level specifications

Propose `check_request(request, profile, verifier, compiled_routes) -> Result<CheckedRequest, GatewayError>` where the returned request contains the opaque verified context and normalized route. A membership service call passes a scoped internal proof.

### 14.7 Behavioural contracts

Resolve one path and applicable operation → sanitize metadata → check approved public status or require verified context → pass to canonical tenancy check within the engine → issue no independent privilege. Binding checks apply before ambiguous scopes or replay lookups. Preserve method/query through a validated rewrite.

### 14.8 Data contracts

Carry issuer, audience, credential class, subject, deployment, session and expiry through server-owned context. Raw token stays restricted. Profile membership and the route identifier are validated against one manifest.

### 14.9 Financial invariants

The gateway cannot post or make financial decisions. Authorized API integration remains mandatory for local and synced writes.

### 14.10 Error handling

Use typed errors for malformed/missing bearer, invalid proof, excluded route, unknown route and authority unavailable. External responses remain bounded and credential-free.

### 14.11 Integration

Both runtime binaries use `gateway::check`. API protected route must validate the same resolved scope and context, including internal lookups. Compare behavior with Go ingress for equivalent verified subjects.

### 14.12 Migration

Migrate header-only downstream consumers to opaque context in parallel with route descriptors. Roll out profile by profile with compatibility fixtures.

### 14.13 Security and privacy

No public path may preserve protected actor metadata. Reject expired or unacceptable token kind, protect against cross-profile confused deputy, and bind membership to request scope.

### 14.14 Resource management

Use manifest and configurable request/network budgets. Limit nested/internal membership calls and ensure cancellation propagates. Avoid leaking cross-Book lookup details.

### 14.15 Implementation sequence

Introduce verified context and route directory → migrate request middleware → wire hosted/profile parity → verify protected request effects and recovery.

### 14.16 Verification

Plan `public_route_cannot_forward_reserved_headers`, `protected_route_requires_access_credential_kind`, `scope_binding_survives_rewrite`, and `identity_and_book_authority_failure_refuses_request`.

### 14.17 Acceptance criteria

D4 requires fixed identity verifier interface, route metadata and membership cutover. Acceptance requires real local and sync entry points to uphold the same scope rule and zero effects after refusal.

### 14.18 Outstanding decisions

API route/identity integration and current ADR-010 discrepancies block freeze. No runtime tests executed.

## As built, 2027-01-02

`check` now asks the engine's `/identity/users/me` whether the token's durable session and account still admit it, before membership is asked and before `X-User-Id` is written. An ended session, a token from before a password change and a switched-off account are refused with the engine's own status and words; an answer it cannot read closes the gate with 503. `rust/crates/adapters/gateway/tests/sessions.rs` holds the four cases. Before this, three of them passed the gate.

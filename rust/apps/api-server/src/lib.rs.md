# lib.rs design contract

**Contract:** TRUST9-001 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep registered route groups tied to shared scoped authority middleware; declaration does not qualify domain runtime.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ApiCapabilityUnavailable no anonymous substitute path. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-001-A1

Direct and nested protected paths both refuse revoked tenant. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned source-backed: [lib.rs](lib.rs) line 1100. The pinned health response starts with a healthy status label, engine name and calculator count; it subsequently attaches local profile descriptors where available.

Required invariant: Preserve the compatible liveness response separately from qualified dependency readiness and profile completeness; a count or configured profile label alone cannot prove readiness.

Proposed acceptance (NotRun): A synthetic local report engine lists ten calculator entries but its owner's dependency status is unknown; compatibility health data remains visible and qualified readiness is unknown.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns declared module wiring and exports in [`rust/apps/api-server/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs). Start at the pinned review anchor **mod accounting_book**, line 23; an anchor is not a verified runtime effect.

#### Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Revision 51 source observation at 2187ba166dcc (blob e654ed22a77406518cdd6a31a0729fa9aa99561d): Router exposes calculators, records and named compatibility endpoints.

Proposed readiness behavior: Maintain stable routes, version protected schema and verify method/capability before handler; no implicit fallback.

Revision 36 source observation at 2187ba166dcc (blob e654ed22a77406518cdd6a31a0729fa9aa99561d): The pension-accounting-calculate route and pension calculator alias both delegate to the bridge.

Proposed protected behavior: Preserve route selection and output compatibility; a successful calculation cannot create a plan, remittance, accounting decision or journal.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

#### Integration

```text
provider input or owner evidence
   ↓
rust/apps/api-server/src/lib.rs
   ↓
qualified view or downstream adapter
```

#### Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

#### Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

#### Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

#### Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

#### Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Protected representation: Pass exact value conversion only on separately negotiated protected version; legacy JSON remains readable.

Expose delegated versioned types; do not create a second serialization authority.

#### Testing

Proposed acceptance IDs GW01, GW06, GW12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IP07, IP08, IP15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---



---

#### F0450 · rust/apps/api-server/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs.md)

Source Git blob: e654ed22a77406518cdd6a31a0729fa9aa99561d. Companion SHA-256: 9743706d544286f6b939fb67b5a567039d785110fbad6e088b2bf6c685be149f.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/Cargo.toml): vimbai_api. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod accounting_book, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs#L23)
- [mod accounting_standards, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs#L24)
- [mod device_quarantine, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/api-server/src/lib.rs#L25)

Local test declarations located: 36; not executed by this card.

### Implementation boundary

**Preserve:** Preserve route/status behavior and exact payload; verify direct/proxy equivalence and independent owner receipt.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Protected runtime activation boundary

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Protected runtime activation boundary

### 14.1 Document identity

**Work package** Protected runtime activation boundary · P6, P8 and P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/api-server/src/lib.rs` · **Design path** `rust/apps/api-server/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `f4771cf530e4faf988dfc937669b59ac72770b2b` · **Review** Read API router and supplied-store entry points, main startup, local-runtime mounts and sync-server filter/file selection.

**Authority and responsible component** The API engine owns protected registration and definitive admission. Hosted and local runtime composition owns activation inputs.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Specify the entry barrier that composes qualified provider, verifier and configured route before accepting protected requests. The same contract applies to direct API, local mounted API and standalone sync surface where the relevant profile is approved.

### 14.3 Existing implementation

router() reads records::from_env, starts broker and calls routed(graph). governed_router wraps it with limits. Local-runtime configures store.db and the legacy JWT secret before mounting api::router. Sync-server selects store.json and applies a sync-surface filter to the engine. Existing legacy paths can be healthy without protected evidence. Generic Graph presence is insufficient.

### 14.4 Architectural design

Introduce one protected registration decision in the engine with private typed runtime inputs. The transport selects exact registered v2 paths and carries original credentials as in Batch 396. The engine must resolve protected scope before compatibility processing and independently verify the credential. Until readiness, reject protected requests with registered unavailable/unsupported outcome. Never dispatch a rejected v2 request by a legacy fallback.

### 14.5 Directory and file structure

Compose in current api-server/src/lib.rs and main.rs; retain typed extraction in records.rs and verified authority in tenancy_gate.rs. Local-runtime main.rs supplies explicit SQLite evidence. Sync-server main.rs and surface.rs must require a separately qualified provider before exposing protected routes. Current JSON store is ineligible. Use existing gateway adapter and integration tests.

### 14.6 File-level specifications

Propose `compose_protected_sync(inputs: ProtectedStartupInputs) -> Result<ProtectedSyncState, ActivationFault>`. A prepared state binds exact profile, credential verifier/provider readiness, routes, writer generation, clock and resource budgets. Only activation publishes it. Request borrowing a state must pass generation enforcement within protected provider operations. No caller or broker event constructs it.

### 14.7 Behavioural contracts

Configure → prepare typed isolated state → verify route/profile and provider/signer-or-verifier obligations for that runtime → publish active state → drain → close. A verification-only engine without issuer handlers needs qualified public state and current signer publication evidence where the profile requires sign-in availability. An issuer role needs signing custody and issuance permit. On a revoked provider generation, loss of authority or shutdown, stop new protected work, fence pending commits under the provider contract and make unsupported profile state explicit. Events and compatibility mounts cannot bypass the barrier.

### 14.8 Data contracts

Expose a minimal protected readiness class, scoped to the configured profile, without DSN, deployment secrets or caller claims. Store handle, key set, route map and generation form one immutable startup bundle. Public readiness remains distinct from compatibility health and from the internal typed fault.

### 14.9 Financial invariants

Misconfiguration never redirects ledger writes. Cancellation and replacement retain stable receipt identity and defer uncertain outcomes to the verified writer. Active organisation membership still applies to organisation-owned Books.

### 14.10 Error handling

Disabled operation is distinguishable internally from failure to verify a configured protected surface. Network and authority failures are reported by the existing contract without leaking topology. Qualification failures produce no protected data and no downgrade.

### 14.11 Integration

Under ADR-007 hosted deployment uses PostgreSQL. Local SQLite qualification works with local keys and local clock, with no dependency on hosted services. Standalone sync remains compatibility-only until its configured protected provider and route are explicitly qualified. Keep broker operations outside the protected capability.

### 14.12 Migration

Before staged rollout qualify source deployment and captured configuration. Do not activate on JSON conversion, implicit file rename, or automatically generated compatibility signing secret. Verify startup, missing-key recovery and rollback behavior, retaining compatibility governed separately.

### 14.13 Security and privacy

Keep configured identities and credential classes isolated across mounted and direct runtimes. Register one ordinary verification barrier and one definitive admission handoff. An ambient header or generated legacy secret cannot qualify protected signing. Mask status details and avoid logging secrets.

### 14.14 Resource management

Govern startup separately from inbound requests. Apply existing runtime budget policy to verification, active writer work and response assembly. Shutdown drains bounded work and leaves unknown state recoverable by receipt.

### 14.15 Implementation sequence

Close provider and publication contracts. Supply typed composed state to actual entry points, prove route isolation across mounts, then qualify startup, restore, restart and shutdown.

### 14.16 Verification

Plan protected_disabled_mount_no_downgrade, protected_sync_json_profile_unavailable, protected_local_start_keeps_authority_offline, protected_hosted_missing_provider_never_advertises_ready and protected_stale_generation_refuses_pending_request. Exercise all named entry points after implementation.

### 14.17 Acceptance criteria

D4 requires concrete selection and recovery ports, exact route negotiation and verified direct/local/hosted integration. Production acceptance requires real health/readiness, revocation, restart and failure containment evidence.

### 14.18 Outstanding decisions

Candidate protected route configuration, concrete provider bundle, readiness API representation and qualification of standalone sync provider remain D2.

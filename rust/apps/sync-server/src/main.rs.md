# main.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Reads the settings and starts the server.

| Rule | Where it is tested |
| --- | --- |
| Without a secret from the operator, one is drawn at random on the first start and kept beside the data | `a_secret_made_from_the_clock_is_replaced_once_and_then_kept` |
| A secret that an older version made from the clock is replaced, and people sign in again | `a_secret_made_from_the_clock_is_replaced_once_and_then_kept` |
| The configured address is used, and otherwise only this machine can connect | `the_configured_address_is_the_one_used`, `an_unconfigured_machine_keeps_the_loopback_default` |

**Contract:** TRUST9-031 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/sync-server/src/main.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Admit configured qualified service profile and scope before exposing protected routes.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SyncServiceProfileUnsupported no weaker listener fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-031-A1

Incomplete provider evidence retains nonready status and no authority actions. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/apps/sync-server/src/main.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/main.rs). Start at the pinned review anchor **mod surface**, line 14; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/sync-server/src/main.rs:14` (`mod surface;`): The sync server declares a separate surface module within its entry-point source.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Keep declared surface inventory and independently observed service availability separate in startup metadata; module declaration is not a running service result.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/sync-server/src/main.rs
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock service surface declaration with no process observation; inventory identifies module but service availability NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0599 · rust/apps/sync-server/src/main.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/main.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/main.rs.md)

Source Git blob: 315367ede052c5ed16b377dad16ac2103755d7ac. Companion SHA-256: ac262732118c4c27039e449fa71383d07e644a03371d99af72154eaefdb599e9.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/Cargo.toml): vimbai_sync. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod surface, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/main.rs#L14)
- [fn main, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/main.rs#L28)
- [fn serve, L41](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/main.rs#L41)

Local test declarations located: 2; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Sync runtime bootstrap and trust profile

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Sync runtime bootstrap and trust profile

### 14.1 Document identity

**Work package** Sync runtime bootstrap and trust profile · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/sync-server/src/main.rs` · **Design path** `rust/apps/sync-server/src/main.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `315367ede052c5ed16b377dad16ac2103755d7ac` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Sync server owns process bootstrap and selected surface. Identity, API and storage own authenticated sync and durability.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Provide a constrained synchronization runtime for authorized devices and a deployment-ready server profile for its approved storage mode.

### 14.3 Existing implementation

`main` sets JWT and store environment, default input selects store.json, and `Options::secret` uses configured key or existing file. A missing configured/file key falls back to a time-derived value. `serve` stacks gateway middleware outside the surface check; gateway rewriting occurs before that filter. Existing process tests exercise sync, denied ledger surface and environment bootstrap.

### 14.4 Architectural design

Require a verified deployment profile for key provider, store and listener. Use the shared readiness model from local/runtime and API. Select approved sync operations by normalized route and method. Authentication and tenancy checks stay in the same engine as hosted use.

### 14.5 Directory and file structure

`main.rs` owns initialization/shutdown. `surface.rs` owns exposure mapping. Gateway adapter owns normalized route and authenticated context. Offline sync owns replay/durable receipts.

### 14.6 File-level specifications

Propose `bootstrap(settings: SyncSettings, stores: &StoreFactory, keys: &KeyProvider) -> Result<ReadySyncServer, SyncStartupError>` with explicit deployment-bound identity verifier and writer identity. Readiness carries authorized store generation, profile and policy revision.

### 14.7 Behavioural contracts

Validate config and runtime dependencies → verify device/key/store authority → construct router with an exact eligibility decision before protected dispatch → serve ready profile → drain with durable receipt recovery. Missing keys or corrupt data enter refused/recovery states. Restart uses the existing authority and durable receipts.

### 14.8 Data contracts

Deployment chooses the supported storage profile and key references explicitly. Credential bytes are never a derived timestamp. Keep sync generation, device identity, last accepted cursor and durable receipt as distinct values.

### 14.9 Financial invariants

Sync command admission does not create a posting authority. Apply accepted offline operations through the authoritative domain and conflict policies, with no duplicate financial effects after acknowledgement loss.

### 14.10 Error handling

Classify configuration, credential, store unavailable, invalid bind and unsupported profile separately. Emit redacted readiness failures. Preserve confirmed commits through disconnection.

### 14.11 Integration

Consume `vimbai_gateway` verified contexts, shared API routes and offline-sync domain. Verify listener and deployment manifests. Real process tests run with distinct key material and durable state.

### 14.12 Migration

Inventory deployments using file store, existing issuer and current registration. Replace fallback only under a reviewed key migration, require reauthentication when old credentials cannot qualify, and migrate backup state before profile activation.

### 14.13 Security and privacy

Treat listener reachability and transport as a trust boundary. Verify required issuer and token type, and reject unintended endpoints. Offline expiry limits survive restart with locally enforceable policy.

### 14.14 Resource management

Configure process admission, sync transaction budgets and shutdown deadlines to the deployment profile. Stop accepting new work on drain; resolve existing safely on restart when needed.

### 14.15 Implementation sequence

Settle store/issuer profile → implement verified bootstrap → apply exact surface table and gate ordering → migrate configurations → verify process and recovery behavior.

### 14.16 Verification

Plan `missing_signing_configuration_refuses_deployment`, `existing_device_authority_survives_restart`, `server_reports_unavailable_without_authoritative_store`, `sync_surface_refuses_unapproved_method` and `restart_resolves_interrupted_sync_receipt`.

### 14.17 Acceptance criteria

D4 depends on approved sync deployment/issuer configuration, exact route allowlist and durable sync acceptance. Integration requires real process tests and confirmed storage power-loss/recovery evidence.

### 14.18 Outstanding decisions

The current public identity subset and approved store profiles need product/authority reconciliation. No runtime tests or freeze.



# Sync runtime bootstrap and trust profile

## 14.1 Document identity

**Work package** Sync runtime bootstrap and trust profile · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/sync-server/src/main.rs` · **Design path** `docs/design/components/rust/apps/sync-server/src/main.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `315367ede052c5ed16b377dad16ac2103755d7ac` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Sync server owns process bootstrap and selected surface. Identity, API and storage own authenticated sync and durability.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Provide a constrained synchronization runtime for authorized devices and a deployment-ready server profile for its approved storage mode.

## 14.3 Existing implementation

`main` sets JWT and store environment, default input selects store.json, and `Options::secret` uses configured key or existing file. A missing configured/file key falls back to a time-derived value. `serve` stacks gateway middleware outside the surface check; gateway rewriting occurs before that filter. Existing process tests exercise sync, denied ledger surface and environment bootstrap.

## 14.4 Architectural design

Require a verified deployment profile for key provider, store and listener. Use the shared readiness model from local/runtime and API. Select approved sync operations by normalized route and method. Authentication and tenancy checks stay in the same engine as hosted use.

## 14.5 Directory and file structure

`main.rs` owns initialization/shutdown. `surface.rs` owns exposure mapping. Gateway adapter owns normalized route and authenticated context. Offline sync owns replay/durable receipts.

## 14.6 File-level specifications

Propose `bootstrap(settings: SyncSettings, stores: &StoreFactory, keys: &KeyProvider) -> Result<ReadySyncServer, SyncStartupError>` with explicit deployment-bound identity verifier and writer identity. Readiness carries authorized store generation, profile and policy revision.

## 14.7 Behavioural contracts

Validate config and runtime dependencies → verify device/key/store authority → construct router with an exact eligibility decision before protected dispatch → serve ready profile → drain with durable receipt recovery. Missing keys or corrupt data enter refused/recovery states. Restart uses the existing authority and durable receipts.

## 14.8 Data contracts

Deployment chooses the supported storage profile and key references explicitly. Credential bytes are never a derived timestamp. Keep sync generation, device identity, last accepted cursor and durable receipt as distinct values.

## 14.9 Financial invariants

Sync command admission does not create a posting authority. Apply accepted offline operations through the authoritative domain and conflict policies, with no duplicate financial effects after acknowledgement loss.

## 14.10 Error handling

Classify configuration, credential, store unavailable, invalid bind and unsupported profile separately. Emit redacted readiness failures. Preserve confirmed commits through disconnection.

## 14.11 Integration

Consume `vimbai_gateway` verified contexts, shared API routes and offline-sync domain. Verify listener and deployment manifests. Real process tests run with distinct key material and durable state.

## 14.12 Migration

Inventory deployments using file store, existing issuer and current registration. Replace fallback only under a reviewed key migration, require reauthentication when old credentials cannot qualify, and migrate backup state before profile activation.

## 14.13 Security and privacy

Treat listener reachability and transport as a trust boundary. Verify required issuer and token type, and reject unintended endpoints. Offline expiry limits survive restart with locally enforceable policy.

## 14.14 Resource management

Configure process admission, sync transaction budgets and shutdown deadlines to the deployment profile. Stop accepting new work on drain; resolve existing safely on restart when needed.

## 14.15 Implementation sequence

Settle store/issuer profile → implement verified bootstrap → apply exact surface table and gate ordering → migrate configurations → verify process and recovery behavior.

## 14.16 Verification

Plan `missing_signing_configuration_refuses_deployment`, `existing_device_authority_survives_restart`, `server_reports_unavailable_without_authoritative_store`, `sync_surface_refuses_unapproved_method` and `restart_resolves_interrupted_sync_receipt`.

## 14.17 Acceptance criteria

D4 depends on approved sync deployment/issuer configuration, exact route allowlist and durable sync acceptance. Integration requires real process tests and confirmed storage power-loss/recovery evidence.

## 14.18 Outstanding decisions

The current public identity subset and approved store profiles need product/authority reconciliation. No runtime tests or freeze.

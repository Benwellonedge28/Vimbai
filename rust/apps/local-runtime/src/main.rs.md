# main.rs design contract

**Contract:** TRUST9-025 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/local-runtime/src/main.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Start only exact approved local scope and storage profile, keep remote availability independent.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LocalRuntimeProfileUnqualified cannot silently switch to hosted/demo. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-025-A1

Network disconnected with qualified local base runs bounded local capabilities; weak base refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Local process readiness versus restored Book availability

### Ownership

This file owns runtime launch diagnostics and readiness of its owner store.

### Does not own

This file does not own introducing Book grants, performing sync or settling a ledger effect.

### Invariants

Legacy runtime binds and logs listening before local router construction. Qualified readiness requires the configured data directory's identified owner store, schema and restore state; don't equate port open with Book ready. A staged or partial restored directory stays staged/unavailable and never silently becomes a blank replacement.

### Integration

~~~text
Local runtime profile, data directory and verified store evidence
   ↓
Local process readiness versus restored Book availability
   ↓
App readiness and authorized Book entry
~~~

### Scalability

Use asynchronous startup checks, bounded waits and explicitly staged work without a synthetic empty success.

### Determinism

Bind requested profile and exact store identity to this process generation; keep readiness tied to its verified checkpoint.

### Resource safety

Retain restored input artifacts, avoid secret-bearing diagnostics and never activate write ownership from a directory alone.

### Errors

StoreUnavailable, RestoreStaged, RuntimeNotReady.

### Serialization

Runtime profile, generation and safe owner-store status, readiness reason and optional checkpoint.

### Testing

**Proposed; NotRun.** Restored directory opens without a qualified store: listener is up yet Book remains staged and no empty Book is created.

---

## Reconciled contract: rust/apps/local-runtime/src/main.rs

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## rust/apps/local-runtime/src/main.rs

Status: D2 candidate; local unclaimed design draft. Target D4.
Source commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `893b8752bd53f2d7a52ed9a61e29c69c827c6998`. Full source inspected in Batch 368. Proposed contracts below are not implemented or frozen.

### Ownership and evidence
Owns process bootstrap, profile selection, local listener, storage location and composition of API router and gateway. Does not own authentication semantics, ledger, membership or database transactions. Current `Options::from_args`, `store_file`, `secret_in`, `random_secret`, `serve` and `engine_with_gateway` use environment variables to configure shared handlers. Unknown profile falls into core behavior; secret read errors lead to generation; file permissions are applied after writing and errors ignored; randomness uses `/dev/urandom`. SQLite is selected by store filename, not proof of transactional authentication.

### Proposed implementation contract
`Options::parse(args) -> Result<Options, StartupError>` validates profile against manifest and bind address before any mutation. `bootstrap(options, services: &dyn BootstrapServices) -> Result<RuntimeContext, StartupError>` obtains exclusive instance initialization, validates data directory ownership and storage schema, loads or creates a deployment-scoped signing key via key provider, checks transaction capabilities, constructs immutable configuration and only then enables readiness. `serve(context) -> Result<(), RuntimeError>` binds listener and uses same trusted identity and authorization boundary as cluster. Names are provisional pending consumer audit. No process-global mutable configuration in new composition. Preserve CLI defaults as configurable defaults, not ceilings.

Key creation must use portable OS entropy, atomic exclusive creation with restrictive permissions from creation, durable commit and directory synchronization where supported; never overwrite existing unreadable or malformed keys. Reject symlink/reparse-point substitution using platform-safe primitives; if guarantees unavailable require a supported secure key provider. No plaintext key in logs, environment or health output. Separate first boot from recovery; existing database with missing key requires authorized recovery, not silent replacement. Key rotation and backup follow identity authority. Loopback default; non-loopback requires explicit secure transport and authenticated exposure policy. Profile manifests deny unknown routes; no implicit remote fallback. Local identity remains available without internet subject to local trust policy. Shutdown stops admission, drains bounded work, flushes committed state and reports incomplete recovery. Resource budgets deployment-configured, failures isolated to instance.

### Acceptance and freeze
LR01 invalid profile fails before storage changes. LR02 concurrent first boots produce one key. LR03 unreadable key never replaced. LR04 permission failure refuses readiness. LR05 entropy failure refuses issuance. LR06 restart retains identity and ledger. LR07 offline login works without central network. LR08 unknown mount refused. LR09 non-loopback insecure configuration refused. LR10 crash during bootstrap leaves recoverable state. LR11 no key in diagnostics. LR12 shared gateway and engine authorization parity. Freeze requires gateway/API/storage consumer review, platform-specific key provider and fault-injection evidence; no runtime tests run.


### Batch 386 — Offline runtime trust, bootstrap and recovery

#### 14.1 Document identity

**Work package** Offline runtime trust, bootstrap and recovery · P2, P8, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/local-runtime/src/main.rs` · **Design path** `rust/apps/local-runtime/src/main.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `893b8752bd53f2d7a52ed9a61e29c69c827c6998` · **Review** Complete main.rs. Relevant local gateway and API store startup paths inspected.

**Authority and responsible component** Local runtime owns bootstrap and deployment admission. Shared identity, gateway, tenancy and store authorities own security and persistence semantics.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Own configuration, secure local listener, runtime profile and verified device-store bootstrap. Reuse the API engine and identity policy. Local transport is a deployment trust boundary even on a loopback host.

#### 14.3 Existing implementation

`main` chooses a store path, generates or reads a signing secret, assigns process configuration and launches the API behind an in-process gateway. `secret_in` writes before UNIX permissions are applied, and regenerates when an existing read fails or returns blank. `random_secret` reads a UNIX entropy path. Core/full routing uses existing manifests; `--bind` accepts general socket addresses. Device API startup can import a legacy JSON store before exposing the engine.

#### 14.4 Architectural design

Make device bootstrap explicit: validate secure data directory, load or recover the deployment key, open/verify the storage generation, reconcile local revocation evidence, and only then open authorized routes. Reuse the shared API admission model with an internal context. Loopback is the default. Non-loopback activation requires a verified transport/authentication profile.

#### 14.5 Directory and file structure

`main.rs` orchestrates profile parsing/init/shutdown. `adapters/gateway/src/gateway.rs` owns local gateway context and mount resolution. `api-server/src/records.rs` opens the configured device store and performs legacy migration. Store and identity own their respective recovery contracts.

#### 14.6 File-level specifications

Propose `validate_options(args) -> Result<LocalProfile, StartupError>` and `bootstrap(profile, key_provider, store_factory) -> Result<ReadyDevice, StartupError>`. Pass validated configuration through construction boundaries and keep signer keys isolated from environment output and CLI. Use approved OS-backed entropy and atomic secure creation. Existing deployments with inaccessible identity material enter authorized recovery; a new key is allowed only for a verified new deployment or an explicit recovery policy.

#### 14.7 Behavioural contracts

Startup states are Uninitialized, Recovering, Verifying, Ready, Draining and Refused. Failures leave the prior authoritative state intact. Acquire a local generation lease before migration and enforce profile admission. Verify the session watermark from trusted storage and restrict stale sessions or mutation capabilities according to explicit offline policy. Signal readiness from verified state. Graceful stop drains accepted work and resolves uncertain receipts on next boot.

#### 14.8 Data contracts

Bind device and deployment identity, key reference, storage generation, policy revision, revocation watermark and compatible schema under local ownership. Configured path and bind address are trusted deployment operator inputs, while HTTP tenant selectors are requests. State that requires backup includes WAL-consistent data and verified key recovery material under separate custody policy.

#### 14.9 Financial invariants

Offline writes use the same authorized ledger and posting transaction. Preserve local stable ordering and exact accounting. Sync hands off accepted evidence; replication conflict must not overwrite a previous financial outcome.

#### 14.10 Error handling

Typed startup failures cover invalid configuration, occupied/mismatched generation, missing key, unsupported disk durability, failed migration and policy freshness. Redact paths or other device details where the operator's diagnostic channel lacks access. Readiness refuses protected routes in each of these conditions.

#### 14.11 Integration

Construct the same API/tenancy enforcement chain as the hosted profile. Device store owns migrations and persistent receipts. Share profile/version inventory with sync-server. Install local gateway handling before mounting engine endpoints. Catalogued user routes all get explicit admission policies.

#### 14.12 Migration

Migrate legacy signing and JSON state only through isolated verified snapshots. Prove complete counts and digests and preserve a recoverable source copy. Attach device key provenance to encrypted backup recovery. Fail on conflicting existing key/device bindings without overwriting either.

#### 14.13 Security and privacy

Harden path opens and ownership checks using platform-supported safe interfaces. Reject unintended path redirection and residual broad permissions. Treat local authentication as a verified policy with trusted time and explicit offline expiry. Scope administrative force recovery and key rotation, and document exposure from disconnected revocation.

#### 14.14 Resource management

Validate profile/address and budgets before allocating resources. Admit with configurable network, DB, storage and parsing limits, monitor disk pressure and drain deadline. Keep secure randomness byte lengths and cryptographic parameters explicitly justified by standards and profile. Bound startup and migration work without imposing a data ceiling.

#### 14.15 Implementation sequence

Pin bootstrap states and key trust → integrate verified store readiness → implement offline context → stage legacy import and device recovery → verify capability parity and supported platform behavior.

#### 14.16 Verification

Plan `existing_unreadable_key_never_regenerates`, `credential_file_is_private_from_first_creation`, `nonloopback_requires_verified_profile`, `interrupted_json_import_preserves_source`, `offline_post_retains_exact_receipt` and `revocation_expiry_blocks_disconnected_privileged_mutation`. Include platform-specific boot and restart fixtures.

#### 14.17 Acceptance criteria

D4 requires approved OS key support matrix, legacy import/recovery contracts, explicit profile/authentication scope and dependency provider evidence. Operational readiness requires same-profile failure recovery and portable restore tested with deployment budgets.

#### 14.18 Outstanding decisions

Resolve key-provider profiles and sync-server parity, local migration readiness and allowed offline capability windows. No runtime tests or freeze.

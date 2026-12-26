# surface.rs design contract

**Contract:** TRUST9-032 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/sync-server/src/surface.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate qualified push, pull and acknowledgment with exact replica, generation and scope.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SyncSurfaceCursorMismatch withholds progress and disclosure. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-032-A1

Cursor from another generation yields no transfer or advance. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/apps/sync-server/src/surface.rs:15](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/sync-server/src/surface.rs#L15).

Observed source: The pinned sync-server declares a separate service-surface membership predicate; its local routing contract must not be confused with Ledger posting or owner authority.

Required boundary: A declared synchronization interface must reject requests outside its owned surface rather than silently forwarding them to other business owners; catalogue recognition is not authentication or permission.

**File-specific proposed acceptance (NotRun):** In an isolated toy interface catalogue, one symbolic route belongs to sync and another is declared for separate accounting posting. Expected: second is outside surface and yields a typed refusal with zero posting effect; no actual request or network, NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/apps/sync-server/src/surface.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/surface.rs). Start at the pinned review anchor **const SURFACE**, line 12; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

## Integration

```text
provider input or owner evidence
   ↓
rust/apps/sync-server/src/surface.rs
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

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0600 · rust/apps/sync-server/src/surface.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/surface.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/surface.rs.md)

Source Git blob: 497bbd1fae60a7663367dc72e0bbce9a9d604b8c. Companion SHA-256: 2519bc5c3dc3eda748d003f0e0a1c7434ee1c7f00c294a14ac3cca4c02d912a7.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/Cargo.toml): vimbai_sync. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const SURFACE, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/surface.rs#L12)
- [fn serves, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/surface.rs#L15)
- [fn outside, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/sync-server/src/surface.rs#L28)

Local test declarations located: 2; not executed by this card.

#### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


# Ownership

This file owns a byte-preserving future façade mapping for the existing flat SURFACE, serves and outside interface and its ten direct child documentary contracts. No competing mod.rs is created. Exact proposed source role appears at [Sync Server master](../SYNC-SERVER-DESIGN.md#L824), line 824. Master lines 820–845 and 3610–3623 require coordinated reorganisation of the existing flat [`rust/apps/sync-server/src/surface.rs`](surface.rs) with no competing implementation. Current source SHA-256 `e34aa50e720975a354bdeadc3896fedb5da651d1c09c41dbaa26297091af9365`; no source changes are made here.

Exact declared direct child contracts:

- [`rust/apps/sync-server/src/surface/manifest_binding.rs.md`](surface/manifest_binding.rs.md) SHA-256 `b059603cfdb1314ea1db81732eb3309c4f7e1616d429978d4d1553cabe928714`
- [`rust/apps/sync-server/src/surface/operation_registry.rs.md`](surface/operation_registry.rs.md) SHA-256 `753e7c34513a83b101f1daead07d78495f50788b000bd877e9534f9aa1b56c3c`
- [`rust/apps/sync-server/src/surface/route_capabilities.rs.md`](surface/route_capabilities.rs.md) SHA-256 `b0022feff9c0180e4eec871db9aa65a55d1a98263c9dacd07d17a3883bc21239`
- [`rust/apps/sync-server/src/surface/method_capabilities.rs.md`](surface/method_capabilities.rs.md) SHA-256 `82efa3622c160317cbcde9763dac22e24cb52e9b299fc881cc2db2a26513117a`
- [`rust/apps/sync-server/src/surface/allowed_operations.rs.md`](surface/allowed_operations.rs.md) SHA-256 `027c357839aeb08c5d1076b37fb23922fbf63bdd419ed99360caf99b43afc649`
- [`rust/apps/sync-server/src/surface/denied_operations.rs.md`](surface/denied_operations.rs.md) SHA-256 `c9de2feace4cb415e882aab08f3e72ef28a74cef128890c44a0d602bb2735654`
- [`rust/apps/sync-server/src/surface/surface_validation.rs.md`](surface/surface_validation.rs.md) SHA-256 `9ac1599aaab2fb2d04549bb595804b70e6f055cf844d6831de35b084102d247a`
- [`rust/apps/sync-server/src/surface/refusal.rs.md`](surface/refusal.rs.md) SHA-256 `136978539a5fdc26bd8d12d9f330027c7bbfa38040ea743287a9d2fd9a174eb0`
- [`rust/apps/sync-server/src/surface/compatibility.rs.md`](surface/compatibility.rs.md) SHA-256 `14477e8e803eded03a2476643bebb7f47f5dde4b16d42e685f275049e8981e63`
- [`rust/apps/sync-server/src/surface/categories/mod.rs.md`](surface/categories/mod.rs.md) SHA-256 `1e7c80d854b61a2e2d962363d3dceb5f54df8bedba73ddb81c7e640068a27dc1`

# Does not own

This file does not own registry mutation, routing execution, access/identity decisions, cryptographic operations, private records, runtime authorization or the current public flat-module boundary. Authoritative owners retain all real outcomes.

# Invariants

Preserve opaque original owner identity, scope, revision and observation evidence. Remove precisely the categories child reference while leaving nine direct leaf references; closure remains incomplete. Restore same reference without claiming source migration or runtime acceptance. Structural presence is not proof of actual permission, qualified security, transport success or financial posting.

# Integration

```text
owner-supplied surface descriptor and synthetic scoped result
    ↓
rust/apps/sync-server/src/surface.rs future documentary boundary
    ↓
existing Sync Server compatibility interface or qualified evidence consumer
```

The current flat source remains the active implementation until coordinated future source refactor and compatibility qualification.

# Scalability

No semantic limit is imposed on legitimate scoped descriptor/observation records. Bound actual fixture work with explicit partial status; retain original identities and release resources.

# Determinism

Pin scope, owner registry edition, original record identity and fixture inputs. Equivalent input yields equivalent proposed correlation; absence remains distinct from explicit refusal, and historical evidence cannot be silently reused for a changed revision.

# Resource safety

Safe Rust when implemented. Isolated synthetic fixtures, opaque record IDs only; no credentials, live networking, state mutation or actual permission decisions. Bounded work, cancellation and cleanup preserve incomplete status.

# Errors

Distinguish missing observation, mismatched scope, version conflict, invalid metadata and incomplete work; retain affected original IDs. Do not infer successful access from a structural descriptor or missing denial.

# Serialization

Use versioned scoped owner references, source identities, revision, observation status and explicit completeness. Do not persist credentials, private record contents or live operational payloads. Unknown, absent, malformed and explicit negative evidence remain distinct.

# Testing

**Proposed; NotRun.** SYNC145-surface-rust-apps-sync-server-src-surface: Remove precisely the categories child reference while leaving nine direct leaf references; closure remains incomplete. Restore same reference without claiming source migration or runtime acceptance. Repeat the identical pinned fixture and compare scope, original identity and evidence distinction. No runtime, authorization or migration acceptance is claimed.

---

## Reconciled contract: Sync operation exposure

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Sync operation exposure

### 14.1 Document identity

**Work package** Sync operation exposure · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/sync-server/src/surface.rs` · **Design path** `rust/apps/sync-server/src/surface.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `497bbd1fae60a7663367dc72e0bbce9a9d604b8c` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Sync surface owns operation eligibility. Gateway and API own authentication and authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Expose only registered sync/device operations, required identity actions and minimal health endpoints for the deployment.

### 14.3 Existing implementation

`serves` performs segment-prefix matching for identity, books and health. No method or route registration check occurs here. The gateway can rewrite before the predicate in actual composition. Tests assert representative paths and exclude journal paths.

### 14.4 Architectural design

Use a validated policy table on actual route identifiers and methods after one canonical rewrite. Separate public health and identity entrypoints from authorized Book operations.

### 14.5 Directory and file structure

`surface.rs` owns this policy decision. `main.rs` mounts the middleware and selects the active profile. API router registry supplies known route identity.

### 14.6 File-level specifications

Propose `classify(route: &RegisteredRoute, method: HttpMethod, version: ProfileRevision) -> SurfaceDecision`. A decision returns the registered operation class or a concealed refusal. Matching uses route identity, not prefix strings.

### 14.7 Behavioural contracts

For an unregistered combination or unknown version refuse without calling a protected handler. Run the same decision before and after mount translation by testing normalized identities. Do not allow method inference for routes whose behavior differs.

### 14.8 Data contracts

Allowed operation registry defines identifier, method, approved aliases, profile and handling role. Protected scope comes from trusted context.

### 14.9 Financial invariants

The surface refuses ordinary direct posting routes. Accepted sync mutations remain governed by the offline ledger and conflict contracts.

### 14.10 Error handling

Unknown or excluded operation returns the approved bounded not-found projection. Invalid route tables stop profile startup. No raw request target in protected failure logs.

### 14.11 Integration

Both process wrapper and tests validate the routed result. Cross-check gateway rewrite and API path registration.

### 14.12 Migration

Record deployed sync operations and aliases before adopting exact registration. Remove wide prefix allowance only under explicit compatibility migration.

### 14.13 Security and privacy

Public identity endpoints need individual approval. Policy and account administration do not become exposed through a shared prefix. Test middleware's actual invocation order.

### 14.14 Resource management

Use stable table lookups, configured request budgets and no resource allocation based on unverified path size.

### 14.15 Implementation sequence

Inventory used entry points → sign off approved method/route set → implement table selection → qualify both aliases and direct paths in process tests.

### 14.16 Verification

Plan `profile_denies_unregistered_method`, `legacy_alias_normalizes_to_registered_operation`, `administration_is_ineligible_by_default` and `unclassified_paths_never_reach_handler`.

### 14.17 Acceptance criteria

D4 needs exact method/route table and compatibility policy. Acceptance requires approved sync functions available and all other operations refused under real executable wiring.

### 14.18 Outstanding decisions

Confirm which identity and Books actions the sync process actually requires. No tests or freeze.

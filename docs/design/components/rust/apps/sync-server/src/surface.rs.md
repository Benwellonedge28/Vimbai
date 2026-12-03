

# Sync operation exposure

## 14.1 Document identity

**Work package** Sync operation exposure · P2, P6, P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/apps/sync-server/src/surface.rs` · **Design path** `docs/design/components/rust/apps/sync-server/src/surface.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `497bbd1fae60a7663367dc72e0bbce9a9d604b8c` · **Review** Complete pinned file read, with named consumer boundaries reconciled where identified

**Authority and responsible component** Sync surface owns operation eligibility. Gateway and API own authentication and authorization.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Expose only registered sync/device operations, required identity actions and minimal health endpoints for the deployment.

## 14.3 Existing implementation

`serves` performs segment-prefix matching for identity, books and health. No method or route registration check occurs here. The gateway can rewrite before the predicate in actual composition. Tests assert representative paths and exclude journal paths.

## 14.4 Architectural design

Use a validated policy table on actual route identifiers and methods after one canonical rewrite. Separate public health and identity entrypoints from authorized Book operations.

## 14.5 Directory and file structure

`surface.rs` owns this policy decision. `main.rs` mounts the middleware and selects the active profile. API router registry supplies known route identity.

## 14.6 File-level specifications

Propose `classify(route: &RegisteredRoute, method: HttpMethod, version: ProfileRevision) -> SurfaceDecision`. A decision returns the registered operation class or a concealed refusal. Matching uses route identity, not prefix strings.

## 14.7 Behavioural contracts

For an unregistered combination or unknown version refuse without calling a protected handler. Run the same decision before and after mount translation by testing normalized identities. Do not allow method inference for routes whose behavior differs.

## 14.8 Data contracts

Allowed operation registry defines identifier, method, approved aliases, profile and handling role. Protected scope comes from trusted context.

## 14.9 Financial invariants

The surface refuses ordinary direct posting routes. Accepted sync mutations remain governed by the offline ledger and conflict contracts.

## 14.10 Error handling

Unknown or excluded operation returns the approved bounded not-found projection. Invalid route tables stop profile startup. No raw request target in protected failure logs.

## 14.11 Integration

Both process wrapper and tests validate the routed result. Cross-check gateway rewrite and API path registration.

## 14.12 Migration

Record deployed sync operations and aliases before adopting exact registration. Remove wide prefix allowance only under explicit compatibility migration.

## 14.13 Security and privacy

Public identity endpoints need individual approval. Policy and account administration do not become exposed through a shared prefix. Test middleware's actual invocation order.

## 14.14 Resource management

Use stable table lookups, configured request budgets and no resource allocation based on unverified path size.

## 14.15 Implementation sequence

Inventory used entry points → sign off approved method/route set → implement table selection → qualify both aliases and direct paths in process tests.

## 14.16 Verification

Plan `profile_denies_unregistered_method`, `legacy_alias_normalizes_to_registered_operation`, `administration_is_ineligible_by_default` and `unclassified_paths_never_reach_handler`.

## 14.17 Acceptance criteria

D4 needs exact method/route table and compatibility policy. Acceptance requires approved sync functions available and all other operations refused under real executable wiring.

## 14.18 Outstanding decisions

Confirm which identity and Books actions the sync process actually requires. No tests or freeze.

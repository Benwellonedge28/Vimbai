# choose.rs design contract

**Contract:** TRUST6-004 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/choose.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Select explicit qualified backend and capabilities before mutation; mock/test profile cannot become production persistence.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseBackendUnavailable prevents fallback to a different store. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-004-A1

Requested PostgreSQL unavailable: fake and file receive zero mutation requests. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Resolve deployment backend explicitly after recovery

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `3e5ff34cdc6a5c329a6e2927a19e69ee851732a7`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Engine/worker provider selection

**Typed input and preconditions:** Backend selector, authenticated database identity, expected schema and verified cut; pinned deployment requires configured Postgres without fallback..

**Required result:** Require exact authorized provider scope and active routing generation before traffic; before activation use isolated qualified rehearsal only.

**Failure/no-effect boundary:** Missing deployment DB never silently uses file or Neo4j and cannot reintroduce old state.

**Acceptance cases (NotRun):**

- B110-05-A: Missing configured Postgres blocks startup without alternate records.
- B110-05-B: Connected database at wrong cut/schema never qualifies even if conventional health endpoint answers.


## Hosted store selection and qualified readiness

### Ownership

This file owns explicit hosted provider selection and readiness classification.

### Does not own

This file does not own credentials, policy approval, or manufacturing a financial receipt.

### Invariants

The legacy selection names PostgreSQL when its variable is present and refuses Neo4j fallback. Keep configured, reachable, store identity verified and schema/write ready separate. Qualified startup verifies the intended store identity and schema before claiming Ready and never creates an empty substitute for an unavailable target.

### Integration

~~~text
Deployment configuration and expected store identity
   ↓
Hosted store selection and qualified readiness
   ↓
Runtime readiness and admission gates
~~~

### Scalability

Check readiness per deployment/store generation, not per mere configuration read.

### Determinism

Pin resolved deployment profile, registry revision and expected target identity before health evaluation.

### Resource safety

Reject missing or mismatching store selection; sanitize sensitive connection diagnostics.

### Errors

ProviderUnconfigured, StoreIdentityMismatch, SchemaUnready.

### Serialization

Profile and provider kind, expected target identity, schema generation and redacted result.

### Testing

**Proposed; NotRun.** Only a legacy Neo4j setting leaves hosted startup blocked; name-only Postgres or reachable wrong-store endpoint is not Ready.

---

## Reconciled contract: choose.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## choose.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/choose.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `3e5ff34cdc6a5c329a6e2927a19e69ee851732a7`. Full source inspected. Authority: database crate and comprehensive design; proposed interfaces require consumer reconciliation.

### Ownership and observed implementation
Own deployment store selection, not authorization, migration execution or domain arithmetic. `GraphHandle = Arc<dyn Graph + Send + Sync>`; `deployment_from_env` opens Postgres when VIMBAI_POSTGRES_URL exists, otherwise refuses. `deployment_kind_from_env` reports configuration presence, not readiness. Tests mutate process environment under a module-local mutex. Preserve ADR-007 PostgreSQL deployment policy; local SQLite is a separate explicitly selected profile. Neo4j is migration-only under the observed policy.
### Proposed interface and algorithm
`StoreSelection::parse(snapshot: &ConfigSnapshot) -> Result<ValidatedStoreConfig, ConfigFault>`; `open(config: &ValidatedStoreConfig, requirements: &RequiredCapabilities) -> Result<VerifiedStore, OpenFault>`. Types are proposed, not existing exports. Capture configuration once at composition root; reject absent, blank, malformed or conflicting settings. Resolve secret reference without logging DSN. Open selected backend only; verify deployment identity, schema digest, permissions and required transaction capabilities before publishing handle. Return Configured/Connecting/Ready/Degraded/Unavailable separately; health must not equate configured with ready. Use typed errors Missing, Invalid, SecretUnavailable, Connection, WrongDeployment, Schema, Capability, Budget. Never fall back to an empty database. Worker and API compare deployment identity and config revision, not raw secret strings. Rotate credentials by preparing and validating replacement pool, then drain old leases; reject stale fencing tokens. No implicit cross-deployment failover. Local runtime must inject explicit SQLite configuration and retain offline authority.
### Integration and resilience
Depends on database lib, migrations, backend constructors, runtime configuration and secret provider; consumed by API, worker and local composition roots (actual call sites pending). Budget connection time, pool size, retry and drain by deployment; backpressure rather than unbounded retries. No secrets in Debug, error or health. Verify mode uses least privilege; migration authority separate. Existing env functions remain compatibility adapters until all callers migrate. Tests use injected immutable configuration, not process-wide mutation. Safe Rust only; driver trust boundary documented.
### Acceptance criteria
1. Missing DSN refuses deployment without creating a store.
2. Blank or malformed DSN yields typed invalid configuration.
3. Neo4j-only configuration refuses deployment.
4. Unreachable PostgreSQL reports unavailable, never ready.
5. Wrong deployment identity refuses publication.
6. Missing required transaction capability refuses protected operations.
7. API and worker resolve identical identity from identical snapshot.
8. Secret rotation drains old leases without cross-deployment writes.
9. Explicit local profile opens without network dependency.
10. Logs and errors contain no DSN credentials.

### Freeze gate
Resolve actual callers, canonical types, nested instructions and backend conformance; execute acceptance tests and approve exact digest before D4/D5.


### Batch 399 — Protected provider qualification and selection

#### 14.1 Document identity

**Work package** Protected provider qualification and selection · P8 prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/choose.rs` · **Design path** `rust/crates/adapters/database/src/choose.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `3e5ff34cdc6a5c329a6e2927a19e69ee851732a7` · **Review** Full chooser reviewed with records.rs selection, provider open paths and accepted storage ADR.

**Authority and responsible component** The database adapter qualifies an explicitly selected provider. Deployment composition owns configuration and route exposure.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Define one protected provider selection boundary under ADR-007 for deployment and device modes. The contract applies to explicit protected activation and preparation of a replacement writer. It does not change legacy setup or choose a backend based on caller input.

#### 14.3 Existing implementation

deployment_from_env opens PostgresGraph if VIMBAI_POSTGRES_URL is present and refuses other hosted providers. deployment_kind_from_env only identifies configuration. API records::from_env first checks a local override, deriving SQLite versus JSON from the file suffix. It collapses failures to None for compatibility. SQLite open can migrate. Existing Graph flags express broad edges/transactions; they prove neither protected ordering nor durability.

#### 14.4 Architectural design

Resolve validated configuration once in the composition root. Hosted mode explicitly selects the ADR-007 PostgreSQL writer. Sovereign device mode explicitly binds the configured SQLite file and trusted local issuer. Capture immutable provider-instance provenance during open; qualification compares it with expected deployment and protected profile. Keep a serving capability private to the protected composition. No environment precedence, filename extension, cache, generic Graph flag or installed provider may independently construct proof.

#### 14.5 Directory and file structure

Keep generic chooser and legacy call sites under their existing compatibility owners. Use choose.rs for the isolated classification and qualified-provider factory, postgres.rs and sqlite.rs for real evidence, schema control in existing migrations.rs flow, and typed API state in the existing api-server crate. Provider tests prove acquisition and schema effects; existing hosted and offline tests prove runtime binding.

#### 14.6 File-level specifications

Propose `assess_protected_provider(request: &ProtectedProviderRequest, evidence: Option<&ProviderQualificationEvidence>) -> Result<Qualification, QualificationFault>`. It is pure. A validated request carries enabled, mode (Hosted or Device), selected backend (PostgreSQL, SQLite, Other or Missing), exact expected deployment/profile, accepted schema digest and writer generation. Private evidence carries backend, exact tuple, mode-specific actual writer and durability predicates, approved schema/digest, typed operation conformance and reconciled recovery proof. Acquisition validates evidence provenance and freshness before invoking the function. Qualification is a decision, not the usable runtime permit.

#### 14.7 Behavioural contracts

Apply first-match order: Disabled if explicitly disabled. Otherwise MissingSelection for Missing. Require Hosted→PostgreSQL or Device→SQLite, else UnsupportedProvider. Missing evidence gives EvidenceUnavailable. Check actual backend, deployment and profile match, else ScopeMismatch. Check approved schema digest equality, else SchemaMismatch. Require definitive writer proof and any mode-specific durability checks, else WriterUnqualified. Require checked protected transaction capability, else ContractUnqualified. Require exact expected writer generation and verified recovery tuple, else RecoveryUnqualified. Then Eligible. This selector has no I/O, clock or implicit fallback. The constructor of the usable permit additionally binds generation and capability to the exact opened instance. A staged permit cannot serve until the route release checks complete.

#### 14.8 Data contracts

Use opaque configured identity, backend kind, approved schema SHA-256 and checked monotonic writer generation. Qualify the actual opened PostgreSQL primary with approved connection identity and durability settings; qualify SQLite with canonical file identity, actual foreign-key/WAL/durability results and an existing qualified file. Provisioning a new dataset is a separate authorized mode with empty-state evidence. Do not infer dataset identity from DSN, file path or schema version alone.

#### 14.9 Financial invariants

The provider gate does not change financial data. It prevents valid operations from being sent to the wrong or stale writer. A change in writer never changes stable batch identity or permits missing posted history.

#### 14.10 Error handling

An unavailable protected provider keeps the protected route unavailable and may leave explicitly admitted compatibility operations running independently where safe. Preserve typed qualification faults internally without DSN or path. A controlled re-open requires fresh evidence and cannot fall back to an empty store.

#### 14.11 Integration

Keep hosted engine and worker configuration aligned to a common deployment identity. Protected mutators, publisher and recovery commands consume the same writer instance or a qualified equivalent in the same fenced writer generation. For replacement, revoke the old writer generation, qualify the candidate, then enable its routes under the new permit. Use the approved provider failover procedure, not a pointer swap while the old writer can still commit.

#### 14.12 Migration

Run schema updates under the existing migration authority before qualification. Verify startup with legacy JSON found, wrong database, stale target and unsupported rollback. The existing import-by-filename behavior cannot count as protected migration or acknowledged-history recovery.

#### 14.13 Security and privacy

Resolve credentials through approved provider settings, keep them outside evidence and logs, and protect broker/service boundaries independently. The usable permit is created within trusted composition and scoped to a specific deployment/profile, exact store instance and generation. No caller can select a different writer.

#### 14.14 Resource management

Use existing deployment budgets for connection, lock and recovery work. Bound startup waits and perform heavy validation off request workers. Avoid rechecking bounded static schema on every request; per-operation live key/session membership checks still apply.

#### 14.15 Implementation sequence

Implement and verify the pure decision, qualify actual adapter signals, integrate closed startup and replacement transitions, then verify runtime route behavior and failover.

#### 14.16 Verification

Plan protected_hosted_never_chooses_local_override, protected_device_missing_store_does_not_provision, protected_graph_flags_insufficient, protected_engine_rejects_stale_generation and protected_failed_replacement_keeps_routes_closed. Use the existing chooser tests for legacy compatibility.

#### 14.17 Acceptance criteria

D4 applies to the isolated decision with validated inputs. Provider factory D4 needs real adapter evidence, exact provisioning and migration approvals, live writer generation enforcement and reviewed recovery integration. Product readiness needs exercised restart and failure conditions.

#### 14.18 Outstanding decisions

Provider constructor, connection protection, datastore fingerprint provisioning and writer-control mechanism remain D2.

Worked for 1m 45s

### VIMBAI STORE MOVE — COMPREHENSIVE SYSTEM DESIGN

Master document: `STORE-MOVE-DESIGN.md`

| Property                | Specification                                                                      |
| ----------------------- | ---------------------------------------------------------------------------------- |
| Target directory        | rust/apps/store-move/                                                              |
| Existing package        | vimbai_store_move                                                                  |
| Existing executable     | vimbai-store-move                                                                  |
| Architectural layer     | Applications                                                                       |
| Classification          | Storage migration, verification and controlled cutover                             |
| Implementation language | Safe Rust                                                                          |
| Design readiness target | D4                                                                                 |
| Development strategy    | Expand and strengthen the existing implementation                                  |
| Deployment scope        | Offline devices, self-hosted installations, enterprise and distributed deployments |
| Financial authority     | Existing Ledger Core and accounting components                                     |

### PART I — REPOSITORY BASELINE

### 1\. Existing repository structure

The repository inspection immediately preceding this request established the following structure at commit `3ff371d3e2afee6eed4b7f1d5e85193fa322c0d3`.

```text
rust/apps/store-move/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   └── main.rs
└── tests/
    ├── cutover.rs
    └── move.rs
```

All five existing files were read completely.

| File             | Size         | Existing responsibility                             |
| ---------------- | ------------ | --------------------------------------------------- |
| Cargo.toml       | 435 bytes    | Package and dependencies                            |
| src/lib.rs       | 10,590 bytes | Storage selection, migration, planning and receipts |
| src/main.rs      | 3,896 bytes  | CLI and application execution                       |
| tests/cutover.rs | 4,341 bytes  | Planning, migration guards and receipts             |
| tests/move.rs    | 3,280 bytes  | Migration fidelity and backend validation           |
| Total            | 22,542 bytes |                                                     |

The application shall be expanded rather than replaced with an unrelated migration system.

### 2\. Existing dependencies

```toml
[dependencies]
vimbai_store = { path = "../../crates/adapters/database" }
serde_json = { workspace = true }
```

The existing database abstraction is an appropriate foundation. Store Move must continue using the authoritative database adapter.

Additional dependencies shall only be introduced when required by actual published component interfaces.

### 3\. Existing implementation

The following interfaces already exist:

```rust
Store::open()
Store::graph()

move_all()
move_guarded()
cutover()

Cutover::to_text()

Receipt::faithful()
Receipt::to_text()
Receipt::write()
```

The application currently uses:

```rust
vimbai_store::dump::Dump
vimbai_store::dump::Restored
vimbai_store::Graph
vimbai_store::StoreError
```

The existing migration process is essentially:

```mermaid
flowchart TD
    A[Open source] --> B[Open destination]
    B --> C[Take source dump]
    C --> D[Optionally write dump]
    D --> E[Restore destination]
    E --> F[Take destination dump]
    F --> G[Compare source and destination]
    G --> H[Produce migration receipt]
```

This foundation shall be retained while strengthening consistency, security, scalability, recoverability and cutover coordination.

### 4\. Existing supported backends

| Backend    | Source            | Guarded destination |
| ---------- | ----------------- | ------------------- |
| JSON file  | Supported         | Supported           |
| SQLite     | Supported         | Supported           |
| PostgreSQL | Supported         | Supported           |
| Neo4j      | Legacy extraction | Prohibited          |
| In-memory  | Prohibited        | Prohibited          |

Neo4j shall remain a legacy migration source in accordance with the existing ADR-007 direction.

Store Move must not introduce new database technologies independently of the database adapter.

### 5\. Existing implementation weaknesses

The following findings arise from the actual source inspected.

| Existing weakness                                    | Required improvement                             |
| ---------------------------------------------------- | ------------------------------------------------ |
| move_all() bypasses guarded checks                   | Mandatory validated execution path               |
| Rehearsal still writes to its supplied destination   | Isolated rehearsal environments                  |
| Occupied destination override permits mixing records | Verified resume or authorised import only        |
| Source and destination opened repeatedly             | Coordinated endpoint sessions                    |
| No explicit same-store detection                     | Canonical endpoint identity checks               |
| Planning and copying use separate reads              | Snapshot-bound migration plans                   |
| Migration uses a complete in-memory Dump             | Bounded streaming                                |
| CLI uses usize::MAX / 2                              | Complete paginated enumeration                   |
| PostgreSQL pool size fixed at four                   | Configurable resource governance                 |
| Raw DSNs appear in receipts                          | Credential redaction                             |
| Direct dump file writes                              | Protected atomic artifact publication            |
| Direct receipt writes                                | Durable evidence publication                     |
| Empty differences treated as sufficient proof        | Explicit completeness and integrity verification |
| No application-level durable checkpoints             | Resumable migration coordination                 |
| No explicit production traffic fencing               | Controlled activation                            |
| Additional positional arguments accepted             | Strict CLI validation                            |
| Missing option values may be accepted                | Mandatory option validation                      |
| Clock failure silently becomes timestamp zero        | Explicit timestamp validity                      |
| Occupied destination error uses source counts        | Accurate destination occupancy                   |
| Fixed one-week source retention recommendation       | Configurable verified retirement policy          |

The design shall address these issues without duplicating functionality already owned by the database adapter or other Vimbai components.

The fresh repository check returned the same commit and directory contents. Therefore, the previously inspected source remains applicable to this design.

### PART II — ARCHITECTURAL RESPONSIBILITIES

### 6\. Purpose

Store Move shall be Vimbai's authoritative storage migration coordination application.

It shall allow authorised operators to relocate existing Vimbai information between supported storage environments while preserving financial history, operational records, relationships, ownership, security evidence and applicable configuration.

It shall support migration from a single offline device through large distributed organisational installations, subject to the capabilities of the underlying components.

Store Move shall own the migration process, but not the internal implementation of the components participating in that process.

### 7\. Fundamental architectural guarantees

| Guarantee         | Requirement                                                            |
| ----------------- | ---------------------------------------------------------------------- |
| Completeness      | Every required record and relationship is accounted for                |
| Fidelity          | Existing information is preserved without unintended transformation    |
| Atomic activation | Unverified destinations cannot become authoritative                    |
| Consistency       | Migration represents an identifiable consistent source state           |
| Integrity         | Corruption and unauthorised modification are detectable                |
| Immutability      | Committed financial history is not rewritten                           |
| Determinism       | Equivalent migration inputs produce equivalent logical state           |
| Idempotency       | Repeated execution does not duplicate financial records                |
| Traceability      | Every migration operation produces attributable evidence               |
| Recoverability    | Interrupted migrations can be safely resumed or reconciled             |
| Confidentiality   | Sensitive information remains protected                                |
| Isolation         | One failed migration does not unnecessarily affect other installations |
| Portability       | Supported storage environments remain interchangeable                  |
| Scalability       | No arbitrary hardcoded business-volume ceilings                        |
| Independence      | Core migration does not require Vimbai-managed cloud services          |
| Verifiability     | Migration results can be independently checked                         |

### 8\. Responsibility boundaries

Store Move shall not duplicate the responsibilities of existing or previously designed Vimbai components.

| Component         | Authoritative responsibility                                | Store Move responsibility                        |
| ----------------- | ----------------------------------------------------------- | ------------------------------------------------ |
| Common            | Money, identifiers, dates and shared primitives             | Consume authoritative types                      |
| Runtime           | Execution, scheduling, concurrency and resource management  | Submit migration workloads                       |
| Ledger Core       | Financial invariants, posting and immutable history         | Request applicable verification                  |
| Ledger Services   | Ledger operations and financial views                       | Obtain verification evidence                     |
| Accounting        | Recognition, classification and financial treatment         | Preserve existing accounting state               |
| Database adapter  | Physical persistence, snapshots, extraction and restoration | Coordinate migration sessions                    |
| Wire adapter      | Canonical data representation                               | Consume supported exchange formats               |
| Gateway adapter   | Request boundary enforcement                                | Integrate only when remotely invoked             |
| Application       | Business operation orchestration                            | Request authorised migration operations          |
| Security          | Security policy and enforcement decisions                   | Enforce migration decisions                      |
| Platform Identity | Authentication and credentials                              | Verify operator identity                         |
| RBAC              | Role-based access decisions                                 | Consume role authorisation                       |
| ABAC              | Attribute-based access decisions                            | Consume contextual authorisation                 |
| Tenancy           | Organisation and Book isolation                             | Preserve authorised scope                        |
| Books             | Book lifecycle and portable Book containers                 | Coordinate supported Book relocation             |
| Documents         | Document content and lifecycle                              | Coordinate document preservation                 |
| Multimodal        | OCR and information extraction                              | No independent extraction                        |
| Offline Sync      | Replication and conflict resolution                         | Coordinate migration barriers and change streams |
| Events            | Event delivery infrastructure                               | Publish migration lifecycle events               |
| Cache             | Cache management                                            | Request invalidation after activation            |
| Admin             | Administrative authority and operations                     | Expose authorised migration controls             |
| Integrations      | External provider communication                             | Coordinate provider transition                   |
| Audit             | Audit evidence and audit operations                         | Supply migration evidence                        |
| Compliance        | Regulatory requirements                                     | Consume applicable migration restrictions        |
| Local Runtime     | Local application hosting                                   | Coordinate installation transition               |
| API Server        | Connected application hosting                               | Coordinate traffic transition                    |
| Worker            | Background execution hosting                                | Delegate applicable background workloads         |
| Sync Server       | Synchronisation hosting                                     | Coordinate replica transition                    |

Proposed components shall only be integrated when their authoritative interfaces are available.

### 9\. Architectural position

Authorised operator

CLI or approved administrative interface

Store Move

Discovery · Planning · Authorisation · Transfer · Verification · Cutover · Recovery

Shared runtime

Database adapter

Security and identity

Ledger verification

Books and documents

Offline synchronisation

Source

Preserved state

Destination

Verified state

### 10\. Operations that must remain distinct

| Operation                       | Owner                                        |
| ------------------------------- | -------------------------------------------- |
| Storage relocation              | Store Move coordination                      |
| Schema migration                | Database adapter                             |
| Backup creation                 | Authoritative storage and content components |
| Backup restoration              | Authoritative storage and content components |
| Book portability                | Books platform                               |
| Synchronisation                 | Offline Sync                                 |
| External accounting data import | Application and domains                      |
| Accounting conversion           | Accounting                                   |
| Journal posting                 | Ledger Core                                  |
| Storage cutover                 | Store Move with deployment hosts             |
| Infrastructure retirement       | Authorised administrative operations         |

Moving existing records is not the same as importing transactions into a new accounting system.

Existing financial transactions must not be reposted during storage relocation.

### PART III — EXPANDED DIRECTORY ARCHITECTURE

### 11\. Root directory

The following is the proposed expanded structure, not a claim that these files already exist.

```text
rust/apps/store-move/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── STORE-MOVE-DESIGN.md
├── STORE-MOVE-CONTRACT.md
│
├── src/
├── contracts/
├── specifications/
├── configuration/
├── policies/
├── deployment/
├── runbooks/
├── docs/
├── fixtures/
├── tests/
├── benches/
└── examples/
```

### 12\. Complete proposed source architecture

```text
src/
├── main.rs
├── lib.rs
│
├── foundation/
├── cli/
├── configuration/
├── bootstrap/
├── endpoints/
├── discovery/
├── capabilities/
├── compatibility/
├── scope/
├── planning/
├── authorisation/
├── preflight/
├── sessions/
├── strategies/
├── snapshot_binding/
├── extraction_binding/
├── transfer/
├── staging/
├── restoration_binding/
├── checkpointing/
├── incremental_binding/
├── verification/
├── reconciliation/
├── rehearsal/
├── cutover/
├── rollback/
├── recovery/
├── source_retention/
├── artifacts/
├── receipts/
├── evidence/
├── security_binding/
├── identity_binding/
├── tenancy_binding/
├── books_binding/
├── documents_binding/
├── ledger_binding/
├── application_binding/
├── runtime_binding/
├── offline_binding/
├── federation_binding/
├── hosting_binding/
├── events_binding/
├── integrations_binding/
├── resources/
├── progress/
├── diagnostics/
├── errors/
└── legacy/
```

Each directory represents a logical responsibility boundary. Implementation may consolidate small related modules where separate files would introduce unnecessary fragmentation.

### 13\. Foundation

```text
foundation/
├── mod.rs
├── migration_id.rs
├── migration_context.rs
├── migration_state.rs
├── migration_outcome.rs
├── migration_mode.rs
├── operation_reference.rs
├── evidence_reference.rs
├── endpoint_reference.rs
└── version.rs
```

Foundation shall define migration-specific concepts.

It shall use authoritative Common types rather than introduce new generic identifiers, money representations or time implementations.

A migration identity must distinguish one authorised relocation operation from every other operation.

### 14\. CLI

```text
cli/
├── mod.rs
├── arguments.rs
├── parser.rs
├── validation.rs
├── dispatch.rs
├── help.rs
├── exit_status.rs
│
├── commands/
│   ├── mod.rs
│   ├── inspect.rs
│   ├── plan.rs
│   ├── rehearse.rs
│   ├── execute.rs
│   ├── status.rs
│   ├── resume.rs
│   ├── verify.rs
│   ├── activate.rs
│   ├── rollback.rs
│   └── report.rs
│
└── output/
    ├── mod.rs
    ├── human.rs
    ├── structured.rs
    ├── progress.rs
    └── redacted.rs
```

The existing positional CLI shall be preserved through a compatibility interface.

The expanded command model shall separate planning, copying, verification and activation.

Unknown options, missing values and ambiguous invocations must be rejected.

### 15\. Configuration

```text
configuration/
├── mod.rs
├── model.rs
├── loading.rs
├── precedence.rs
├── validation.rs
├── defaults.rs
├── environment.rs
├── credential_references.rs
├── effective_configuration.rs
└── redaction.rs
```

Configuration shall support source and destination references, migration strategies, runtime policy references, resource budgets, evidence destinations, retention policy and deployment coordination.

Passwords and protected keys must not be embedded in ordinary migration plans.

### 16\. Bootstrap

```text
bootstrap/
├── mod.rs
├── initialise.rs
├── composition.rs
├── dependencies.rs
├── capability_resolution.rs
├── environment_validation.rs
├── shutdown.rs
└── startup_report.rs
```

Bootstrap shall assemble required authoritative components.

It shall not start an independent API server or construct a competing execution runtime.

### 17\. Endpoints

```text
endpoints/
├── mod.rs
├── descriptor.rs
├── parsing.rs
├── resolution.rs
├── identity.rs
├── equivalence.rs
├── validation.rs
├── access_mode.rs
├── connection_binding.rs
├── source.rs
├── destination.rs
│
└── backend_binding/
    ├── mod.rs
    ├── file.rs
    ├── sqlite.rs
    ├── postgres.rs
    └── neo4j.rs
```

These files shall bind the existing database adapter.

They must not contain independent SQL, Cypher, connection pools or database implementations.

Endpoint identity verification must detect when differently written endpoint names refer to the same underlying store.

Examples include relative and absolute file paths, symbolic links and different connection descriptors resolving to the same database.

### 18\. Discovery

```text
discovery/
├── mod.rs
├── source_inventory.rs
├── destination_inventory.rs
├── record_inventory.rs
├── relationship_inventory.rs
├── content_inventory.rs
├── schema_inventory.rs
├── version_inventory.rs
├── dependency_inventory.rs
├── installation_inventory.rs
└── discovery_report.rs
```

Discovery shall establish what exists before planning migration.

It shall consume authoritative record and relationship registries rather than maintain a second hardcoded list of every Vimbai record kind.

### 19\. Capabilities

```text
capabilities/
├── mod.rs
├── source_capabilities.rs
├── destination_capabilities.rs
├── required_capabilities.rs
├── comparison.rs
├── strategy_eligibility.rs
├── unsupported.rs
└── capability_report.rs
```

The existing `Graph::capabilities()` mechanism shall be reused and expanded through the database adapter where necessary.

A destination incapable of preserving required relationships, precision, metadata or integrity evidence must be rejected.

### 20\. Compatibility

```text
compatibility/
├── mod.rs
├── storage_versions.rs
├── schema_versions.rs
├── format_versions.rs
├── component_versions.rs
├── record_compatibility.rs
├── relationship_compatibility.rs
├── monetary_compatibility.rs
├── security_compatibility.rs
├── document_compatibility.rs
├── feature_compatibility.rs
└── compatibility_report.rs
```

Compatibility shall establish whether the destination can faithfully represent the source.

Physical schema conversion remains the responsibility of the database adapter.

Accounting conversions remain the responsibility of Accounting.

### 21\. Migration scope

```text
scope/
├── mod.rs
├── selection.rs
├── installation_scope.rs
├── organisation_scope.rs
├── book_scope.rs
├── dependency_closure.rs
├── shared_dependencies.rs
├── exclusions.rs
├── scope_validation.rs
└── scope_manifest.rs
```

The current whole-store migration capability shall be preserved.

Scoped organisation or Book migration is a proposed extension that must depend on authoritative tenancy, ownership and dependency-closure contracts.

A scoped migration must not silently omit required shared information or expose unrelated organisations' records.

### 22\. Planning

```text
planning/
├── mod.rs
├── request.rs
├── builder.rs
├── plan.rs
├── plan_identity.rs
├── plan_validation.rs
├── source_state_binding.rs
├── destination_state_binding.rs
├── strategy_selection.rs
├── dependency_order.rs
├── resource_estimation.rs
├── capacity_estimation.rs
├── downtime_estimation.rs
├── risk_evidence.rs
├── acceptance_conditions.rs
└── plan_report.rs
```

The existing `Cutover` structure shall evolve into a more comprehensive migration plan.

A plan shall identify:

* Source and destination.

* Authorised scope.

* Required capabilities.

* Source snapshot or revision.

* Destination state.

* Selected migration strategy.

* Expected records, relationships and content.

* Required resources.

* Verification requirements.

* Cutover conditions.

* Recovery requirements.

Plans must become invalid when material source or destination conditions change.

### 23\. Authorisation

```text
authorisation/
├── mod.rs
├── operator_context.rs
├── migration_request.rs
├── decision_binding.rs
├── approval_binding.rs
├── approval_evidence.rs
├── scope_authority.rs
├── activation_authority.rs
├── rollback_authority.rs
├── expiry.rs
└── revocation.rs
```

Store Move shall request authoritative permission for migration operations.

Possession of database credentials alone shall not be treated as sufficient proof of Vimbai-level migration authority.

Where an installation is being recovered without normal application availability, recovery authority must follow a separately documented security procedure.

### 24\. Preflight

```text
preflight/
├── mod.rs
├── orchestrator.rs
├── source_access.rs
├── destination_access.rs
├── same_store.rs
├── destination_occupancy.rs
├── source_consistency.rs
├── schema_compatibility.rs
├── capability_compatibility.rs
├── storage_capacity.rs
├── resource_availability.rs
├── security_readiness.rs
├── backup_readiness.rs
├── host_readiness.rs
├── replication_readiness.rs
├── evidence_readiness.rs
└── report.rs
```

Preflight shall prevent unsafe migrations before transferring information.

Planning should not create or modify production storage merely to inspect its state. Where backend opening performs initialization, the database adapter must provide an appropriate inspection interface.

### 25\. Migration sessions

```text
sessions/
├── mod.rs
├── session.rs
├── lifecycle.rs
├── source_session.rs
├── destination_session.rs
├── snapshot_reference.rs
├── authority_reference.rs
├── lease_binding.rs
├── ownership_binding.rs
├── expiration.rs
└── release.rs
```

Sessions shall coordinate validated source and destination handles.

Locking, leases and transaction implementation remain owned by the database and runtime components.

### 26\. Migration strategies

```text
strategies/
├── mod.rs
├── strategy.rs
├── selection.rs
├── eligibility.rs
│
├── offline/
│   ├── mod.rs
│   ├── preparation.rs
│   ├── execution.rs
│   └── completion.rs
│
├── snapshot/
│   ├── mod.rs
│   ├── preparation.rs
│   ├── execution.rs
│   └── completion.rs
│
├── online/
│   ├── mod.rs
│   ├── baseline.rs
│   ├── change_catchup.rs
│   ├── final_barrier.rs
│   └── completion.rs
│
├── recovery/
│   ├── mod.rs
│   ├── preparation.rs
│   ├── execution.rs
│   └── completion.rs
│
└── cross_backend/
    ├── mod.rs
    ├── compatibility.rs
    └── coordination.rs
```

Offline and snapshot migration shall be implemented first.

Online migration must remain unavailable until consistent snapshots, durable change streams, authority fencing and final reconciliation are supported.

### 27\. Snapshot binding

```text
snapshot_binding/
├── mod.rs
├── request.rs
├── acquisition.rs
├── consistency_evidence.rs
├── snapshot_reference.rs
├── snapshot_validation.rs
├── retention_binding.rs
├── expiration.rs
└── release.rs
```

Store Move shall request snapshots from the database adapter.

It shall not implement its own database snapshot mechanism.

### 28\. Extraction binding

```text
extraction_binding/
├── mod.rs
├── request.rs
├── record_stream.rs
├── relationship_stream.rs
├── metadata_stream.rs
├── content_reference_stream.rs
├── continuation.rs
├── completeness.rs
└── extraction_report.rs
```

The existing `Dump::take()` functionality shall be retained through compatibility interfaces while the database adapter evolves towards bounded extraction.

Extraction shall preserve stored information rather than reconstruct historical relationships from present-day rules.

### 29\. Transfer

```text
transfer/
├── mod.rs
├── coordinator.rs
├── transfer_plan.rs
├── transfer_state.rs
├── stream_binding.rs
├── batch_binding.rs
├── acknowledgement.rs
├── backpressure_binding.rs
├── interruption.rs
├── completion.rs
│
├── local/
│   ├── mod.rs
│   └── coordination.rs
│
├── remote/
│   ├── mod.rs
│   ├── transport_binding.rs
│   └── coordination.rs
│
└── portable/
    ├── mod.rs
    ├── package_binding.rs
    └── coordination.rs
```

Transfer shall coordinate movement between authoritative extraction and restoration interfaces.

It must not implement another wire protocol, encryption algorithm, network transport stack or workload scheduler.

### 30\. Staging

```text
staging/
├── mod.rs
├── destination_preparation.rs
├── isolation.rs
├── staging_identity.rs
├── occupancy_validation.rs
├── namespace_binding.rs
├── write_authority.rs
├── staging_status.rs
├── quarantine.rs
└── cleanup_binding.rs
```

A destination under migration shall remain isolated from ordinary production writes.

Partial migration data must not be presented as a complete operational Book.

### 31\. Restoration binding

```text
restoration_binding/
├── mod.rs
├── request.rs
├── record_restore.rs
├── relationship_restore.rs
├── metadata_restore.rs
├── content_restore.rs
├── ordering.rs
├── transaction_binding.rs
├── acknowledgement.rs
└── restoration_report.rs
```

The existing `Dump::restore()` mechanism shall be reused through the database adapter.

Restoration must preserve original identifiers and history.

It shall not call normal transaction-creation endpoints to recreate already committed financial operations.

### 32\. Checkpointing

```text
checkpointing/
├── mod.rs
├── checkpoint.rs
├── checkpoint_identity.rs
├── persistence_binding.rs
├── source_position.rs
├── destination_position.rs
├── acknowledgement_binding.rs
├── integrity_evidence.rs
├── validation.rs
├── resume_position.rs
└── completion_marker.rs
```

Store Move owns migration-specific progress semantics.

Durable checkpoint storage remains an authoritative persistence responsibility.

A checkpoint must not advance beyond the destination's confirmed durable state.

### 33\. Incremental migration binding

```text
incremental_binding/
├── mod.rs
├── change_stream_request.rs
├── baseline_position.rs
├── continuation.rs
├── ordering_evidence.rs
├── gap_detection.rs
├── replay_binding.rs
├── catchup_status.rs
├── final_position.rs
└── completion.rs
```

Incremental migration shall consume existing database change streams or Offline Sync contracts where supported.

It must not become a competing synchronisation engine.

### 34\. Verification

```text
verification/
├── mod.rs
├── coordinator.rs
├── verification_plan.rs
├── source_evidence.rs
├── destination_evidence.rs
├── verdict.rs
│
├── structural/
│   ├── mod.rs
│   ├── record_counts.rs
│   ├── relationship_counts.rs
│   ├── identity_preservation.rs
│   ├── relationship_preservation.rs
│   ├── metadata_preservation.rs
│   └── completeness.rs
│
├── integrity/
│   ├── mod.rs
│   ├── digest_binding.rs
│   ├── manifest_binding.rs
│   ├── corruption_evidence.rs
│   └── content_integrity.rs
│
├── financial/
│   ├── mod.rs
│   ├── ledger_evidence.rs
│   ├── monetary_fidelity.rs
│   ├── journal_identity.rs
│   ├── financial_view_comparison.rs
│   └── closed_period_preservation.rs
│
├── security/
│   ├── mod.rs
│   ├── ownership_preservation.rs
│   ├── membership_preservation.rs
│   ├── policy_preservation.rs
│   ├── isolation_evidence.rs
│   └── protection_evidence.rs
│
└── operational/
    ├── mod.rs
    ├── application_readiness.rs
    ├── service_availability.rs
    ├── document_availability.rs
    └── deployment_compatibility.rs
```

Verification shall aggregate authoritative results.

Ledger Core must remain responsible for ledger invariants. The database adapter must remain responsible for storage-level comparisons. Store Move shall not reimplement either.

### 35\. Reconciliation

```text
reconciliation/
├── mod.rs
├── difference_report.rs
├── missing_records.rs
├── unexpected_records.rs
├── changed_records.rs
├── relationship_differences.rs
├── content_differences.rs
├── financial_evidence.rs
├── security_evidence.rs
├── resolution_request.rs
└── reconciliation_status.rs
```

A discrepancy shall prevent successful activation until resolved or handled through an authoritative, explicitly approved procedure.

Reconciliation must not silently change historical financial values to make two stores agree.

### 36\. Rehearsal

```text
rehearsal/
├── mod.rs
├── rehearsal_plan.rs
├── isolation_validation.rs
├── temporary_destination.rs
├── execution_binding.rs
├── verification_binding.rs
├── rehearsal_receipt.rs
├── cleanup_binding.rs
└── rehearsal_report.rs
```

The existing `--rehearse` behaviour shall be strengthened.

A rehearsal must use a destination that cannot accidentally become the active production store.

It may perform real writes into that isolated destination.

### 37\. Cutover

```text
cutover/
├── mod.rs
├── cutover_plan.rs
├── cutover_state.rs
├── approval_validation.rs
├── readiness_validation.rs
│
├── fencing/
│   ├── mod.rs
│   ├── source_write_barrier.rs
│   ├── in_flight_operations.rs
│   ├── authority_epoch_binding.rs
│   └── barrier_evidence.rs
│
├── finalisation/
│   ├── mod.rs
│   ├── final_position.rs
│   ├── final_transfer.rs
│   ├── final_verification.rs
│   └── activation_eligibility.rs
│
├── activation/
│   ├── mod.rs
│   ├── configuration_transition.rs
│   ├── host_transition.rs
│   ├── authority_transition.rs
│   ├── cache_invalidation.rs
│   └── activation_evidence.rs
│
└── post_cutover/
    ├── mod.rs
    ├── readiness_checks.rs
    ├── operational_verification.rs
    ├── source_protection.rs
    └── completion.rs
```

Cutover shall mean the controlled transition of authoritative storage from source to destination.

A successful copy alone is not a successful cutover.

### 38\. Rollback

```text
rollback/
├── mod.rs
├── rollback_plan.rs
├── eligibility.rs
├── authority_validation.rs
├── pre_activation.rs
├── post_activation.rs
├── change_reconciliation_binding.rs
├── host_transition_binding.rs
├── verification_binding.rs
└── rollback_receipt.rs
```

Rollback must distinguish between a destination that has never accepted production writes and one that has.

Once new financial transactions exist on the destination, simply reconnecting users to the old source may lose committed history.

Such rollback shall require authoritative reconciliation or a supported reverse migration.

### 39\. Recovery

```text
recovery/
├── mod.rs
├── interrupted_migration.rs
├── session_recovery.rs
├── checkpoint_recovery.rs
├── uncertain_write.rs
├── uncertain_activation.rs
├── incomplete_artifact.rs
├── destination_quarantine.rs
├── source_validation.rs
├── resume_coordination.rs
└── recovery_report.rs
```

Recovery shall preserve committed state and establish what actually occurred before retrying operations.

An uncertain migration result shall never be automatically classified as failure with no changes.

### 40\. Source retention

```text
source_retention/
├── mod.rs
├── preservation.rs
├── read_only_binding.rs
├── retention_policy_binding.rs
├── legal_hold_binding.rs
├── rollback_availability.rs
├── retirement_eligibility.rs
└── retirement_report.rs
```

Store Move shall not automatically delete the source.

Retirement must be a separate authorised administrative operation.

The existing one-week recommendation shall be replaced with a retention decision derived from operational, legal, recovery and organisational requirements.

### 41\. Artifacts

```text
artifacts/
├── mod.rs
├── artifact_reference.rs
├── artifact_manifest.rs
├── artifact_lifecycle.rs
├── protected_location.rs
├── publication_binding.rs
├── integrity_binding.rs
├── encryption_binding.rs
├── signature_binding.rs
├── incomplete_artifacts.rs
└── artifact_catalogue.rs
```

Store Move shall own the lifecycle of migration-specific artifacts.

The underlying content format, cryptography and protected storage mechanisms remain owned by their respective components.

### 42\. Receipts

```text
receipts/
├── mod.rs
├── receipt.rs
├── receipt_builder.rs
├── receipt_validation.rs
├── receipt_version.rs
├── receipt_identity.rs
│
├── formats/
│   ├── mod.rs
│   ├── human_readable.rs
│   └── structured.rs
│
├── publication.rs
├── signature_binding.rs
├── redaction.rs
└── compatibility.rs
```

The existing `Receipt` structure shall be expanded to distinguish migration verification from production activation.

A receipt must never expose raw passwords or protected connection strings.

### 43\. Evidence

```text
evidence/
├── mod.rs
├── evidence_manifest.rs
├── source_evidence.rs
├── destination_evidence.rs
├── approval_evidence.rs
├── snapshot_evidence.rs
├── transfer_evidence.rs
├── verification_evidence.rs
├── cutover_evidence.rs
├── rollback_evidence.rs
├── recovery_evidence.rs
├── audit_binding.rs
└── evidence_publication.rs
```

Migration evidence must be attributable, verifiable and appropriately protected.

Audit remains responsible for independent audit operations.

### 44\. Security binding

```text
security_binding/
├── mod.rs
├── context.rs
├── migration_policy.rs
├── authorisation.rs
├── obligations.rs
├── protected_credentials.rs
├── encryption_policy.rs
├── key_reference.rs
├── transport_security.rs
├── data_classification.rs
├── quarantine.rs
├── incident_binding.rs
└── redaction.rs
```

These modules shall consume the authoritative security system.

They shall not implement another zero-trust engine or cryptographic policy engine.

### 45\. Identity and tenancy bindings

```text
identity_binding/
├── mod.rs
├── operator_identity.rs
├── service_identity.rs
├── authentication_binding.rs
├── step_up_binding.rs
└── attribution.rs

tenancy_binding/
├── mod.rs
├── organisation_scope.rs
├── book_scope.rs
├── ownership_evidence.rs
├── membership_evidence.rs
├── shared_dependencies.rs
└── isolation_verification.rs
```

Migration must preserve ownership and access relationships.

Relocating a Book must not change its organisation, owner or membership unless a separate authorised operation explicitly performs such a change.

### 46\. Books and documents bindings

```text
books_binding/
├── mod.rs
├── book_inventory.rs
├── book_manifest.rs
├── portable_book_binding.rs
├── book_dependency_closure.rs
├── book_verification.rs
└── book_activation.rs

documents_binding/
├── mod.rs
├── document_inventory.rs
├── content_references.rs
├── revision_preservation.rs
├── signature_preservation.rs
├── attachment_transfer.rs
├── retention_preservation.rs
├── legal_hold_preservation.rs
└── document_verification.rs
```

These bindings shall ensure that a database migration does not leave behind required externally stored content.

They shall not implement competing Book or document formats.

### 47\. Ledger binding

```text
ledger_binding/
├── mod.rs
├── verification_request.rs
├── journal_evidence.rs
├── hash_chain_evidence.rs
├── reversal_evidence.rs
├── monetary_evidence.rs
├── period_evidence.rs
├── balance_evidence.rs
├── financial_view_evidence.rs
└── verification_result.rs
```

The ledger binding shall be a verification integration boundary.

It shall contain no journal posting implementation, no balance calculation algorithm and no independent hash-chain implementation.

### 48\. Application binding

```text
application_binding/
├── mod.rs
├── operation_context.rs
├── migration_authorisation.rs
├── service_readiness.rs
├── domain_verification.rs
├── administrative_transition.rs
└── application_evidence.rs
```

Application binding shall coordinate published business and administrative interfaces without reimplementing business rules.

### 49\. Shared runtime binding

```text
runtime_binding/
├── mod.rs
├── workload_registration.rs
├── execution_request.rs
├── cancellation_binding.rs
├── deadline_binding.rs
├── concurrency_binding.rs
├── backpressure_binding.rs
├── resource_policy_binding.rs
├── supervision_binding.rs
├── shutdown_binding.rs
└── workload_status.rs
```

This directory shall integrate `crates/platform/runtime/`.

It shall not contain:

* A scheduler.

* A thread pool.

* An independent async executor.

* A distributed computing engine.

* A retry engine.

* A general-purpose task queue.

* A resource management engine.

The migration application defines the work. The shared runtime governs its execution.

### 50\. Offline and federation bindings

```text
offline_binding/
├── mod.rs
├── offline_authority.rs
├── replica_inventory.rs
├── pending_changes.rs
├── synchronisation_barrier.rs
├── checkpoint_binding.rs
├── replica_transition.rs
└── reconciliation_binding.rs

federation_binding/
├── mod.rs
├── federation_context.rs
├── authority_reference.rs
├── remote_installation.rs
├── trust_binding.rs
├── transition_coordination.rs
└── federation_evidence.rs
```

Moving a store must not accidentally create two independently writable authoritative replicas.

Distributed authority, replication and federation rules remain outside Store Move.

### 51\. Hosting binding

```text
hosting_binding/
├── mod.rs
├── deployment_descriptor.rs
├── local_runtime.rs
├── api_server.rs
├── worker.rs
├── sync_server.rs
├── maintenance_mode.rs
├── traffic_transition.rs
├── readiness_binding.rs
└── deployment_verification.rs
```

The application shall coordinate supported host transitions.

It must not duplicate the hosting or lifecycle implementations of the respective applications.

### 52\. Events and integrations bindings

```text
events_binding/
├── mod.rs
├── migration_started.rs
├── migration_progressed.rs
├── migration_verified.rs
├── migration_failed.rs
├── cutover_completed.rs
├── rollback_completed.rs
└── publication.rs

integrations_binding/
├── mod.rs
├── provider_inventory.rs
├── credential_reference_binding.rs
├── provider_transition.rs
├── webhook_transition.rs
├── external_storage_binding.rs
└── integration_verification.rs
```

Migration events shall be distinguishable from original business events.

Copying an invoice must not trigger a second invoice email, payment request or financial posting.

### 53\. Resources

```text
resources/
├── mod.rs
├── workload_estimation.rs
├── storage_estimation.rs
├── transfer_estimation.rs
├── runtime_policy_reference.rs
├── capacity_validation.rs
├── pressure_response.rs
└── resource_report.rs
```

Resource estimation is migration-specific.

Resource allocation and execution governance belong to the shared runtime.

### 54\. Progress

```text
progress/
├── mod.rs
├── progress_model.rs
├── phase_progress.rs
├── transfer_progress.rs
├── verification_progress.rs
├── checkpoint_progress.rs
├── estimation.rs
└── reporting.rs
```

Progress shall distinguish records discovered, records transferred, records durably restored and records verified.

A progress display reaching 100% of transferred bytes must not imply successful migration verification.

### 55\. Diagnostics and errors

```text
diagnostics/
├── mod.rs
├── diagnostic_report.rs
├── health_binding.rs
├── failure_context.rs
├── redaction.rs
└── support_bundle.rs

errors/
├── mod.rs
├── migration_error.rs
├── configuration_error.rs
├── endpoint_error.rs
├── authorisation_error.rs
├── compatibility_error.rs
├── transfer_error.rs
├── verification_error.rs
├── cutover_error.rs
├── recovery_error.rs
└── error_mapping.rs
```

Errors shall distinguish operations that never started, operations that partially completed and operations whose outcomes remain uncertain.

Sensitive records and credentials must not appear in diagnostic bundles.

### 56\. Legacy compatibility

```text
legacy/
├── mod.rs
├── store.rs
├── move_all.rs
├── move_guarded.rs
├── cutover.rs
├── receipt.rs
├── cli.rs
└── deprecation.rs
```

The existing public interfaces shall become compatibility entry points into the strengthened implementation.

No compatibility entry point shall bypass mandatory security, consistency or destination safety checks.

### PART IV — MIGRATION EXECUTION CONTRACTS

### 57\. Migration lifecycle

```mermaid
stateDiagram-v2
    [*] --> Requested
    Requested --> Discovering
    Discovering --> Planned
    Discovering --> Failed
    Planned --> AwaitingApproval
    AwaitingApproval --> Approved
    AwaitingApproval --> Rejected
    Approved --> Preparing
    Preparing --> Transferring
    Transferring --> Paused
    Paused --> Transferring
    Transferring --> Verifying
    Verifying --> Verified
    Verifying --> ReconciliationRequired
    ReconciliationRequired --> Verifying
    Verified --> AwaitingCutover
    AwaitingCutover --> Activating
    Activating --> Active
    Activating --> RecoveryRequired
    RecoveryRequired --> Verifying
    Active --> Completed
    Active --> RollbackRequested
    RollbackRequested --> RollingBack
    RollingBack --> RolledBack
    Completed --> [*]
    RolledBack --> [*]
    Failed --> [*]
    Rejected --> [*]
```

Each transition shall have explicit preconditions, postconditions, authorisation requirements and recovery behaviour.

The migration state machine shall not become a second generic workflow engine.

### 58\. End-to-end migration process

* Authenticate the operator.

* Discover source and destination capabilities.

* Resolve the authorised migration scope.

* Determine required records, relationships and content.

* Generate a migration plan.

* Obtain required authorisation and approvals.

* Perform preflight validation.

* Acquire a consistent source snapshot.

* Prepare an isolated destination.

* Transfer and restore information.

* Persist verified migration checkpoints.

* Verify structural, financial and security integrity.

* Reconcile any discrepancies.

* Obtain cutover authorisation.

* Fence source writes and reconcile final changes.

* Activate the verified destination.

* Verify operational readiness.

* Protect the original source.

* Publish the final migration receipt and evidence.

Not every migration requires production activation. Export, rehearsal and recovery verification may terminate before cutover.

### 59\. Migration modes

| Mode        | Behaviour                                                 |
| ----------- | --------------------------------------------------------- |
| Inspect     | Discover endpoint state and capabilities                  |
| Plan        | Produce a proposed migration without transferring records |
| Rehearse    | Perform migration into an isolated destination            |
| Offline     | Transfer while source writes are suspended                |
| Snapshot    | Transfer an identified consistent source state            |
| Online      | Transfer baseline state and supported subsequent changes  |
| Incremental | Continue from an authoritative change position            |
| Resume      | Continue an interrupted authorised migration              |
| Verify      | Verify an existing migration result                       |
| Activate    | Make a verified destination authoritative                 |
| Rollback    | Perform an authorised reverse transition                  |
| Recovery    | Relocate or recover verified recoverable state            |

These modes are proposed extensions to the existing CLI.

### 60\. Backend migration compatibility

| Source / Destination | JSON file   | SQLite           | PostgreSQL       | Neo4j      |
| -------------------- | ----------- | ---------------- | ---------------- | ---------- |
| JSON file            | Conditional | Supported target | Supported target | Prohibited |
| SQLite               | Conditional | Supported target | Supported target | Prohibited |
| PostgreSQL           | Conditional | Conditional      | Supported target | Prohibited |
| Neo4j                | Conditional | Conditional      | Supported target | Prohibited |

Every migration remains subject to capability, schema, security and completeness checks.

This table describes intended support, not verified compatibility for every backend combination.

The database adapter determines whether a particular destination can faithfully represent the source.

### 61\. Consistent source state

A migration must identify the exact source state being transferred.

A source-state reference should include, where supported:

```text
Source state
├── Source identity
├── Storage schema version
├── Snapshot identity
├── Transaction or change position
├── Record registry version
├── Authorised scope
├── Content manifest reference
└── Integrity evidence
```

Records and relationships must not be independently extracted from inconsistent points in time.

If the backend cannot provide a consistent snapshot, migration must use an appropriate offline maintenance procedure or refuse execution.

### 62\. Streaming migration

The existing application currently obtains a complete `Dump` before restoration.

The expanded implementation shall integrate streaming extraction and restoration from the database adapter.

```mermaid
flowchart LR
    A[Consistent source] --> B[Database extraction]
    B --> C[Bounded transfer]
    C --> D[Database restoration]
    D --> E[Durable acknowledgement]
    E --> F[Migration checkpoint]
```

The application shall support:

* Bounded memory consumption.

* Configurable batch policies.

* Durable progress.

* Backpressure.

* Interrupted-transfer recovery.

* Complete enumeration.

* Independent verification.

Batch sizes are operational parameters, not maximum supported business sizes.

### 63\. Scalability

The application shall support migration workloads appropriate to the underlying storage environment.

| Scale                      | Expected approach                              |
| -------------------------- | ---------------------------------------------- |
| Single personal Book       | Local snapshot or offline transfer             |
| Household installation     | Local or portable migration                    |
| Small business             | Offline or staged migration                    |
| Medium organisation        | Streaming and resumable migration              |
| Large enterprise           | Snapshot and controlled incremental migration  |
| Multinational organisation | Authorised partitioned migration               |
| Government                 | Governed migration with comprehensive evidence |
| Distributed infrastructure | Coordinated authority and replica transition   |

The design must not impose an arbitrary maximum number of Books, records, organisations or journal entries.

Actual throughput and maximum practical workload shall be established through benchmarks and infrastructure capacity.

### 64\. Concurrency and parallelism

Store Move shall define which migration operations are independent and which require ordering.

The shared runtime shall determine how eligible work is executed.

| Operation                         | Concurrency requirement                               |
| --------------------------------- | ----------------------------------------------------- |
| Independent content transfer      | May execute concurrently                              |
| Independent authorised partitions | May execute concurrently                              |
| Dependent record restoration      | Must preserve required dependencies                   |
| Relationship restoration          | Must respect endpoint existence and storage contracts |
| Checkpoint advancement            | Must reflect durable completion                       |
| Ledger history verification       | Must preserve authoritative verification semantics    |
| Final cutover                     | Must use exclusive authority coordination             |

Parallel execution must never change the logical migration result.

### 65\. Idempotency

Migration idempotency shall operate through stable migration identities, authoritative restoration contracts and durable checkpoints.

A retry must distinguish:

| Destination state                                 | Required behaviour                      |
| ------------------------------------------------- | --------------------------------------- |
| Record absent                                     | Restore through authorised interface    |
| Identical record present under the same migration | Recognise verified completion           |
| Conflicting record present                        | Stop and reconcile                      |
| Outcome uncertain                                 | Query authoritative durable state       |
| Migration already completed                       | Return existing completion evidence     |
| Different migration owns destination              | Reject or require authorised resolution |

The application must not resolve conflicts through unconditional overwrite.

### 66\. Atomicity

The application shall distinguish three levels of atomicity.

| Level                        | Authoritative mechanism                    |
| ---------------------------- | ------------------------------------------ |
| Individual storage operation | Database transaction                       |
| Migration batch              | Supported database restoration transaction |
| Production activation        | Coordinated authority transition           |

A migration involving billions of records does not need to hold one database transaction open throughout its entire execution.

It must instead guarantee that partially restored state remains isolated until verification and activation succeed.

### 67\. Occupied destination protection

The existing `--into-occupied` option shall not remain an unrestricted record-mixing mechanism.

The following policies are proposed:

| Destination condition                        | Decision                                                 |
| -------------------------------------------- | -------------------------------------------------------- |
| Empty destination                            | Eligible after preflight                                 |
| Staging area owned by the same migration     | Eligible for verified resume                             |
| Completed identical migration                | Return existing evidence                                 |
| Destination contains unrelated Books         | Refuse ordinary migration                                |
| Destination contains conflicting identifiers | Refuse and reconcile                                     |
| Destination is active production storage     | Refuse ordinary restoration                              |
| Explicitly supported scoped import           | Delegate to authoritative application and Book contracts |

A storage migration is not a general-purpose database merge.

### 68\. Same-store protection

The application must refuse migration where the source and destination represent the same underlying storage authority.

The database adapter shall provide authoritative endpoint identity where possible.

String comparison alone is insufficient.

The application must also detect dangerous destination paths, such as a dump artifact targeting the source database file.

### 69\. Source preservation

The original source shall remain intact throughout migration.

Store Move must not:

* Delete source financial records.

* Rewrite original journal entries.

* Automatically remove source Books.

* Erase source documents.

* Remove source encryption keys.

* Silently destroy rollback evidence.

Source retirement shall be governed separately after successful migration.

### PART V — FINANCIAL INTEGRITY

### 70\. Ledger preservation

Store Move shall preserve the authoritative ledger state, including applicable:

| Ledger information         | Migration requirement |
| -------------------------- | --------------------- |
| Journal identities         | Preserve              |
| Journal lines              | Preserve              |
| Debit and credit values    | Preserve exactly      |
| Account identities         | Preserve              |
| Posting references         | Preserve              |
| Original transaction dates | Preserve              |
| Recording timestamps       | Preserve              |
| Hash-chain information     | Preserve              |
| Predecessor relationships  | Preserve              |
| Reversal relationships     | Preserve              |
| Idempotency evidence       | Preserve              |
| Closed financial periods   | Preserve              |
| Opening balances           | Preserve              |
| Financial dimensions       | Preserve              |
| Audit attribution          | Preserve              |

The application shall request authoritative ledger verification after restoration.

It must not create another implementation of the ledger.

### 71\. Exact monetary preservation

The existing test in `tests/move.rs` verifies preservation of:

```text
98765432109876543210.000000001
```

This test shall remain part of mandatory migration verification.

Store Move shall not:

* Convert monetary values into `f64`.

* Apply two-decimal rounding.

* Apply six-decimal rounding to historical storage values.

* Recalculate exchange rates.

* Recalculate tax.

* Recalculate depreciation.

* Change transaction currency.

* Reclassify account balances.

Where the destination cannot represent existing stored precision, migration must be refused or referred to an explicitly authorised conversion procedure.

### 72\. Historical integrity

Historical data shall be migrated as it was recorded.

For example, if an accounting policy changed after a transaction was originally posted, Store Move must not apply the new policy to that historical transaction.

The same requirement applies to historical tax rules, exchange rates, account classifications, costing methods and financial reporting policies.

### 73\. Closed-period preservation

Migration must preserve closed financial periods.

Moving a store shall not reopen an accounting period, create a new opening balance or trigger year-end closing.

The destination must enforce the same applicable financial restrictions after activation.

### 74\. Financial verification

Financial verification shall request authoritative evidence for:

* Journal completeness.

* Debit and credit integrity.

* Ledger hash-chain validity.

* Reversal relationships.

* Posting identity preservation.

* Account balance equivalence.

* Financial statement equivalence.

* Closed-period preservation.

* Exact monetary representation.

* Relevant accounting configuration.

Store Move shall compare the returned evidence and coordinate resolution of discrepancies.

The financial algorithms remain in Ledger Core, Ledger Services, Accounting and Reporting.

### 75\. Continuous reporting preservation

Following migration, authorised users shall retain access to financial statements and reports for any supported reporting time.

This includes historical and interim reports without requiring new period-closing operations.

For equivalent reporting parameters, policy versions and committed source state, source and destination financial views should produce equivalent results.

A storage migration must not create a new financial reporting history.

### 76\. No reposting

```mermaid
flowchart TD
    A[Existing committed journal] --> B[Authoritative storage extraction]
    B --> C[Storage migration]
    C --> D[Authoritative restoration]
    D --> E[Ledger verification]
    E --> F[Preserved journal history]
```

The incorrect approach would be to read existing transactions and submit them again through ordinary transaction-creation endpoints.

That could duplicate journal entries, tax calculations, invoices, notifications and other business operations.

Store Move shall restore existing state rather than replay historical economic events.

### PART VI — SECURITY, PRIVACY AND AUTHORITY

### 77\. Zero-trust migration

Migration is a privileged operation involving potentially complete financial histories.

The application shall enforce authoritative security decisions throughout the migration lifecycle.

| Security requirement | Application obligation                    |
| -------------------- | ----------------------------------------- |
| Authentication       | Verify operator and service identities    |
| Authorisation        | Request migration-specific permission     |
| RBAC                 | Consume verified role decisions           |
| ABAC                 | Consume verified contextual decisions     |
| MFA                  | Enforce required step-up authentication   |
| Least privilege      | Request only required storage access      |
| Encryption           | Use authoritative protection mechanisms   |
| Auditability         | Preserve attributable evidence            |
| Revocation           | Respect revoked or expired authority      |
| Isolation            | Protect unrelated Books and organisations |
| Data residency       | Enforce applicable transfer restrictions  |
| Quarantine           | Prevent activation of unverified state    |

A successful initial authentication does not authorise every later operation indefinitely.

### 78\. Migration authority separation

The security architecture shall support distinct permissions for:

| Permission           | Scope                                 |
| -------------------- | ------------------------------------- |
| Inspect source       | Read authorised metadata              |
| Create plan          | Prepare migration proposal            |
| Approve migration    | Authorise specified relocation        |
| Extract data         | Read authorised source information    |
| Restore data         | Write into authorised staging         |
| Verify migration     | Inspect migration evidence            |
| Activate destination | Change production storage authority   |
| Roll back            | Perform authorised reverse transition |
| Retire source        | Separately authorise retirement       |

These permissions are conceptual requirements. Their actual identifiers and policy evaluation belong to the authoritative security components.

### 79\. Credential protection

The existing application accepts `postgres:<dsn>` and records source and destination strings in receipts.

This creates a potential credential exposure risk when the DSN contains a password.

The expanded application shall prefer protected connection references.

Example proposed configuration:

```toml
[source]
connection_ref = "legacy-production"

[destination]
connection_ref = "replacement-production"

[security]
policy_ref = "authorised-storage-migration"
```

Actual credential resolution shall be performed by the appropriate protected provider.

Raw passwords shall not be printed in receipts, logs, error messages or migration progress output.

### 80\. Data protection

The migration application shall preserve applicable confidentiality requirements for:

* Financial records.

* Personal information.

* Employee information.

* Payroll information.

* Customer and supplier information.

* Government information.

* Security policies.

* Authentication-related records.

* Documents and attachments.

* Migration evidence.

Where credentials or keys are non-exportable, Store Move shall coordinate authorised re-provisioning rather than bypass the provider's protections.

### 81\. Migration threat model

| Threat                              | Required mitigation                          |
| ----------------------------------- | -------------------------------------------- |
| Unauthorised operator               | Authoritative identity and permission checks |
| Forged migration plan               | Plan integrity and approval verification     |
| Credential leakage                  | Protected references and redaction           |
| Destination substitution            | Verified endpoint identity                   |
| Source modification during transfer | Consistent snapshot or fencing               |
| Malicious artifact modification     | Authoritative integrity verification         |
| Partial restoration                 | Staging isolation                            |
| Cross-tenant information exposure   | Authoritative scope validation               |
| Duplicate restoration               | Stable migration identity and checkpoints    |
| Stale approval                      | Expiration and revocation checks             |
| Concurrent activation               | Authority fencing                            |
| Compromised destination             | Security readiness verification              |
| Unauthorised source destruction     | Separate retirement authority                |
| Rollback after new financial writes | Authoritative change reconciliation          |

### 82\. Privacy and sovereignty

Store Move shall support fully local migration without requiring external telemetry or managed cloud services.

The application must not silently transmit financial records to Vimbai-managed infrastructure.

External transfers shall require an explicitly authorised destination and applicable security policy.

### PART VII — OFFLINE, DISTRIBUTED AND FEDERATED OPERATION

### 83\. Offline migration

Users shall be able to migrate supported local installations without internet access.

Examples include:

| Scenario                           | Required capability                 |
| ---------------------------------- | ----------------------------------- |
| Replace an Android device          | Authorised local data transfer      |
| Replace a desktop computer         | Verified storage relocation         |
| Move a local SQLite database       | Supported consistent migration      |
| Use a memory card                  | Verified portable artifact exchange |
| Restore from external storage      | Authoritative recovery integration  |
| Operate an air-gapped installation | Fully disconnected migration        |

Store Move must not depend on remote services for capabilities that are supported locally.

### 84\. Removable storage

Migration artifacts may be transported using supported memory cards, USB drives or external hard drives.

The application shall handle storage removal, insufficient capacity, corrupted content, interrupted transfers and incompatible filesystems.

An incomplete artifact must never be presented as a verified migration package.

### 85\. Distributed migration

Distributed migration shall coordinate existing authority and replication mechanisms.

For example:

```text
Organisation deployment
├── Authoritative storage
├── Regional replica A
├── Regional replica B
├── Offline device C
└── Offline device D
```

Relocating the authoritative storage must not leave the replicas unaware of the authority transition.

Store Move shall coordinate the transition through the database, runtime, Offline Sync and federation contracts.

It shall not implement its own distributed consensus protocol.

### 86\. Pending offline operations

Before cutover, the application must determine whether outstanding offline changes exist.

Depending on authoritative policy, these may require:

* Synchronisation before migration.

* Preservation of pending operation identities.

* Deferred reconciliation.

* Authority revocation.

* Replica reconfiguration.

* Controlled re-enrolment.

Unreceived offline transactions cannot be assumed to have been migrated.

### 87\. Federation

Federated migration shall respect the independent authority of participating installations.

Store Move must not assume that administrative authority over one installation grants authority over every federation participant.

Cross-installation migration must preserve trust relationships, scope and applicable data transfer restrictions.

### PART VIII — DOCUMENTS AND MIGRATION ARTIFACTS

### 88\. Universal document preservation

Store Move shall accommodate the document families previously discussed across Vimbai's architecture.

| Document family        | Examples to preserve                                      |
| ---------------------- | --------------------------------------------------------- |
| Sales                  | Quotations, invoices, receipts, credit notes              |
| Procurement            | Requisitions, RFQs, purchase orders, goods received notes |
| Accounting             | Journals, vouchers, statements and ledgers                |
| Inventory              | Stock cards, transfer notes and valuation reports         |
| Human resources        | Employment records and contracts                          |
| Payroll                | Payslips and payroll registers                            |
| Legal                  | Agreements, contracts and legal evidence                  |
| Governance             | Resolutions, minutes and policies                         |
| Taxation               | Returns, assessments and supporting schedules             |
| Banking                | Bank statements and reconciliations                       |
| Treasury               | Cash positions, liquidity and funding reports             |
| Assets                 | Asset registers, maintenance and disposal records         |
| Budgeting              | Budgets, forecasts and variance reports                   |
| Manufacturing          | Production orders and material records                    |
| Transport              | Tickets, manifests, waybills and delivery evidence        |
| Insurance              | Policies and claims                                       |
| Actuarial              | Valuation reports and supporting schedules                |
| Audit                  | Working papers, findings and evidence                     |
| Risk and compliance    | Registers, assessments and compliance evidence            |
| Projects               | Project plans, expenditure and progress reports           |
| Government             | Public financial and administrative documents             |
| Community and NPO      | Contributions, donations and grant records                |
| Personal and household | Receipts and financial records                            |
| Administration         | Correspondence, forms and attachments                     |

Store Move shall not contain hardcoded definitions for these document families.

The authoritative document registry and domain contracts determine what must be preserved.

### 89\. Document integrity

Document migration shall preserve applicable:

* Original document identities.

* Content and attachments.

* Revision history.

* Templates and template references.

* Signatures and signature evidence.

* Authorisation history.

* Document relationships.

* Financial transaction references.

* Retention requirements.

* Legal holds.

* Classification and privacy restrictions.

Where documents are stored outside the primary database, migration must coordinate the authoritative content storage provider.

### 90\. Migration-specific documents

Store Move shall additionally produce its own operational documents.

| Document                | Purpose                                         |
| ----------------------- | ----------------------------------------------- |
| Migration request       | Records the requested operation                 |
| Source inventory        | Identifies information to be migrated           |
| Destination inventory   | Establishes destination state                   |
| Compatibility report    | Records supported and unsupported capabilities  |
| Migration plan          | Specifies authorised execution                  |
| Preflight report        | Records readiness conditions                    |
| Approval evidence       | Records authoritative permission                |
| Snapshot manifest       | Identifies consistent source state              |
| Transfer manifest       | Records transferred information                 |
| Checkpoint report       | Records durable migration progress              |
| Rehearsal report        | Records isolated migration results              |
| Verification report     | Records integrity and fidelity evidence         |
| Reconciliation report   | Records discrepancies and resolutions           |
| Cutover plan            | Specifies authority transition                  |
| Activation report       | Records production activation                   |
| Migration receipt       | Records final migration outcome                 |
| Rollback plan           | Specifies permitted reverse transition          |
| Rollback receipt        | Records rollback outcome                        |
| Recovery report         | Records interrupted-operation recovery          |
| Source retention report | Records preservation and retirement eligibility |

These are migration-specific semantic documents.

Generic document rendering, signatures, storage and retention shall be provided by the authoritative Documents platform where applicable.

### 91\. Migration artifact structure

A proposed logical artifact layout is:

```text
migration-artifacts/
└── <migration-id>/
    ├── manifest.json
    ├── plan.json
    ├── approval-reference.json
    │
    ├── discovery/
    │   ├── source-inventory.json
    │   └── destination-inventory.json
    │
    ├── compatibility/
    │   └── compatibility-report.json
    │
    ├── preflight/
    │   └── preflight-report.json
    │
    ├── snapshot/
    │   └── snapshot-reference.json
    │
    ├── transfer/
    │   ├── transfer-manifest.json
    │   └── protected-artifact-references/
    │
    ├── checkpoints/
    │
    ├── verification/
    │   ├── structural-report.json
    │   ├── financial-report.json
    │   ├── security-report.json
    │   └── document-report.json
    │
    ├── reconciliation/
    ├── cutover/
    ├── recovery/
    ├── rollback/
    ├── receipt.json
    ├── receipt.txt
    └── integrity-evidence.json
```

This layout defines migration evidence organisation, not a new universal storage or backup format.

### 92\. Portable formats

Store Move shall integrate the previously proposed portable formats where implemented.

| Format                   | Authoritative owner                   |
| ------------------------ | ------------------------------------- |
| .vbook                   | Books                                 |
| .vbooks                  | Books                                 |
| .vbackup                 | Authoritative backup infrastructure   |
| .vdelta                  | Authoritative change exchange         |
| .vdoc                    | Documents                             |
| .vtemplate               | Documents and template infrastructure |
| Existing JSON Lines dump | Database adapter                      |

Store Move must not invent competing implementations of these formats.

### 93\. Migration receipt

A proposed structured receipt shall contain:

```text
MigrationReceipt
├── receipt_version
├── migration_id
├── migration_mode
├── operator_reference
├── approval_reference
├── source_reference
├── destination_reference
├── scope_reference
├── plan_reference
├── source_snapshot_reference
├── started_at
├── completed_at
├── records_discovered
├── records_restored
├── records_verified
├── relationships_verified
├── content_verification_reference
├── financial_verification_reference
├── security_verification_reference
├── reconciliation_reference
├── verification_status
├── activation_status
├── source_preservation_status
├── recovery_status
├── final_outcome
└── integrity_evidence_reference
```

The existing `Receipt::faithful()` interface shall be strengthened so that an empty difference list alone is not sufficient to establish successful migration.

### PART IX — CUTOVER AND RECOVERY

### 94\. Controlled production cutover

```mermaid
flowchart TD
    A[Verified staging destination] --> B[Validate cutover approval]
    B --> C[Stop new source writes]
    C --> D[Resolve in-flight operations]
    D --> E[Capture final source position]
    E --> F[Transfer remaining changes]
    F --> G[Perform final verification]
    G --> H{All conditions satisfied?}
    H -->|No| I[Remain inactive and reconcile]
    H -->|Yes| J[Transition storage authority]
    J --> K[Activate destination host]
    K --> L[Verify operational readiness]
    L --> M[Protect original source]
    M --> N[Publish completion evidence]
```

The application must never activate a destination merely because a database connection can be established.

### 95\. Online migration

Where supported by authoritative components, online migration shall follow a baseline-and-catchup approach.

The source remains active during the initial consistent snapshot transfer. Subsequent changes are transferred using an authoritative ordered change mechanism.

A final write barrier shall then establish the precise cutover position.

Online migration cannot be advertised as supported until the underlying storage and replication guarantees are implemented and verified.

### 96\. Split-brain prevention

Two independent stores must not simultaneously assume unrestricted authority over the same financial history.

Store Move shall integrate authoritative fencing or equivalent exclusive transition mechanisms.

If the migration cannot establish which store is authoritative, both affected environments must be handled according to the applicable recovery policy rather than silently permitting conflicting writes.

### 97\. Rollback before activation

Before the destination accepts production writes, rollback may generally consist of abandoning or quarantining the staged destination and restoring source availability.

This remains subject to authoritative host, storage and security checks.

### 98\. Rollback after activation

After production writes occur on the destination, rollback becomes more complex.

Consider:

Original source

### 10,000

Journal entries

Verified destination

### 10,000

Journal entries

After activation

500 additional entries committed on the destination

### 10,500

Original source

10,000

Active destination

10,500

Illustrative example: the additional 500 entries must be preserved during any reverse transition.

Simply reconnecting users to the original source would leave the 500 additional committed entries unavailable.

Rollback shall therefore require a supported reverse migration or authoritative reconciliation.

### 99\. Failure handling

| Failure                          | Required behaviour                                                         |
| -------------------------------- | -------------------------------------------------------------------------- |
| Source unavailable               | Stop safely and retain migration evidence                                  |
| Destination unavailable          | Preserve confirmed checkpoints                                             |
| Network interruption             | Pause or resume under runtime policy                                       |
| Power failure                    | Recover from durable state                                                 |
| Storage exhausted                | Stop without false completion                                              |
| Invalid checkpoint               | Refuse unsafe continuation                                                 |
| Source snapshot expired          | Re-establish valid migration state                                         |
| Corrupted artifact               | Quarantine and verify                                                      |
| Financial mismatch               | Block activation                                                           |
| Security mismatch                | Block activation                                                           |
| Approval revoked                 | Suspend affected operations                                                |
| Destination activation uncertain | Reconcile actual authority state                                           |
| Receipt publication failure      | Report evidence publication failure without misrepresenting transfer state |
| Source retirement failure        | Preserve source and report incomplete retirement                           |

### 100\. Self-healing integration

Store Move shall use the shared runtime's supported recovery and supervision mechanisms.

Recoverable failures may be retried according to authoritative policy.

The application must not automatically repair financial history, overwrite conflicting records or bypass security requirements to make a migration succeed.

### PART X — CONFIGURATION AND INTERFACES

### 101\. Proposed CLI

The existing command remains:

```bash
vimbai-store-move <from> <to> [options]
```

The expanded interface may additionally support:

```bash
vimbai-store-move inspect --source <reference>

vimbai-store-move plan --config migration.toml

vimbai-store-move rehearse --plan <plan-id>

vimbai-store-move execute --plan <plan-id>

vimbai-store-move status --migration <migration-id>

vimbai-store-move resume --migration <migration-id>

vimbai-store-move verify --migration <migration-id>

vimbai-store-move activate --migration <migration-id>

vimbai-store-move rollback --migration <migration-id>

vimbai-store-move report --migration <migration-id>
```

These commands are proposed, not currently implemented.

### 102\. Exit status contract

| Exit code | Proposed meaning                           |
| --------- | ------------------------------------------ |
| 0         | Requested operation completed successfully |
| 1         | Execution or verification failure          |
| 2         | Invalid invocation or configuration        |
| 3         | Authorisation refused                      |
| 4         | Compatibility or preflight failure         |
| 5         | Migration interrupted and recoverable      |
| 6         | Reconciliation required                    |
| 7         | Activation refused                         |
| 8         | Operation outcome uncertain                |
| 9         | Required evidence publication failed       |

Existing exit-code behaviour shall be preserved where compatible. Changes affecting existing automation must be versioned and documented.

### 103\. Example migration configuration

```toml
version = 1

[migration]
mode = "offline"
scope_ref = "authorised-installation-scope"
activation = "separate-approval"

[source]
connection_ref = "existing-store"
access_mode = "read-only"

[destination]
connection_ref = "replacement-store"
staging_required = true

[runtime]
policy_ref = "storage-migration"

[security]
policy_ref = "migration-security"
approval_required = true

[verification]
structural = true
financial = true
security = true
documents = true

[recovery]
checkpointing = true
resume_allowed = true

[retention]
policy_ref = "source-retention"

[evidence]
destination_ref = "protected-migration-evidence"
```

Configuration values shall be validated against authoritative policy.

A configuration file cannot disable mandatory integrity or security requirements.

### 104\. Configuration directory

```text
configuration/
├── README.md
├── defaults.toml
├── migration.example.toml
│
├── strategies/
│   ├── offline.toml
│   ├── snapshot.toml
│   ├── online.example.toml
│   └── recovery.toml
│
├── environments/
│   ├── development.toml
│   ├── testing.toml
│   └── production.toml
│
└── examples/
    ├── file-to-sqlite.toml
    ├── sqlite-to-sqlite.toml
    ├── sqlite-to-postgres.toml
    ├── postgres-to-postgres.toml
    └── neo4j-to-postgres.toml
```

### 105\. Policies directory

```text
policies/
├── README.md
├── migration-policy-reference.toml
├── authorisation-policy-reference.toml
├── resource-policy-reference.toml
├── verification-policy-reference.toml
├── retention-policy-reference.toml
├── recovery-policy-reference.toml
└── data-transfer-policy-reference.toml
```

These files shall reference or configure authoritative policies.

They must not establish independent security or runtime policy engines.

### 106\. Deployment directory

```text
deployment/
├── README.md
│
├── local/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── self-hosted/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── enterprise/
│   ├── configuration.example.toml
│   └── deployment.md
│
├── air-gapped/
│   ├── configuration.example.toml
│   └── deployment.md
│
└── distributed/
    ├── configuration.example.toml
    └── deployment.md
```

Deployment configurations shall describe infrastructure conditions, not hardcoded business or industry behaviour.

### PART XI — COMPREHENSIVE DOCUMENTATION

### 107\. Master documents

```text
AGENTS.md
README.md
CHANGELOG.md
STORE-MOVE-DESIGN.md
STORE-MOVE-CONTRACT.md
```

| Document               | Responsibility                                 |
| ---------------------- | ---------------------------------------------- |
| AGENTS.md              | Component-specific engineering requirements    |
| README.md              | Installation, usage and supported capabilities |
| CHANGELOG.md           | Version and compatibility changes              |
| STORE-MOVE-DESIGN.md   | Complete migration architecture                |
| STORE-MOVE-CONTRACT.md | Normative application guarantees               |

The component's `AGENTS.md` must not weaken the repository-wide engineering constitution.

### 108\. Normative contracts

```text
contracts/
├── MIGRATION-CONTRACT.md
├── ENDPOINT-CONTRACT.md
├── DISCOVERY-CONTRACT.md
├── CAPABILITY-CONTRACT.md
├── COMPATIBILITY-CONTRACT.md
├── SCOPE-CONTRACT.md
├── PLANNING-CONTRACT.md
├── AUTHORISATION-CONTRACT.md
├── PREFLIGHT-CONTRACT.md
├── SESSION-CONTRACT.md
├── SNAPSHOT-BINDING-CONTRACT.md
├── EXTRACTION-BINDING-CONTRACT.md
├── TRANSFER-CONTRACT.md
├── STAGING-CONTRACT.md
├── RESTORATION-BINDING-CONTRACT.md
├── CHECKPOINT-CONTRACT.md
├── INCREMENTAL-BINDING-CONTRACT.md
├── VERIFICATION-CONTRACT.md
├── RECONCILIATION-CONTRACT.md
├── REHEARSAL-CONTRACT.md
├── CUTOVER-CONTRACT.md
├── ACTIVATION-CONTRACT.md
├── ROLLBACK-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── SOURCE-RETENTION-CONTRACT.md
├── ARTIFACT-CONTRACT.md
├── RECEIPT-CONTRACT.md
├── EVIDENCE-CONTRACT.md
├── SECURITY-BINDING-CONTRACT.md
├── TENANCY-BINDING-CONTRACT.md
├── BOOKS-BINDING-CONTRACT.md
├── DOCUMENTS-BINDING-CONTRACT.md
├── LEDGER-BINDING-CONTRACT.md
├── RUNTIME-BINDING-CONTRACT.md
├── OFFLINE-BINDING-CONTRACT.md
├── FEDERATION-BINDING-CONTRACT.md
├── HOSTING-BINDING-CONTRACT.md
├── RESOURCE-CONTRACT.md
├── CLI-CONTRACT.md
└── DIAGNOSTICS-CONTRACT.md
```

Contracts shall define Store Move's obligations at each boundary without reproducing the complete authoritative contracts of other crates.

### 109\. Machine-readable specifications

```text
specifications/
├── configuration/
│   └── migration-configuration.schema.json
│
├── endpoints/
│   └── endpoint-reference.schema.json
│
├── discovery/
│   └── inventory-report.schema.json
│
├── planning/
│   ├── migration-plan.schema.json
│   └── compatibility-report.schema.json
│
├── lifecycle/
│   ├── migration-state.schema.json
│   └── migration-outcome.schema.json
│
├── preflight/
│   └── preflight-report.schema.json
│
├── checkpoints/
│   └── migration-checkpoint.schema.json
│
├── verification/
│   ├── verification-report.schema.json
│   └── reconciliation-report.schema.json
│
├── cutover/
│   ├── cutover-plan.schema.json
│   └── activation-report.schema.json
│
├── recovery/
│   ├── recovery-report.schema.json
│   └── rollback-report.schema.json
│
├── artifacts/
│   └── migration-manifest.schema.json
│
├── receipts/
│   └── migration-receipt.schema.json
│
└── evidence/
    └── evidence-manifest.schema.json
```

Existing database, ledger, wire, Book and document schemas shall be referenced rather than redefined.

### 110\. Detailed documentation architecture

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── ARCHITECTURE.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── IMPLEMENTATION_PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
│
├── architecture/
│   ├── APPLICATION_COMPOSITION.md
│   ├── MIGRATION_LIFECYCLE.md
│   ├── TRUST_BOUNDARIES.md
│   ├── SOURCE_CONSISTENCY.md
│   ├── DESTINATION_ISOLATION.md
│   ├── STREAMING_ARCHITECTURE.md
│   ├── CHECKPOINT_ARCHITECTURE.md
│   ├── CUTOVER_ARCHITECTURE.md
│   ├── RECOVERY_ARCHITECTURE.md
│   └── FAILURE_ISOLATION.md
│
├── strategies/
│   ├── OFFLINE_MIGRATION.md
│   ├── SNAPSHOT_MIGRATION.md
│   ├── ONLINE_MIGRATION.md
│   ├── INCREMENTAL_MIGRATION.md
│   ├── CROSS_BACKEND_MIGRATION.md
│   ├── SCOPED_MIGRATION.md
│   ├── REHEARSAL.md
│   └── RECOVERY_MIGRATION.md
│
├── backends/
│   ├── FILE_BACKEND.md
│   ├── SQLITE_BACKEND.md
│   ├── POSTGRES_BACKEND.md
│   ├── NEO4J_LEGACY_SOURCE.md
│   └── BACKEND_COMPATIBILITY.md
│
├── integration/
│   ├── COMMON_INTEGRATION.md
│   ├── RUNTIME_INTEGRATION.md
│   ├── DATABASE_INTEGRATION.md
│   ├── WIRE_INTEGRATION.md
│   ├── GATEWAY_INTEGRATION.md
│   ├── APPLICATION_INTEGRATION.md
│   ├── LEDGER_CORE_BOUNDARY.md
│   ├── LEDGER_SERVICES_INTEGRATION.md
│   ├── ACCOUNTING_INTEGRATION.md
│   ├── REPORTING_INTEGRATION.md
│   ├── SECURITY_INTEGRATION.md
│   ├── IDENTITY_INTEGRATION.md
│   ├── ACCESS_CONTROL_INTEGRATION.md
│   ├── TENANCY_INTEGRATION.md
│   ├── BOOKS_INTEGRATION.md
│   ├── DOCUMENTS_INTEGRATION.md
│   ├── OFFLINE_SYNC_INTEGRATION.md
│   ├── FEDERATION_INTEGRATION.md
│   ├── EVENTS_INTEGRATION.md
│   ├── CACHE_INTEGRATION.md
│   ├── ADMIN_INTEGRATION.md
│   ├── AUDIT_INTEGRATION.md
│   ├── COMPLIANCE_INTEGRATION.md
│   ├── LOCAL_RUNTIME_INTEGRATION.md
│   ├── API_SERVER_INTEGRATION.md
│   ├── WORKER_INTEGRATION.md
│   └── SYNC_SERVER_INTEGRATION.md
│
├── financial/
│   ├── LEDGER_PRESERVATION.md
│   ├── EXACT_MONETARY_PRESERVATION.md
│   ├── JOURNAL_IDENTITY.md
│   ├── HISTORICAL_INTEGRITY.md
│   ├── CLOSED_PERIOD_PRESERVATION.md
│   ├── FINANCIAL_VIEW_EQUIVALENCE.md
│   └── NO_REPOSTING.md
│
├── security/
│   ├── THREAT_MODEL.md
│   ├── OPERATOR_AUTHORISATION.md
│   ├── MIGRATION_APPROVALS.md
│   ├── CREDENTIAL_PROTECTION.md
│   ├── ARTIFACT_PROTECTION.md
│   ├── TRANSPORT_SECURITY.md
│   ├── DATA_RESIDENCY.md
│   ├── PRIVACY.md
│   ├── TENANT_ISOLATION.md
│   ├── AUTHORITY_FENCING.md
│   └── DIAGNOSTIC_REDACTION.md
│
├── operations/
│   ├── INSTALLATION.md
│   ├── CONFIGURATION.md
│   ├── CLI_USAGE.md
│   ├── SOURCE_DISCOVERY.md
│   ├── DESTINATION_PREPARATION.md
│   ├── PREFLIGHT.md
│   ├── MIGRATION_EXECUTION.md
│   ├── MIGRATION_PROGRESS.md
│   ├── MIGRATION_RESUMPTION.md
│   ├── VERIFICATION.md
│   ├── RECONCILIATION.md
│   ├── CUTOVER.md
│   ├── ROLLBACK.md
│   ├── SOURCE_RETENTION.md
│   ├── REMOVABLE_STORAGE.md
│   ├── AIR_GAPPED_OPERATION.md
│   ├── LARGE_SCALE_MIGRATION.md
│   └── TROUBLESHOOTING.md
│
├── compatibility/
│   ├── EXISTING_CLI.md
│   ├── EXISTING_STORE_INTERFACE.md
│   ├── EXISTING_DUMP_FORMAT.md
│   ├── EXISTING_RECEIPTS.md
│   ├── EXISTING_EXIT_CODES.md
│   ├── VERSION_COMPATIBILITY.md
│   └── LEGACY_NEO4J_MIGRATION.md
│
├── verification/
│   ├── TEST_STRATEGY.md
│   ├── BACKEND_CONFORMANCE.md
│   ├── STRUCTURAL_VERIFICATION.md
│   ├── FINANCIAL_VERIFICATION.md
│   ├── SECURITY_VERIFICATION.md
│   ├── DOCUMENT_VERIFICATION.md
│   ├── CRASH_RECOVERY_VERIFICATION.md
│   ├── CUTOVER_VERIFICATION.md
│   ├── ROLLBACK_VERIFICATION.md
│   ├── RESOURCE_VERIFICATION.md
│   └── RELEASE_ACCEPTANCE.md
│
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── EXISTING_FILE_MAPPING.md
│   ├── DEPENDENCY_RECONCILIATION.md
│   ├── ADR_RECONCILIATION.md
│   ├── IMPLEMENTATION_EVIDENCE.md
│   └── VERIFICATION_EVIDENCE.md
│
└── components/
    ├── foundation/
    ├── cli/
    ├── configuration/
    ├── bootstrap/
    ├── endpoints/
    ├── discovery/
    ├── capabilities/
    ├── compatibility/
    ├── scope/
    ├── planning/
    ├── authorisation/
    ├── preflight/
    ├── sessions/
    ├── strategies/
    ├── snapshot_binding/
    ├── extraction_binding/
    ├── transfer/
    ├── staging/
    ├── restoration_binding/
    ├── checkpointing/
    ├── incremental_binding/
    ├── verification/
    ├── reconciliation/
    ├── rehearsal/
    ├── cutover/
    ├── rollback/
    ├── recovery/
    ├── source_retention/
    ├── artifacts/
    ├── receipts/
    ├── evidence/
    ├── security_binding/
    ├── identity_binding/
    ├── tenancy_binding/
    ├── books_binding/
    ├── documents_binding/
    ├── ledger_binding/
    ├── application_binding/
    ├── runtime_binding/
    ├── offline_binding/
    ├── federation_binding/
    ├── hosting_binding/
    ├── events_binding/
    ├── integrations_binding/
    ├── resources/
    ├── progress/
    ├── diagnostics/
    ├── errors/
    └── legacy/
```

The `docs/components/` hierarchy shall mirror substantive source modules and nested directories.

### 111\. Operational runbooks

```text
runbooks/
├── FILE_TO_SQLITE.md
├── SQLITE_TO_SQLITE.md
├── SQLITE_TO_POSTGRES.md
├── POSTGRES_TO_POSTGRES.md
├── NEO4J_TO_POSTGRES.md
├── OFFLINE_DEVICE_REPLACEMENT.md
├── SELF_HOSTED_RELOCATION.md
├── AIR_GAPPED_MIGRATION.md
├── MIGRATION_REHEARSAL.md
├── INTERRUPTED_TRANSFER.md
├── STORAGE_EXHAUSTION.md
├── FAILED_VERIFICATION.md
├── UNCERTAIN_ACTIVATION.md
├── PRE_ACTIVATION_ROLLBACK.md
├── POST_ACTIVATION_ROLLBACK.md
└── SOURCE_RETIREMENT.md
```

Runbooks shall provide operational procedures using verified supported interfaces.

### 112\. Per-file documentation requirements

Every substantive source file shall have an associated design contract.

| Section           | Required information                          |
| ----------------- | --------------------------------------------- |
| Purpose           | Why the file exists                           |
| Status            | Proposed, implemented, verified or deprecated |
| Ownership         | Authoritative responsibility                  |
| Scope             | Included responsibilities                     |
| Non-scope         | Responsibilities belonging elsewhere          |
| Dependencies      | Permitted dependencies                        |
| Consumers         | Expected callers                              |
| Interfaces        | Public and internal contracts                 |
| Inputs            | Accepted information                          |
| Outputs           | Produced information                          |
| Preconditions     | Required initial conditions                   |
| Postconditions    | Required resulting conditions                 |
| Invariants        | Conditions that remain true                   |
| State             | Lifecycle and ownership                       |
| Algorithms        | Applicable migration coordination algorithms  |
| Persistence       | Authoritative storage interactions            |
| Atomicity         | Transaction and activation boundaries         |
| Concurrency       | Ordering and execution requirements           |
| Idempotency       | Duplicate-operation behaviour                 |
| Determinism       | Reproducibility requirements                  |
| Security          | Trust and authorisation                       |
| Privacy           | Sensitive information handling                |
| Offline operation | Disconnected behaviour                        |
| Scalability       | Resource and workload considerations          |
| Failure handling  | Expected failure modes                        |
| Recovery          | Safe continuation procedures                  |
| Compatibility     | Existing interface preservation               |
| Observability     | Operational evidence                          |
| Testing           | Required verification                         |
| Acceptance        | Completion requirements                       |
| Freeze criteria   | Conditions for stability                      |
| Traceability      | Related requirements and contracts            |

Inapplicable sections shall be identified explicitly rather than filled with invented requirements.

### PART XII — TESTING AND VERIFICATION

### 113\. Expanded test architecture

```text
tests/
├── move.rs
├── cutover.rs
│
├── support/
│   ├── mod.rs
│   ├── temporary_store.rs
│   ├── migration_fixture.rs
│   ├── backend_matrix.rs
│   ├── failure_injection.rs
│   └── assertions.rs
│
├── cli/
│   ├── arguments.rs
│   ├── missing_values.rs
│   ├── unknown_options.rs
│   ├── exit_status.rs
│   └── legacy_compatibility.rs
│
├── endpoints/
│   ├── unknown_backend.rs
│   ├── memory_backend.rs
│   ├── same_store.rs
│   ├── equivalent_paths.rs
│   └── frozen_destination.rs
│
├── planning/
│   ├── source_inventory.rs
│   ├── destination_inventory.rs
│   ├── stale_plan.rs
│   ├── capability_mismatch.rs
│   └── schema_mismatch.rs
│
├── security/
│   ├── unauthorised_operator.rs
│   ├── revoked_approval.rs
│   ├── expired_authority.rs
│   ├── credential_redaction.rs
│   ├── tenant_isolation.rs
│   ├── artifact_protection.rs
│   └── destination_substitution.rs
│
├── backends/
│   ├── file_to_file.rs
│   ├── file_to_sqlite.rs
│   ├── sqlite_to_sqlite.rs
│   ├── sqlite_to_postgres.rs
│   ├── postgres_to_postgres.rs
│   └── neo4j_to_postgres.rs
│
├── consistency/
│   ├── consistent_snapshot.rs
│   ├── source_changes.rs
│   ├── record_completeness.rs
│   ├── relationship_completeness.rs
│   └── unknown_record_kind.rs
│
├── transfer/
│   ├── streaming.rs
│   ├── bounded_memory.rs
│   ├── backpressure.rs
│   ├── interruption.rs
│   └── durable_acknowledgement.rs
│
├── checkpoints/
│   ├── durable_checkpoint.rs
│   ├── resume.rs
│   ├── duplicate_batch.rs
│   ├── invalid_checkpoint.rs
│   └── uncertain_write.rs
│
├── financial/
│   ├── exact_money.rs
│   ├── journal_preservation.rs
│   ├── hash_chain_evidence.rs
│   ├── reversal_preservation.rs
│   ├── closed_period_preservation.rs
│   ├── financial_view_equivalence.rs
│   └── no_duplicate_posting.rs
│
├── documents/
│   ├── attachment_preservation.rs
│   ├── revision_preservation.rs
│   ├── signature_preservation.rs
│   ├── legal_hold_preservation.rs
│   └── missing_content.rs
│
├── rehearsal/
│   ├── isolated_destination.rs
│   ├── production_activation_refusal.rs
│   └── rehearsal_receipt.rs
│
├── cutover/
│   ├── occupied_destination.rs
│   ├── staging_isolation.rs
│   ├── source_fencing.rs
│   ├── final_verification.rs
│   ├── concurrent_activation.rs
│   └── destination_readiness.rs
│
├── rollback/
│   ├── before_activation.rs
│   ├── after_activation.rs
│   └── new_transactions_preserved.rs
│
├── recovery/
│   ├── process_crash.rs
│   ├── power_failure.rs
│   ├── network_interruption.rs
│   ├── storage_exhaustion.rs
│   ├── interrupted_cutover.rs
│   └── repeated_recovery.rs
│
├── artifacts/
│   ├── incomplete_artifact.rs
│   ├── corrupted_artifact.rs
│   ├── manifest_verification.rs
│   └── protected_publication.rs
│
├── receipts/
│   ├── receipt_integrity.rs
│   ├── receipt_redaction.rs
│   ├── receipt_publication_failure.rs
│   └── verification_activation_distinction.rs
│
├── offline/
│   ├── disconnected_migration.rs
│   ├── removable_storage.rs
│   ├── pending_changes.rs
│   └── replica_transition.rs
│
└── architecture/
    ├── dependency_boundaries.rs
    ├── no_duplicate_runtime.rs
    ├── no_duplicate_database.rs
    ├── no_duplicate_ledger.rs
    └── no_duplicate_security.rs
```

The existing tests must be retained or strengthened.

Nested test files must be connected to actual Cargo test targets. Their existence alone does not constitute verification.

### 114\. Benchmarks

```text
benches/
├── migration_planning.rs
├── source_discovery.rs
├── capability_comparison.rs
├── streaming_coordination.rs
├── checkpoint_overhead.rs
├── resume_overhead.rs
├── verification_coordination.rs
├── migration_throughput.rs
├── memory_footprint.rs
├── large_installation.rs
├── cutover_coordination.rs
└── evidence_publication.rs
```

Benchmarks shall measure migration coordination overhead and end-to-end behaviour.

Database engine, ledger and runtime algorithm benchmarks remain in their respective crates.

### 115\. Verification fixtures

```text
fixtures/
├── configurations/
├── legacy_stores/
├── synthetic_books/
├── synthetic_organisations/
├── synthetic_documents/
├── exact_money/
├── journal_histories/
├── closed_periods/
├── record_relationships/
├── incompatible_stores/
├── occupied_destinations/
├── migration_plans/
├── checkpoints/
├── corrupted_artifacts/
├── recovery_cases/
├── security_cases/
└── expected_receipts/
```

Fixtures shall contain synthetic or appropriately sanitised information.

Actual production credentials and confidential user financial records shall never be committed as test fixtures.

### 116\. Acceptance scenarios

| Scenario                                              | Required result                                                      |
| ----------------------------------------------------- | -------------------------------------------------------------------- |
| Migrate JSON file to supported SQLite                 | Faithful state preserved                                             |
| Migrate SQLite to supported PostgreSQL                | Faithful state preserved                                             |
| Migrate legacy Neo4j                                  | Supported extraction and verification                                |
| Select Neo4j as destination                           | Refused                                                              |
| Select memory backend                                 | Refused                                                              |
| Select same source and destination                    | Refused                                                              |
| Destination already occupied                          | Refused unless verified supported continuation                       |
| Source changes after planning                         | Plan revalidated or invalidated                                      |
| Destination lacks required capability                 | Refused                                                              |
| Migration omits a record kind                         | Verification fails                                                   |
| Migration omits a relationship                        | Verification fails                                                   |
| Historical amount exceeds normal display precision    | Exact stored value preserved                                         |
| Journal hash-chain mismatch                           | Activation blocked                                                   |
| Closed period migrated                                | Closure preserved                                                    |
| Document attachment missing                           | Verification fails                                                   |
| Migration interrupted                                 | Recoverable state preserved                                          |
| Retry previously completed batch                      | No duplicate records                                                 |
| Power fails during restoration                        | Destination remains isolated                                         |
| Migration receipt contains DSN password               | Test fails                                                           |
| Approval expires                                      | Affected operation suspended                                         |
| Source and destination activated concurrently         | Authority conflict prevented or contained                            |
| Rehearsal targets production                          | Refused                                                              |
| Destination contains new transactions before rollback | New history preserved                                                |
| Backup or artifact corrupted                          | Refused or quarantined                                               |
| External provider unavailable                         | Explicit degraded or deferred outcome                                |
| Migration succeeds without internet                   | Supported offline migration verified                                 |
| Add new domain record kind                            | Authoritative registry includes it without Store Move business logic |
| Add new backend                                       | Published database capability contract determines eligibility        |
| Receipt publication fails                             | Actual transfer state reported accurately                            |
| Mandatory backend tests unavailable                   | Release verification cannot falsely pass                             |

### PART XIII — NORMATIVE INVARIANTS

### 117\. Store Move invariants

| ID     | Binding requirement                                              |
| ------ | ---------------------------------------------------------------- |
| SM-001 | All authored Rust shall forbid unsafe code                       |
| SM-002 | Existing package and executable identity shall be preserved      |
| SM-003 | No duplicate database engine                                     |
| SM-004 | No duplicate ledger implementation                               |
| SM-005 | No duplicate accounting implementation                           |
| SM-006 | No duplicate execution runtime                                   |
| SM-007 | No duplicate security policy engine                              |
| SM-008 | No duplicate synchronisation engine                              |
| SM-009 | No independent generic document format                           |
| SM-010 | No unrestricted migration bypass                                 |
| SM-011 | Every migration shall have a stable identity                     |
| SM-012 | Every migration shall have an authorised scope                   |
| SM-013 | Source and destination identities shall be verified              |
| SM-014 | Same-store migration shall be refused                            |
| SM-015 | Unsupported destination capabilities shall cause refusal         |
| SM-016 | Neo4j shall remain a legacy extraction source                    |
| SM-017 | In-memory stores shall not be ordinary migration endpoints       |
| SM-018 | Occupied destinations shall be protected                         |
| SM-019 | Source state shall be consistently identified                    |
| SM-020 | Migration plans shall bind applicable source state               |
| SM-021 | Stale plans shall not authorise changed conditions               |
| SM-022 | Partial destinations shall remain isolated                       |
| SM-023 | Original financial history shall remain intact                   |
| SM-024 | Historical monetary precision shall be preserved                 |
| SM-025 | Existing financial operations shall not be reposted              |
| SM-026 | Journal identities shall be preserved                            |
| SM-027 | Historical relationships shall be preserved                      |
| SM-028 | Closed financial periods shall remain closed                     |
| SM-029 | Reversal relationships shall be preserved                        |
| SM-030 | Idempotency evidence shall be preserved                          |
| SM-031 | Required document content shall be accounted for                 |
| SM-032 | Organisation and Book ownership shall remain authoritative       |
| SM-033 | Migration shall not grant additional financial authority         |
| SM-034 | Credentials shall not appear in ordinary receipts                |
| SM-035 | Migration artifacts shall be appropriately protected             |
| SM-036 | Checkpoints shall represent durable progress                     |
| SM-037 | Retrying shall not duplicate committed records                   |
| SM-038 | Uncertain outcomes shall require reconciliation                  |
| SM-039 | Incomplete migration shall not report successful completion      |
| SM-040 | Verification shall precede production activation                 |
| SM-041 | Activation shall require appropriate authority                   |
| SM-042 | Source fencing shall precede final authority transition          |
| SM-043 | Conflicting storage authority shall be prevented or contained    |
| SM-044 | Rollback shall preserve newly committed history                  |
| SM-045 | Source retirement shall be separately authorised                 |
| SM-046 | Store Move shall not automatically delete source data            |
| SM-047 | No arbitrary hardcoded business-volume ceiling                   |
| SM-048 | Physical resource exhaustion shall be handled explicitly         |
| SM-049 | Runtime resource governance shall remain authoritative           |
| SM-050 | Supported local migration shall not require cloud access         |
| SM-051 | Unauthorised external transfer shall be prohibited               |
| SM-052 | Migration shall not replay ordinary business side effects        |
| SM-053 | Rehearsals shall remain isolated from production activation      |
| SM-054 | Receipts shall distinguish verification from activation          |
| SM-055 | Migration evidence shall remain attributable                     |
| SM-056 | New domains shall use authoritative record registries            |
| SM-057 | Mandatory verification shall not pass through skipped tests      |
| SM-058 | Proposed capabilities shall not be represented as implemented    |
| SM-059 | Compatibility changes shall be explicitly documented             |
| SM-060 | Financial correctness shall take precedence over migration speed |

### PART XIV — EXISTING IMPLEMENTATION MIGRATION

### 118\. Existing file mapping

| Existing implementation                    | Proposed destination                                    |
| ------------------------------------------ | ------------------------------------------------------- |
| Store                                      | endpoints/ and legacy/store.rs                          |
| Store::open()                              | endpoints/resolution.rs                                 |
| Store::graph()                             | endpoints/connection_binding.rs                         |
| move_all()                                 | Validated transfer coordinator and compatibility facade |
| Cutover                                    | planning/plan.rs and legacy report                      |
| cutover()                                  | planning/ and preflight/                                |
| refuse_a_frozen_destination()              | endpoints/validation.rs                                 |
| refuse_a_destination_that_cannot_hold_it() | capabilities/comparison.rs                              |
| Receipt                                    | receipts/receipt.rs                                     |
| Receipt::faithful()                        | Authoritative verification result integration           |
| Receipt::to_text()                         | receipts/formats/human_readable.rs                      |
| Receipt::write()                           | receipts/publication.rs                                 |
| move_guarded()                             | Validated migration execution facade                    |
| now()                                      | Authoritative Common clock integration                  |
| Asked                                      | cli/arguments.rs                                        |
| asked()                                    | cli/parser.rs                                           |
| USAGE                                      | cli/help.rs                                             |
| main()                                     | CLI dispatch and bootstrap                              |
| tests/move.rs                              | Preserve existing tests                                 |
| tests/cutover.rs                           | Preserve and strengthen existing tests                  |

The migration shall preserve the existing application's useful behaviour while removing unsafe bypasses.

### 119\. Implementation sequence

| Phase | Required work                                                   |
| ----- | --------------------------------------------------------------- |
| 1     | Complete repository discovery and applicable ADR reconciliation |
| 2     | Reconcile database and shared runtime design contracts          |
| 3     | Identify all existing Store Move consumers                      |
| 4     | Preserve and execute existing tests                             |
| 5     | Establish responsibility boundaries                             |
| 6     | Extract CLI parsing and validation                              |
| 7     | Introduce typed configuration                                   |
| 8     | Introduce protected endpoint references                         |
| 9     | Implement endpoint identity validation                          |
| 10    | Establish one mandatory guarded execution path                  |
| 11    | Strengthen occupied destination protection                      |
| 12    | Introduce migration identities and lifecycle                    |
| 13    | Integrate authoritative capability discovery                    |
| 14    | Introduce consistent source-state planning                      |
| 15    | Implement preflight coordination                                |
| 16    | Integrate authoritative operator authorisation                  |
| 17    | Establish isolated staging                                      |
| 18    | Integrate consistent snapshots                                  |
| 19    | Integrate streaming extraction                                  |
| 20    | Integrate streaming restoration                                 |
| 21    | Introduce durable migration checkpoints                         |
| 22    | Integrate shared runtime workload governance                    |
| 23    | Implement interruption and resume coordination                  |
| 24    | Strengthen structural verification                              |
| 25    | Integrate authoritative ledger verification                     |
| 26    | Integrate Book and document preservation                        |
| 27    | Integrate security and tenancy verification                     |
| 28    | Implement protected migration evidence                          |
| 29    | Strengthen rehearsal isolation                                  |
| 30    | Introduce controlled production cutover                         |
| 31    | Integrate source authority fencing                              |
| 32    | Implement rollback coordination                                 |
| 33    | Implement uncertain-outcome recovery                            |
| 34    | Integrate source retention policy                               |
| 35    | Integrate supported offline migration                           |
| 36    | Integrate supported incremental migration                       |
| 37    | Integrate distributed and federated transitions                 |
| 38    | Complete backend compatibility verification                     |
| 39    | Complete security and financial acceptance testing              |
| 40    | Complete scalability and resource benchmarks                    |
| 41    | Complete per-component documentation                            |
| 42    | Conduct D4 design readiness assessment                          |

Implementation shall proceed dependency-first.

Missing authoritative interfaces must be identified as blockers. Store Move shall not implement fabricated substitutes.

### PART XV — PRODUCTION READINESS

### 120\. D4 design acceptance gates

### D4 readiness checklist

0/20

### 0%

Complete repository discovery and ADR reconciliation

Existing source files and consumers fully mapped

Database adapter boundary reconciled

Shared runtime boundary reconciled

Ledger and accounting boundaries reconciled

Authoritative security interfaces reconciled

Migration lifecycle and invariants specified

Consistent snapshot contract established

Streaming and checkpoint contracts established

Destination isolation contract established

Exact monetary preservation specified

Financial verification contract established

Document and Book preservation specified

Cutover and authority fencing specified

Rollback and recovery specified

Offline and distributed boundaries reconciled

Machine-readable specifications validated

Every substantive source component documented

Acceptance tests traceable to requirements

No unresolved critical architectural contradictions

Manual assessment checklist. Checking a requirement does not independently certify its completion.

D4 design readiness shall not be confused with production implementation readiness.

### 121\. Production acceptance

| Area                  | Required evidence                               |
| --------------------- | ----------------------------------------------- |
| Build                 | Successful supported-platform builds            |
| Safety                | Safe Rust requirements satisfied                |
| Architecture          | Dependency boundaries verified                  |
| Migration fidelity    | Source and destination equivalence demonstrated |
| Financial correctness | Authoritative financial verification passed     |
| Security              | Authentication and authorisation verified       |
| Privacy               | No unauthorised information disclosure          |
| Isolation             | Staging and tenant isolation verified           |
| Concurrency           | Correct simultaneous-operation behaviour        |
| Durability            | Verified checkpoints and restored state         |
| Recovery              | Interrupted migration safely recoverable        |
| Cutover               | Exclusive authority transition demonstrated     |
| Rollback              | Existing and newly committed history preserved  |
| Offline operation     | Supported disconnected workflows verified       |
| Scalability           | Bounded resource usage demonstrated             |
| Compatibility         | Supported backend combinations verified         |
| Documents             | Required content and evidence preserved         |
| Auditability          | Migration receipts independently verifiable     |
| Verification          | Mandatory tests actually executed and passed    |

### 122\. Architectural freeze criteria

The architecture shall not be frozen until every critical responsibility has an authoritative owner, all relevant existing interfaces have a migration path, the database and runtime dependencies are reconciled, and no unresolved financial or security contradictions remain.

The presence of extensive documentation shall not by itself justify declaring Store Move production-ready.

### PART XVI — FINAL VIMBAI ARCHITECTURE

### 123\. Application separation

```text
rust/
├── crates/
│   ├── common/
│   ├── runtime/
│   ├── application/
│   │   └── automation-hands/
│   │
│   ├── kernel/
│   │   ├── ledger-core/
│   │   └── ledger-services/
│   │
│   ├── domains/
│   ├── platform/
│   └── adapters/
│       ├── database/
│       ├── gateway/
│       └── wire/
│
└── apps/
    ├── api-server/
    ├── local-runtime/
    ├── worker/
    ├── sync-server/
    └── store-move/
```

| Application   | Primary responsibility                         |
| ------------- | ---------------------------------------------- |
| API Server    | Connected application hosting                  |
| Local Runtime | Independent local application hosting          |
| Worker        | Dedicated background workload hosting          |
| Sync Server   | Synchronisation hosting                        |
| Store Move    | Controlled storage relocation and verification |

All applications shall reuse the same authoritative financial and supporting infrastructure.

### 124\. Expected outcome

Once the proposed design and its dependencies are implemented and verified, Store Move should provide the following capabilities.

Database independence

Relocate existing information between supported storage technologies.

Financial integrity

Preserve original journals, balances and historical evidence.

Recoverability

Resume interrupted migrations from verified durable progress.

Offline independence

Perform supported local migrations without managed cloud services.

Infrastructure scalability

Support single-device through large organisational relocation.

Independent verification

Produce attributable migration and cutover evidence.

Data sovereignty

Maintain user-controlled storage and authorised information transfer.

Architectural consistency

Reuse authoritative components without creating competing implementations.

### 125\. Repository evidence and completion status

The design is grounded in the following repository resources at commit `3ff371d3e2afee6eed4b7f1d5e85193fa322c0d3`.

| Repository resource          | Inspection status                               |
| ---------------------------- | ----------------------------------------------- |
| Store Move directory         | Complete recursive listing; freshly reconfirmed |
| Cargo.toml                   | Completely read                                 |
| src/lib.rs                   | Completely read                                 |
| src/main.rs                  | Completely read                                 |
| tests/move.rs                | Completely read                                 |
| tests/cutover.rs             | Completely read                                 |
| Database dump implementation | Partially read                                  |
| DATABASE-DESIGN.md           | Introductory sections inspected                 |
| RUNTIME-DESIGN.md            | Introductory sections inspected                 |
| Root AGENTS.md               | Introductory governance requirements inspected  |

### Design completion summary

Existing application files read

### 5/5

Design sections

### 125

Normative invariants

### 60

Implementation phases

### 42

Acceptance scenarios

### 30

D4 certificationPending

Outstanding work and limitations: All existing Store Move application files were inspected, but complete repository-wide discovery, all applicable ADRs, open pull requests, dependent implementations and every previously written design document have not been fully reconciled. The expanded directory structure, CLI commands, online migration, scoped migration, durable checkpoints and controlled activation mechanisms are proposed architectural decisions. The individual supporting documents have been specified but not separately authored. No repository files have been modified, and no tests have been executed.

The central architectural requirement is that Store Move shall move Vimbai's information without changing its financial meaning, compromising its security, losing its history or duplicating the components that already govern it.

`apps/store-move/` owns migration coordination. `adapters/database/` owns storage mechanics. `crates/platform/runtime/` owns execution infrastructure. `ledger-core/` remains the authoritative financial recording and integrity engine.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns store migration ownership and source cut.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `rust/apps/store-move/src/lib.rs:20` (`pub enum Store {`): The store-move library declares a typed Store representation for source and destination metadata.

Revision 50 source observation at 2187ba166dcc (blob 80b02aef71eab0f66ab6d6aee5ca24ba99381e73): Dedicated migration application is separate from normal runtime.
Proposed readiness behavior: Qualified migration requires exact complete source scope and recipient validation, not totals or success exit alone.

Reconciliation rule: Keep source and destination identities, snapshot references and independently observed comparison outcome distinct in administrative migration records; defined store kinds cannot imply completion.

# Integration

```text
qualified release inputs and intended environment
   ↓
store migration ownership and source cut
   ↓
operations and release evidence consumers
```

# Scalability

No semantic limit is imposed on eligible deployment profiles, versions or evidence. Enforce scoped resource budgets.

# Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

# Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

# Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

# Testing

File-specific proposed acceptance (NotRun): Mock a source snapshot and destination declaration with comparison unavailable; report source/destination metadata and migration verification unresolved without moving data.

Proposed acceptance IDs DR05, DR06, DR10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
Worked for 1m 26s

### VIMBAI — DATA

### Comprehensive Data Domain Architecture and Engineering Design Specification

| Specification      | Definition                                                             |
| ------------------ | ---------------------------------------------------------------------- |
| System             | Vimbai                                                                 |
| Component          | Data Domain                                                            |
| Repository         | Benwellonedge28/Vimbai                                                 |
| Crate directory    | rust/crates/domains/data/                                              |
| Language           | Safe Rust                                                              |
| Architecture       | Modular, offline-first, distributed-capable                            |
| Design target      | D4 — Implementation-ready design                                       |
| Operational target | Production-grade data infrastructure                                   |
| Deployment         | Mobile, desktop, server, self-hosted, cloud, federated and distributed |
| Scalability        | Individual users through multinational organisations and governments   |

This specification expands the existing Data crate rather than introducing a competing implementation. It incorporates the requirements established in the VIMBAI COMMON conversation, particularly authoritative crate ownership, exact financial data representation, scalability, resilience, security, interoperability and avoidance of duplicated functionality.

The Data crate must become Vimbai's authoritative domain for data management, governance, quality, movement, transformation, preservation, portability and lifecycle management, without becoming a replacement for Ledger Core, Accounting, Database, Common, Security, Runtime or Synchronisation.

### 1\. Repository verification

I inspected the repository directory through the Mukandara Repository Manager.

Verified commit:

`ad3f10b38638e5dfcd974e83862babc5d85f0b5b`

### 1.1 Existing directory structure

The following structure actually exists at the inspected commit:

rust/crates/domains/data/

Cargo.toml

src/

backup.rs

lib.rs

pipelines.rs

warehouse.rs

| Existing file    | Size         |
| ---------------- | ------------ |
| Cargo.toml       | 405 bytes    |
| src/lib.rs       | 728 bytes    |
| src/backup.rs    | 12,356 bytes |
| src/pipelines.rs | 10,619 bytes |
| src/warehouse.rs | 10,761 bytes |
| Total            | 34,869 bytes |

The existing backup, pipeline and warehouse modules must be preserved and expanded into specialised module hierarchies. The proposed directories in the remainder of this specification are architectural targets, not claims that those directories already exist.

### 1.2 Verified implementation

The crate's package name is:

```toml
name = "vimbai_service_data"
```

Its existing dependencies are:

```toml
[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing `lib.rs` already forbids unsafe Rust and exposes:

```rust
#![forbid(unsafe_code)]

pub mod backup;
pub mod pipelines;
pub mod warehouse;
```

These three public modules should remain recognisable throughout the expansion.

### 1.3 Existing implementation limitations

The source documentation explicitly acknowledges the following limitations.

| Capability         | Current verified behaviour        | Required expansion                               |
| ------------------ | --------------------------------- | ------------------------------------------------ |
| Backup             | Records backup metadata           | Actual recoverable archives                      |
| Backup checksum    | Hashes backup identity            | Verify actual archive contents                   |
| Backup size        | Zero because bytes are not copied | Measured archive size                            |
| Encryption         | Records key identity              | Verified encryption through authorised providers |
| Pipeline           | Stores pipeline definitions       | Executable, versioned pipelines                  |
| Pipeline execution | Simulates completed steps         | Actual execution with evidence                   |
| Pipeline metrics   | Zero processed rows               | Measured execution metrics                       |
| Warehouse          | Describes dimensions and facts    | Actual materialised datasets                     |
| Warehouse queries  | Returns empty results             | Correct query execution                          |
| Warehouse loading  | Simulated load records            | Transactional, recoverable loading               |
| Book isolation     | Uses BookScope                    | Preserve and strengthen scope enforcement        |

The existing crate is a useful foundation, but its documented implementation does not yet constitute a production-grade data management engine.

Sources: [Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ad3f10b38638e5dfcd974e83862babc5d85f0b5b/rust/crates/domains/data/Cargo.toml?utm_source=chatgpt.com), [backup.rs](https://github.com/Benwellonedge28/Vimbai/blob/ad3f10b38638e5dfcd974e83862babc5d85f0b5b/rust/crates/domains/data/src/backup.rs?utm_source=chatgpt.com), [pipelines.rs](https://github.com/Benwellonedge28/Vimbai/blob/ad3f10b38638e5dfcd974e83862babc5d85f0b5b/rust/crates/domains/data/src/pipelines.rs?utm_source=chatgpt.com), [warehouse.rs](https://github.com/Benwellonedge28/Vimbai/blob/ad3f10b38638e5dfcd974e83862babc5d85f0b5b/rust/crates/domains/data/src/warehouse.rs?utm_source=chatgpt.com).

### 2\. Architectural purpose

The Data crate shall manage the complete lifecycle of authorised Vimbai datasets, from acquisition to eventual archival or lawful disposal.

Data lifecycle and authoritative ownership boundaries

The Data crate shall answer:

* What data exists?

* Where did it originate?

* Who owns it?

* Is it complete, accurate and trustworthy?

* Which transformations produced it?

* Which version is being consumed?

* Can it be independently verified?

* Can it be recovered, exported or migrated?

* What policies govern its lifecycle?

* Can it remain available during infrastructure failures?

### 3\. Non-negotiable engineering principles

| Principle          | Requirement                                                         |
| ------------------ | ------------------------------------------------------------------- |
| Correctness        | No fabricated records, metrics or results                           |
| Sovereignty        | Users retain control of their data                                  |
| Offline-first      | Core local data operations require no internet                      |
| Determinism        | Identical versioned inputs produce equivalent deterministic outputs |
| Exactness          | Preserve authoritative financial precision                          |
| Atomicity          | Publish complete dataset versions, not partial versions             |
| Idempotency        | Retrying operations must not duplicate their effects                |
| Traceability       | Every material transformation has provenance                        |
| Recoverability     | Interrupted operations can resume or safely roll back               |
| Isolation          | One Book or organisation cannot compromise another                  |
| Extensibility      | New providers and dataset types require no core rewrite             |
| Resource awareness | Operate within available memory, storage, CPU and power             |
| Configurability    | No arbitrary hardcoded business or capacity limits                  |
| Interoperability   | Open, documented and versioned exchange contracts                   |
| Security           | Fail closed when authorisation cannot be established                |
| Immutability       | Preserve historical versions and execution evidence                 |
| Portability        | No mandatory dependence on a particular cloud or database           |
| Observability      | Report actual execution and resource consumption                    |

### 4\. Authoritative crate boundaries

The Data crate must not become a monolithic crate containing functionality already owned elsewhere in Vimbai.

| Component       | Authoritative responsibility                                        | Data crate relationship                                |
| --------------- | ------------------------------------------------------------------- | ------------------------------------------------------ |
| Common          | Money, identifiers, time, shared primitives and reusable algorithms | Reuse                                                  |
| Ledger Core     | Financial posting, journal invariants, immutable financial truth    | Consume authorised snapshots and events                |
| Ledger Services | Ledger application operations                                       | Access through application orchestration               |
| Accounting      | Recognition, measurement, accounting principles and statements      | Consume or supply datasets                             |
| Database        | Persistence, physical transactions, indexes and storage adapters    | Delegate                                               |
| Runtime         | Scheduling, task execution and resource management                  | Delegate execution                                     |
| Security        | Security decisions and protection policies                          | Enforce supplied decisions                             |
| Identity        | Identity and authentication                                         | Consume verified identity context                      |
| RBAC/ABAC       | Authoritative access decisions                                      | Consume permissions and obligations                    |
| Synchronisation | Replication, transport and conflict handling                        | Supply dataset changes and checkpoints                 |
| Audit           | Independent assurance and audit conclusions                         | Supply evidence                                        |
| Compliance      | Regulatory obligations and compliance decisions                     | Apply authorised retention and governance requirements |
| Risk            | Risk identification, assessment and modelling                       | Supply quality-controlled data                         |
| Analytics       | Analytical interpretation and business metrics                      | Supply queryable datasets                              |
| Reporting       | Report generation and presentation                                  | Supply versioned results                               |
| Intelligence    | Inference and intelligent recommendations                           | Supply governed inputs                                 |
| Multimodal/OCR+ | Extraction from images, documents, audio and other media            | Ingest extracted results                               |
| Application     | Cross-crate orchestration and use-case coordination                 | Expose domain operations                               |
| Wire adapters   | External protocol encoding and decoding                             | Consume typed contracts                                |

These are ownership boundaries, not assertions that every proposed capability is already implemented in its respective crate.

### 4.1 Dependency direction

Data must not import sibling business domains simply to obtain their functionality. Cross-domain operations belong in application composition.

### 5\. Comprehensive target directory structure

The following is the proposed expanded structure. Each directory has a defined responsibility, and every `mod.rs` must expose a controlled module interface rather than contain unrelated business logic.

```text
rust/crates/domains/data/
├── Cargo.toml
├── README.md
├── DESIGN.md
├── INVARIANTS.md
├── CONTRACTS.md
├── SECURITY.md
├── COMPATIBILITY.md
├── RECOVERY.md
├── PERFORMANCE.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── types.rs
│   │   ├── identifiers.rs
│   │   ├── errors.rs
│   │   ├── invariants.rs
│   │   ├── capabilities.rs
│   │   ├── configuration.rs
│   │   ├── context.rs
│   │   ├── limits.rs
│   │   └── version.rs
│   │
│   ├── catalog/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── dataset.rs
│   │   ├── namespace.rs
│   │   ├── discovery.rs
│   │   ├── ownership.rs
│   │   ├── classification.rs
│   │   ├── relationships.rs
│   │   ├── glossary.rs
│   │   ├── metadata.rs
│   │   ├── search.rs
│   │   └── lifecycle.rs
│   │
│   ├── schema/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── definition.rs
│   │   ├── fields.rs
│   │   ├── constraints.rs
│   │   ├── relationships.rs
│   │   ├── validation.rs
│   │   ├── inference.rs
│   │   ├── versioning.rs
│   │   ├── compatibility.rs
│   │   ├── evolution.rs
│   │   └── migration/
│   │       ├── mod.rs
│   │       ├── plan.rs
│   │       ├── validation.rs
│   │       ├── execution.rs
│   │       └── rollback.rs
│   │
│   ├── datasets/
│   │   ├── mod.rs
│   │   ├── definition.rs
│   │   ├── manifest.rs
│   │   ├── version.rs
│   │   ├── snapshot.rs
│   │   ├── partition.rs
│   │   ├── segment.rs
│   │   ├── publication.rs
│   │   ├── supersession.rs
│   │   ├── consistency.rs
│   │   ├── temporal.rs
│   │   └── materialisation/
│   │       ├── mod.rs
│   │       ├── plan.rs
│   │       ├── incremental.rs
│   │       ├── refresh.rs
│   │       ├── invalidation.rs
│   │       └── verification.rs
│   │
│   ├── sources/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── definition.rs
│   │   ├── capabilities.rs
│   │   ├── discovery.rs
│   │   ├── validation.rs
│   │   ├── credentials_ref.rs
│   │   ├── internal.rs
│   │   ├── external.rs
│   │   └── authority.rs
│   │
│   ├── ingestion/
│   │   ├── mod.rs
│   │   ├── request.rs
│   │   ├── session.rs
│   │   ├── staging.rs
│   │   ├── validation.rs
│   │   ├── deduplication.rs
│   │   ├── checkpoint.rs
│   │   ├── quarantine.rs
│   │   ├── reconciliation.rs
│   │   ├── publication.rs
│   │   ├── batch/
│   │   │   ├── mod.rs
│   │   │   ├── manifest.rs
│   │   │   ├── partition.rs
│   │   │   ├── execution.rs
│   │   │   └── completion.rs
│   │   ├── streaming/
│   │   │   ├── mod.rs
│   │   │   ├── subscription.rs
│   │   │   ├── envelope.rs
│   │   │   ├── ordering.rs
│   │   │   ├── watermark.rs
│   │   │   ├── window.rs
│   │   │   ├── checkpoint.rs
│   │   │   ├── late_arrival.rs
│   │   │   └── replay.rs
│   │   └── change_capture/
│   │       ├── mod.rs
│   │       ├── change.rs
│   │       ├── cursor.rs
│   │       ├── sequence.rs
│   │       ├── gap_detection.rs
│   │       └── application.rs
│   │
│   ├── transformation/
│   │   ├── mod.rs
│   │   ├── definition.rs
│   │   ├── mapping.rs
│   │   ├── projection.rs
│   │   ├── filtering.rs
│   │   ├── normalisation.rs
│   │   ├── enrichment.rs
│   │   ├── joining.rs
│   │   ├── grouping.rs
│   │   ├── aggregation.rs
│   │   ├── precision.rs
│   │   ├── validation.rs
│   │   └── execution_contract.rs
│   │
│   ├── pipelines/
│   │   ├── mod.rs
│   │   ├── definition.rs
│   │   ├── registry.rs
│   │   ├── version.rs
│   │   ├── lifecycle.rs
│   │   ├── triggers.rs
│   │   ├── parameters.rs
│   │   ├── planning/
│   │   │   ├── mod.rs
│   │   │   ├── graph.rs
│   │   │   ├── dependencies.rs
│   │   │   ├── validation.rs
│   │   │   ├── partitioning.rs
│   │   │   └── execution_plan.rs
│   │   ├── steps/
│   │   │   ├── mod.rs
│   │   │   ├── contract.rs
│   │   │   ├── extract.rs
│   │   │   ├── transform.rs
│   │   │   ├── load.rs
│   │   │   ├── validate.rs
│   │   │   ├── reconcile.rs
│   │   │   └── publish.rs
│   │   ├── execution/
│   │   │   ├── mod.rs
│   │   │   ├── run.rs
│   │   │   ├── attempt.rs
│   │   │   ├── state.rs
│   │   │   ├── dispatch.rs
│   │   │   ├── checkpoint.rs
│   │   │   ├── retry_policy.rs
│   │   │   ├── cancellation.rs
│   │   │   ├── resume.rs
│   │   │   └── completion.rs
│   │   └── evidence/
│   │       ├── mod.rs
│   │       ├── run_history.rs
│   │       ├── step_history.rs
│   │       ├── measurements.rs
│   │       └── execution_receipt.rs
│   │
│   ├── warehouse/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── model.rs
│   │   ├── namespace.rs
│   │   ├── dimensions/
│   │   │   ├── mod.rs
│   │   │   ├── definition.rs
│   │   │   ├── attributes.rs
│   │   │   ├── hierarchy.rs
│   │   │   ├── history.rs
│   │   │   └── validation.rs
│   │   ├── facts/
│   │   │   ├── mod.rs
│   │   │   ├── definition.rs
│   │   │   ├── grain.rs
│   │   │   ├── measures.rs
│   │   │   ├── relationships.rs
│   │   │   └── validation.rs
│   │   ├── loading/
│   │   │   ├── mod.rs
│   │   │   ├── plan.rs
│   │   │   ├── staging.rs
│   │   │   ├── incremental.rs
│   │   │   ├── replacement.rs
│   │   │   ├── reconciliation.rs
│   │   │   └── publication.rs
│   │   └── optimisation/
│   │       ├── mod.rs
│   │       ├── partition_policy.rs
│   │       ├── materialisation_policy.rs
│   │       └── refresh_policy.rs
│   │
│   ├── query/
│   │   ├── mod.rs
│   │   ├── request.rs
│   │   ├── expression.rs
│   │   ├── projection.rs
│   │   ├── filters.rs
│   │   ├── grouping.rs
│   │   ├── measures.rs
│   │   ├── ordering.rs
│   │   ├── pagination.rs
│   │   ├── cursor.rs
│   │   ├── authorisation.rs
│   │   ├── validation.rs
│   │   ├── planning.rs
│   │   ├── execution.rs
│   │   ├── streaming.rs
│   │   ├── temporal.rs
│   │   ├── freshness.rs
│   │   ├── completeness.rs
│   │   ├── result.rs
│   │   └── cancellation.rs
│   │
│   ├── quality/
│   │   ├── mod.rs
│   │   ├── rule.rs
│   │   ├── registry.rs
│   │   ├── profile.rs
│   │   ├── evaluation.rs
│   │   ├── score.rs
│   │   ├── thresholds.rs
│   │   ├── exceptions.rs
│   │   ├── remediation.rs
│   │   ├── quarantine.rs
│   │   ├── evidence.rs
│   │   └── checks/
│   │       ├── mod.rs
│   │       ├── completeness.rs
│   │       ├── uniqueness.rs
│   │       ├── consistency.rs
│   │       ├── validity.rs
│   │       ├── accuracy.rs
│   │       ├── timeliness.rs
│   │       ├── referential.rs
│   │       ├── precision.rs
│   │       └── reconciliation.rs
│   │
│   ├── lineage/
│   │   ├── mod.rs
│   │   ├── provenance.rs
│   │   ├── origin.rs
│   │   ├── dependency.rs
│   │   ├── graph.rs
│   │   ├── dataset_lineage.rs
│   │   ├── field_lineage.rs
│   │   ├── transformation.rs
│   │   ├── impact_analysis.rs
│   │   ├── reconstruction.rs
│   │   └── verification.rs
│   │
│   ├── governance/
│   │   ├── mod.rs
│   │   ├── policy.rs
│   │   ├── ownership.rs
│   │   ├── stewardship.rs
│   │   ├── permitted_use.rs
│   │   ├── sharing.rs
│   │   ├── approval.rs
│   │   ├── obligations.rs
│   │   ├── exceptions.rs
│   │   └── enforcement.rs
│   │
│   ├── privacy/
│   │   ├── mod.rs
│   │   ├── sensitivity.rs
│   │   ├── minimisation.rs
│   │   ├── redaction.rs
│   │   ├── masking.rs
│   │   ├── pseudonymisation.rs
│   │   ├── anonymisation.rs
│   │   ├── disclosure.rs
│   │   ├── purpose_binding.rs
│   │   └── deletion_request.rs
│   │
│   ├── sovereignty/
│   │   ├── mod.rs
│   │   ├── residency.rs
│   │   ├── jurisdiction.rs
│   │   ├── placement.rs
│   │   ├── transfer_policy.rs
│   │   ├── provider_policy.rs
│   │   └── portability.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── state.rs
│   │   ├── retention.rs
│   │   ├── archival.rs
│   │   ├── legal_hold.rs
│   │   ├── expiration.rs
│   │   ├── disposal.rs
│   │   ├── tombstone.rs
│   │   └── verification.rs
│   │
│   ├── backup/
│   │   ├── mod.rs
│   │   ├── definition.rs
│   │   ├── registry.rs
│   │   ├── policy.rs
│   │   ├── inventory.rs
│   │   ├── manifest.rs
│   │   ├── snapshot.rs
│   │   ├── dependencies.rs
│   │   ├── retention.rs
│   │   ├── scheduling.rs
│   │   ├── strategies/
│   │   │   ├── mod.rs
│   │   │   ├── full.rs
│   │   │   ├── incremental.rs
│   │   │   ├── differential.rs
│   │   │   └── continuous.rs
│   │   ├── execution/
│   │   │   ├── mod.rs
│   │   │   ├── plan.rs
│   │   │   ├── capture.rs
│   │   │   ├── chunking.rs
│   │   │   ├── compression.rs
│   │   │   ├── encryption.rs
│   │   │   ├── destination.rs
│   │   │   ├── checkpoint.rs
│   │   │   └── finalisation.rs
│   │   ├── integrity/
│   │   │   ├── mod.rs
│   │   │   ├── content_digest.rs
│   │   │   ├── manifest_digest.rs
│   │   │   ├── authenticity.rs
│   │   │   ├── verification.rs
│   │   │   └── corruption.rs
│   │   └── restore/
│   │       ├── mod.rs
│   │       ├── request.rs
│   │       ├── plan.rs
│   │       ├── preflight.rs
│   │       ├── dependency_resolution.rs
│   │       ├── compatibility.rs
│   │       ├── staging.rs
│   │       ├── verification.rs
│   │       ├── point_in_time.rs
│   │       ├── activation.rs
│   │       └── rollback.rs
│   │
│   ├── recovery/
│   │   ├── mod.rs
│   │   ├── objectives.rs
│   │   ├── assessment.rs
│   │   ├── recovery_plan.rs
│   │   ├── interruption.rs
│   │   ├── checkpoint_recovery.rs
│   │   ├── corruption_recovery.rs
│   │   ├── disaster_recovery.rs
│   │   ├── recovery_drill.rs
│   │   └── verification.rs
│   │
│   ├── portability/
│   │   ├── mod.rs
│   │   ├── package.rs
│   │   ├── manifest.rs
│   │   ├── compatibility.rs
│   │   ├── import/
│   │   │   ├── mod.rs
│   │   │   ├── session.rs
│   │   │   ├── mapping.rs
│   │   │   ├── preview.rs
│   │   │   ├── validation.rs
│   │   │   ├── reconciliation.rs
│   │   │   └── publication.rs
│   │   ├── export/
│   │   │   ├── mod.rs
│   │   │   ├── request.rs
│   │   │   ├── selection.rs
│   │   │   ├── authorisation.rs
│   │   │   ├── streaming.rs
│   │   │   ├── packaging.rs
│   │   │   └── verification.rs
│   │   └── migration/
│   │       ├── mod.rs
│   │       ├── assessment.rs
│   │       ├── mapping.rs
│   │       ├── plan.rs
│   │       ├── dry_run.rs
│   │       ├── reconciliation.rs
│   │       └── cutover.rs
│   │
│   ├── concurrency/
│   │   ├── mod.rs
│   │   ├── revision.rs
│   │   ├── publication_guard.rs
│   │   ├── idempotency.rs
│   │   ├── conflict.rs
│   │   ├── fencing.rs
│   │   └── consistency.rs
│   │
│   ├── distributed/
│   │   ├── mod.rs
│   │   ├── partition_plan.rs
│   │   ├── placement.rs
│   │   ├── locality.rs
│   │   ├── execution_contract.rs
│   │   ├── distributed_query.rs
│   │   ├── publication_barrier.rs
│   │   ├── checkpoint.rs
│   │   ├── federation.rs
│   │   └── reconciliation.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── availability.rs
│   │   ├── local_dataset.rs
│   │   ├── pending_operations.rs
│   │   ├── checkpoint.rs
│   │   ├── freshness.rs
│   │   ├── removable_storage.rs
│   │   └── sync_contract.rs
│   │
│   ├── security/
│   │   ├── mod.rs
│   │   ├── scope_validation.rs
│   │   ├── access_context.rs
│   │   ├── dataset_access.rs
│   │   ├── field_access.rs
│   │   ├── export_control.rs
│   │   ├── key_reference.rs
│   │   ├── protection_obligations.rs
│   │   └── enforcement_receipt.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── record.rs
│   │   ├── execution.rs
│   │   ├── reconciliation.rs
│   │   ├── integrity.rs
│   │   ├── custody.rs
│   │   ├── verification.rs
│   │   └── audit_contract.rs
│   │
│   ├── persistence/
│   │   ├── mod.rs
│   │   ├── record_kinds.rs
│   │   ├── repository.rs
│   │   ├── mappings.rs
│   │   ├── transaction_contract.rs
│   │   ├── pagination.rs
│   │   └── migration.rs
│   │
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── dataset_source.rs
│   │   ├── dataset_store.rs
│   │   ├── snapshot_provider.rs
│   │   ├── archive_provider.rs
│   │   ├── cryptographic_provider.rs
│   │   ├── execution_provider.rs
│   │   ├── query_provider.rs
│   │   ├── format_provider.rs
│   │   ├── policy_provider.rs
│   │   ├── event_provider.rs
│   │   └── evidence_provider.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── dataset.rs
│   │   ├── pipeline.rs
│   │   ├── warehouse.rs
│   │   ├── backup.rs
│   │   ├── restore.rs
│   │   ├── quality.rs
│   │   └── lifecycle.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_backup.rs
│   │   ├── legacy_pipeline.rs
│   │   ├── legacy_warehouse.rs
│   │   ├── legacy_records.rs
│   │   └── version_negotiation.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── health.rs
│       ├── metrics.rs
│       ├── freshness.rs
│       ├── integrity.rs
│       ├── capacity.rs
│       └── readiness.rs
│
├── tests/
│   ├── contracts/
│   ├── integration/
│   ├── conformance/
│   ├── property/
│   ├── concurrency/
│   ├── distributed/
│   ├── security/
│   ├── isolation/
│   ├── recovery/
│   ├── migration/
│   ├── compatibility/
│   └── regression/
│
├── benches/
│   ├── ingestion.rs
│   ├── transformation.rs
│   ├── pipelines.rs
│   ├── warehouse.rs
│   ├── queries.rs
│   ├── backup.rs
│   └── recovery.rs
│
└── docs/
    ├── architecture/
    ├── contracts/
    ├── modules/
    ├── invariants/
    ├── decisions/
    ├── migration/
    ├── threat_model/
    └── verification/
```

The module boundaries deliberately distinguish domain-specific orchestration from general-purpose infrastructure. For example, `backup/execution/encryption.rs` coordinates encryption through an authorised provider; it does not implement cryptographic algorithms.

### 6\. Module responsibility specification

### 6.1 Foundation

`foundation/` defines the Data domain's shared contracts.

It shall contain dataset-specific types, domain errors, capability declarations, configuration validation and invariants.

It must reuse Common for generic identifiers, monetary types, timestamps, units, hashing and numerical operations.

Data-specific configuration shall be resolved from deployment capabilities, Book policies, available resources and authorised operational requirements.

No arbitrary maximum number of datasets, pipelines, dimensions, rows, backups or organisations shall be embedded in the source code.

### 6.2 Data catalog

`catalog/` provides authoritative discovery of managed datasets.

Each dataset catalog entry shall identify its owner, Book, namespace, classification, source, schema version, dataset version, lineage, availability, retention policy and permitted uses.

The catalog shall support personal datasets, organisational datasets, shared datasets, external datasets and derived datasets.

A catalog entry is not proof that its underlying data is available. Availability must be independently established.

### 6.3 Schema management

`schema/` governs dataset structure and evolution.

It shall support typed fields, nullable fields, relationships, constraints, schema validation, compatibility checks, schema inference and versioned migration.

Supported data representations shall accommodate:

| Data category | Requirement                                      |
| ------------- | ------------------------------------------------ |
| Financial     | Exact authoritative monetary representation      |
| Numeric       | Appropriate integer and decimal types            |
| Temporal      | Explicit time semantics and precision            |
| Textual       | Unicode-compatible text                          |
| Structured    | Nested records and collections                   |
| Binary        | References to managed binary content             |
| Geographic    | Typed geographic information                     |
| Multimodal    | References to extracted or original media        |
| Scientific    | Precision-preserving measurements and units      |
| Missing data  | Explicit null, unknown and unavailable semantics |

Schema inference shall produce a proposal, not silently redefine authoritative data.

### 6.4 Dataset management

`datasets/` manages dataset identity, versioning, snapshots and publication.

A dataset shall be distinguishable from its physical storage location.

Each published version must have a manifest containing the schema version, source versions, partition references, content digests, completeness information and creation evidence.

Published versions must be logically immutable. Changes create successor versions, subject to authorised retention and deletion policies.

### 6.5 Source management

`sources/` defines how authorised sources are discovered and described.

Sources may include Ledger Core, Accounting, other Vimbai domains, external accounting systems, databases, spreadsheets, document extraction results, sensors and external information services.

The crate shall not implement banking integrations, network protocols or database drivers. It shall consume source capabilities through ports.

### 6.6 Ingestion

`ingestion/` governs the admission of data into managed datasets.

Authorised source

Schema and identity validation

Staging and deduplication

Quality checks and reconciliation

Atomic dataset publication

Ingestion shall support batch processing, incremental loading, continuous streams, change capture, resumable imports and historical backfills.

A failed validation shall result in rejection or quarantine according to policy. Invalid records must never silently enter trusted datasets.

### 6.7 Transformation

`transformation/` defines reproducible operations over data.

It owns data mapping, projection, filtering, joining, normalisation, enrichment and generic dataset aggregation contracts.

Reusable mathematical and statistical algorithms must come from Common or the authoritative computation provider.

Accounting recognition, tax calculation, depreciation, actuarial valuation and financial risk modelling remain with their respective domains.

### 6.8 Pipelines

The existing `pipelines.rs` shall expand into `pipelines/`.

The redesigned pipeline system must separate:

| Entity              | Responsibility                         |
| ------------------- | -------------------------------------- |
| Pipeline definition | What processing should occur           |
| Pipeline version    | Immutable revision of the definition   |
| Execution plan      | Validated dependencies and operations  |
| Pipeline run        | One execution instance                 |
| Step attempt        | One attempt at an individual operation |
| Checkpoint          | Durable processing progress            |
| Execution receipt   | Verifiable execution outcome           |

The current implementation updates the stored pipeline's steps and status whenever a run occurs. The expanded design must preserve separate execution histories instead of overwriting earlier run evidence.

Pipeline scheduling shall be delegated to Runtime.

### 6.9 Warehouse

The existing `warehouse.rs` shall expand into `warehouse/`.

It shall govern logical data warehouses, fact datasets, dimension datasets, historical dimensions, dataset relationships, materialisation and incremental refresh.

It must support star schemas, snowflake schemas, normalised models and other registered dataset structures without mandating a single physical database architecture.

A warehouse is a derived data environment. It must never replace the authoritative ledger.

### 6.10 Query management

`query/` owns the logical contract for querying managed datasets.

It shall support filtering, projection, sorting, grouping, joins, aggregate requests, temporal queries, pagination and streamed results.

Physical query execution and optimisation shall be delegated to the database or registered query provider.

Every query response shall identify its dataset version, source watermark, completeness, freshness and execution status.

An unsupported query must return an explicit error rather than an empty result.

### 7\. Real-time and historical data availability

Vimbai must support the requirement established for Accounting: users should be able to obtain information at any minute, hour, day or year without waiting for accounting period closure.

The Data crate contributes by providing incremental materialisation and immediate processing of committed source changes.

The authoritative transaction commit must not depend on a nonessential warehouse refresh succeeding.

If the warehouse is behind, Vimbai shall either obtain authoritative current data through application orchestration or disclose the dataset's actual freshness.

### 7.1 Temporal dimensions

The system shall distinguish:

| Time             | Meaning                                 |
| ---------------- | --------------------------------------- |
| Event time       | When the underlying event occurred      |
| Effective time   | When the event takes business effect    |
| Recording time   | When the source recorded it             |
| Ingestion time   | When Data received it                   |
| Publication time | When a dataset version became available |
| Query time       | When a consumer requested information   |

This enables historical reconstruction, as-of queries, late-arriving transactions, corrections and restatements without falsifying previous records.

### 8\. Exact monetary and numerical representation

Data must preserve Vimbai's authoritative monetary model.

The six-decimal wire boundary established for Vimbai must not be interpreted as permission to truncate internal precision.

| Operation      | Requirement                                  |
| -------------- | -------------------------------------------- |
| Import         | Parse without silent precision loss          |
| Storage        | Preserve authoritative exact values          |
| Transformation | Use approved exact arithmetic                |
| Aggregation    | Preserve currency and unit semantics         |
| Conversion     | Use authorised conversion rates and policies |
| Export         | Respect versioned representation contracts   |
| Reconciliation | Compare exact values                         |
| Rounding       | Apply only an explicitly authorised rule     |

The Data crate must not introduce another `Money` implementation.

Floating-point representations must not be used for exact monetary amounts, row counts, byte counts or other quantities requiring exact integer representation.

The existing `warehouse::rows_reported()` returns `f64`, while `backup::size_claimed()` converts a generic numeric value into `u64`. These contracts require migration to validated, exact representations.

### 9\. Data quality

`quality/` shall provide continuous, configurable dataset quality assessment.

Completeness

Required information is present.

Accuracy

Values agree with verified references.

Consistency

Related records do not contradict.

Uniqueness

Duplicate identities are detected.

Validity

Values conform to their schema.

Timeliness

Data satisfies freshness policies.

Integrity

Relationships and content remain valid.

Precision

Exact values are preserved.

Quality rules shall be versioned, extensible and configurable by dataset type.

A quality score must disclose its calculation method, underlying measurements and limitations. Unknown accuracy must not be reported as perfect accuracy.

Data quality reconciliation concerns source-to-dataset agreement. Financial reconciliation and accounting correctness remain authoritative within the appropriate financial domains.

### 10\. Data lineage and provenance

Every material dataset transformation must be traceable.

Lineage records shall identify source records or snapshots, input digests, transformation versions, parameters, execution identities, output versions and verification evidence.

Field-level lineage shall be supported where required by governance or regulatory policies.

Data lineage must allow an authorised auditor to determine where a value originated without requiring access to unrelated confidential information.

### 11\. Backup architecture

The existing `backup.rs` shall become a complete backup management subsystem.

### 11.1 Supported backup strategies

| Strategy     | Purpose                                   |
| ------------ | ----------------------------------------- |
| Full         | Complete recoverable snapshot             |
| Incremental  | Changes since a preceding backup          |
| Differential | Changes since a selected full backup      |
| Continuous   | Recovery from captured changes            |
| Selective    | Authorised datasets or components         |
| Portable     | Independently transferable backup package |
| Offline      | Local or removable-storage preservation   |

Backup strategies shall be registered capabilities rather than an arbitrarily closed list.

### 11.2 Backup execution

1

Plan

Resolve scope, dependencies and recovery requirements.

2

Capture

Obtain a consistent snapshot from the source provider.

3

Protect

Stream, compress and encrypt through approved providers.

4

Persist

Durably write to the authorised destination.

5

Verify

Read and validate actual content and manifest integrity.

6

Complete

Publish the verified backup receipt.

A backup must not be marked completed merely because its metadata record exists.

The current implementation generates a path such as `/backups/{id}.enc`, but does not create the archive. The replacement must record the actual destination receipt.

Similarly, generating a key identifier must not be treated as generating or provisioning a cryptographic key.

### 11.3 Backup manifest

Each backup manifest shall contain:

* Backup identity, version, scope and strategy.

* Source snapshot and consistency boundary.

* Actual archive and chunk locations.

* Measured compressed and uncompressed sizes.

* Content digests and manifest digest.

* Encryption provider and valid key references.

* Dependency chain and recovery requirements.

* Schema and software compatibility information.

* Creation, verification and completion evidence.

* Retention, residency and legal-hold obligations.

A metadata digest and an archive-content digest are separate concepts and must never be confused.

### 12\. Restore and disaster recovery

A restore shall be a controlled, independently verifiable operation.

The current `restore()` function creates a completed restore record without restoring data. This behaviour must be replaced.

### 12.1 Restore state machine

Failures before activation preserve the existing active dataset. Activation failures require verified rollback or recovery.

Restore preflight shall validate the backup dependency chain, available keys, content integrity, available storage, software compatibility, authorisation and scope.

Ledger restoration must occur through the authoritative Ledger and Database recovery contracts. Data must never bypass journal invariants or rewrite posted financial history.

### 12.2 Recovery objectives

Recovery objectives shall be configurable rather than universally hardcoded.

| Objective             | Definition                                       |
| --------------------- | ------------------------------------------------ |
| RPO                   | Maximum acceptable data loss measured in time    |
| RTO                   | Target time to restore acceptable operation      |
| Recovery completeness | Required recovered data coverage                 |
| Recovery integrity    | Required verification guarantees                 |
| Recovery isolation    | Protection of unaffected Books and organisations |

Recovery drills must demonstrate that backups are actually restorable.

### 13\. Concurrency and consistency

The Data crate shall support concurrent operations across datasets, pipelines, Books and organisations.

Its concurrency module owns data-specific concurrency contracts, not general-purpose thread pools or locking engines.

| Mechanism              | Requirement                                 |
| ---------------------- | ------------------------------------------- |
| Optimistic concurrency | Validate expected dataset revisions         |
| Snapshot isolation     | Read stable dataset versions                |
| Atomic publication     | Expose complete versions only               |
| Idempotency            | Prevent duplicate processing effects        |
| Fencing                | Reject obsolete execution ownership         |
| Conflict detection     | Detect incompatible concurrent changes      |
| Parallel ingestion     | Process independent partitions concurrently |
| Concurrent queries     | Preserve consistent read semantics          |
| Backpressure           | Respect runtime and provider capacity       |
| Cancellation           | Stop safely without corrupting datasets     |

Two workers attempting to publish conflicting versions must not silently overwrite each other's results.

The underlying transaction and coordination mechanisms remain the responsibility of Database and Runtime providers.

### 14\. Distributed data management

The same crate shall operate on one device or across distributed infrastructure.

Conceptual deployment topology; no mandatory central cloud.

Distributed capabilities shall include partition-aware ingestion, locality-aware execution, distributed query contracts, federated datasets, durable checkpoints and cross-partition reconciliation.

Runtime and Synchronisation shall own distributed task coordination, networking, consensus where applicable and replication.

The Data crate must not create an independent distributed consensus implementation.

### 14.1 Delivery semantics

Distributed processing must assume that messages can be duplicated, delayed, reordered or interrupted.

Exactly-once observable effects shall be achieved where supported through transactional publication, durable idempotency and checkpoint coordination.

The system must not promise universal exactly-once network delivery.

### 14.2 Failure isolation

Failure in one Book, dataset, pipeline, organisation, region or provider must not unnecessarily disable unrelated operations.

Cross-organisation queries require explicit authorisation from every participating data scope.

### 15\. Offline-first and resource-constrained operation

Vimbai Data shall remain useful without internet connectivity or managed cloud services.

| Environment                | Required behaviour                    |
| -------------------------- | ------------------------------------- |
| Offline mobile             | Local ingestion, querying and backups |
| Desktop                    | Local datasets and migration          |
| Removable storage          | Verified portable backups             |
| Local server               | Multi-user data management            |
| Self-hosted organisation   | Independent operational control       |
| Cloud                      | Optional elastic processing           |
| Distributed infrastructure | Partitioned and federated processing  |

Large operations shall support streaming, adaptive batching, incremental processing and checkpointing.

A device must not be required to load an entire dataset or backup archive into memory.

Runtime shall determine available memory, storage, CPU, network and power constraints. Data shall adapt its execution plans to those capabilities.

### 16\. Data governance and sovereignty

The Data crate shall enforce authorised governance requirements at dataset boundaries.

Governance shall cover ownership, stewardship, classification, permitted use, retention, sharing, data residency, cross-border transfers and portability.

Vimbai must not force users to upload data to a central server.

Data placement policies shall accommodate local-only storage, organisation-controlled infrastructure, authorised geographic regions and federated processing.

Jurisdictional requirements shall be supplied through Compliance and applicable policy providers, not embedded as fixed assumptions about particular countries.

### 17\. Security and privacy

Data security must operate under Vimbai's zero-trust architecture.

| Security area  | Required enforcement                    |
| -------------- | --------------------------------------- |
| Identity       | Verified authoritative identity context |
| Book isolation | Scope validation for every operation    |
| Dataset access | Authorised dataset-level access         |
| Record access  | Row-level restrictions where applicable |
| Field access   | Sensitive-field restrictions            |
| Encryption     | Approved provider and key policies      |
| Export         | Explicit disclosure authorisation       |
| Backup         | Protected archives and key references   |
| Restore        | Authorisation and verified integrity    |
| Logs           | Redaction of sensitive content          |
| Sharing        | Purpose-bound, scoped authorisation     |
| Revocation     | Revalidation of continuing access       |

The Data crate shall never accept a caller-supplied role, owner identifier or creator field as sufficient proof of authority.

The current source accepts fields such as `created_by`, `restored_by` and `now` from JSON payloads. The expanded implementation must distinguish untrusted submitted values from authoritative identity and execution evidence.

Privacy operations must not silently destroy legally retained financial records. Redaction, anonymisation, masking and disposal must respect authoritative policies and legal holds.

### 18\. Import, export and migration

Vimbai shall support migration from other systems and physical records without introducing another accounting engine.

### 18.1 Import sources

| Source                     | Handling                           |
| -------------------------- | ---------------------------------- |
| CSV and spreadsheets       | Typed import and field mapping     |
| JSON and structured files  | Schema validation                  |
| Database exports           | Registered source adapters         |
| Legacy accounting software | Mapping and reconciliation         |
| Scanned accounting books   | Multimodal/OCR+ extraction results |
| Invoices and receipts      | Validated extracted records        |
| Vimbai backup packages     | Verified restoration               |
| External data streams      | Incremental ingestion              |

Format decoding belongs to registered format providers. OCR and multimodal recognition belong to the Multimodal/OCR+ component.

### 18.2 Financial migration workflow

```text
Source records
    ↓
Extraction through authorised provider
    ↓
Data staging
    ↓
Schema and precision validation
    ↓
Duplicate detection
    ↓
Mapping proposal
    ↓
Reconciliation and review
    ↓
Authoritative domain command
    ↓
Ledger validation and posting
    ↓
Verified migration receipt
```

Data may prepare financial records for migration, but it must not post them directly into Ledger Core storage.

### 19\. Data lifecycle management

Each managed dataset shall have an explicit lifecycle.

```text
Draft
  → Registered
  → Staged
  → Validated
  → Published
  → Superseded
  → Archived
  → Eligible for disposal
  → Disposed
```

Legal holds, active backup dependencies, regulatory obligations and authoritative financial retention requirements can prevent disposal.

Deletion shall not be treated as an unconditional physical delete operation.

The existing `delete_backup()` and `delete_pipeline()` functions require lifecycle-aware migration so that historical execution evidence and dependent backups are not inadvertently destroyed.

### 20\. Pipeline execution semantics

Pipeline execution shall support sequential and dependency-based processing.

The pipeline planner must reject invalid dependency cycles unless a separately specified iteration contract explicitly supports them.

Execution shall support retries, partial failures, cancellation, resumable steps, deterministic replay and independent run histories.

An empty pipeline may be preserved as a valid draft or explicitly completed no-op. It must not imply that any business data was processed.

### 21\. Persistence and database integration

`persistence/` shall own Data-specific record mappings and repository contracts.

It must not contain another SQLite, PostgreSQL, graph database, storage engine or transaction manager.

### 21.1 Existing record kinds

The following record kinds were verified in the source:

| Record    | Existing identifier |
| --------- | ------------------- |
| Backup    | EncryptedBackup     |
| Restore   | EncryptedRestore    |
| Pipeline  | EtlPipeline         |
| Dimension | WarehouseDimension  |
| Fact      | WarehouseFact       |
| Query     | WarehouseQuery      |
| Load      | WarehouseLoad       |

These shall be preserved or migrated through explicit versioned compatibility contracts.

Additional proposed record types include `Dataset`, `DatasetVersion`, `SchemaVersion`, `PipelineRun`, `PipelineStepAttempt`, `DataQualityResult`, `LineageRecord`, `BackupManifest` and `RecoveryReceipt`.

### 21.2 Transactional requirements

Dataset publication shall atomically commit the active version reference, manifest, processing checkpoint, lineage evidence and required event records where these share a transaction boundary.

Where providers do not share a transaction boundary, durable staging, idempotent operations and explicit recovery protocols shall prevent incomplete results from being exposed as complete.

### 22\. Removal of hardcoded limitations

Full inspection of the three existing source files confirms repeated use of:

```rust
Records::new(graph, RECORD_KIND).list(scope, 500)?
```

This creates a concrete scalability concern.

In particular, warehouse fact lookup searches only the first returned collection of up to 500 records. A fact outside that collection may incorrectly be treated as missing.

The expanded implementation must use authoritative indexed lookup or complete, stable pagination.

| Existing behaviour                 | Required replacement                    |
| ---------------------------------- | --------------------------------------- |
| Fixed listing limit of 500         | Cursor-based complete pagination        |
| First matching fact name           | Stable identifier or explicit ambiguity |
| Fixed backup path                  | Configurable destination provider       |
| Fixed backup strategy list         | Registered supported strategies         |
| Generic JSON numeric conversion    | Exact typed validation                  |
| Simulated completed operations     | Verified execution receipts             |
| Unvalidated JSON collections       | Typed schema contracts                  |
| Caller-supplied execution evidence | Authoritative execution context         |

Resource limits remain necessary for security and reliability, but must be derived from policy and provider capabilities rather than arbitrary business ceilings.

### 23\. Public contracts

The expanded crate should expose typed domain contracts rather than making unstructured JSON its primary internal representation.

The following is a proposed interface inventory, not existing Rust code.

| Contract           | Purpose                                    |
| ------------------ | ------------------------------------------ |
| DatasetDefinition  | Describes a managed dataset                |
| DatasetVersion     | Identifies a published version             |
| SchemaDefinition   | Describes typed dataset structure          |
| IngestionRequest   | Requests controlled ingestion              |
| IngestionReceipt   | Reports actual ingestion outcome           |
| PipelineDefinition | Defines processing operations              |
| PipelineRun        | Represents an execution instance           |
| QueryRequest       | Defines an authorised dataset query        |
| QueryResult        | Contains results and completeness evidence |
| BackupManifest     | Describes actual recoverable content       |
| RestoreReceipt     | Reports verified restoration               |
| DataQualityResult  | Records quality measurements               |
| LineageRecord      | Records transformation provenance          |
| DataAccessContext  | Carries verified authorisation context     |

Identifiers and shared primitives must reuse Common.

Public contracts shall be versioned and documented. Internal implementation types should remain private unless consumers genuinely require them.

### 24\. Domain events

Data shall define its own domain event contracts while delegating transport and durable delivery to the appropriate infrastructure.

| Proposed event               | Meaning                            |
| ---------------------------- | ---------------------------------- |
| DatasetRegistered            | Dataset definition accepted        |
| DatasetPublished             | Verified version became available  |
| SchemaVersionPublished       | New schema version accepted        |
| IngestionCompleted           | Actual ingestion completed         |
| PipelineStarted              | Execution instance started         |
| PipelineCompleted            | Required steps completed           |
| PipelineFailed               | Execution failed                   |
| DataQuarantined              | Data isolated under policy         |
| DataQualityViolationDetected | Quality rule failed                |
| WarehouseRefreshed           | Verified refresh published         |
| BackupVerified               | Backup integrity established       |
| RestoreCompleted             | Restoration verified and activated |
| DatasetArchived              | Dataset entered archival lifecycle |

Events must include scope, identity, version, correlation information and authoritative execution timestamps.

### 25\. Observability

`diagnostics/` shall report actual operational measurements.

Required measurements include ingestion throughput, pipeline duration, processed and rejected records, duplicate counts, query latency, dataset freshness, checkpoint lag, backup size, verification duration, recovery time and failure rates.

An unavailable measurement must be represented as unavailable, not zero.

Logs, metrics and traces shall be emitted through Vimbai's existing or registered observability infrastructure.

### 26\. Testing and verification

The crate shall not be considered production-ready merely because its unit tests pass.

| Test category       | Required verification                         |
| ------------------- | --------------------------------------------- |
| Unit                | Individual domain invariants                  |
| Property-based      | Determinism and valid state transitions       |
| Integration         | Actual database and runtime providers         |
| Conformance         | Equivalent supported backend behaviour        |
| Concurrency         | Conflicting operations and publication races  |
| Distributed         | Delayed, duplicate and interrupted processing |
| Security            | Scope isolation and unauthorised access       |
| Recovery            | Power loss, corruption and interrupted writes |
| Backup              | Actual encrypted archive restoration          |
| Migration           | Legacy record compatibility                   |
| Financial precision | Exact monetary round trips                    |
| Scalability         | Large datasets and complete pagination        |
| Regression          | Preservation of valid existing behaviour      |

### 26.1 Mandatory failure scenarios

### 0/16

Acceptance scenarios verified

Power failure during dataset publication

Device shutdown during backup creation

Missing or revoked encryption key

Corrupted backup chunk

Missing incremental backup dependency

Concurrent publication of conflicting versions

Duplicate ingestion events

Out-of-order source changes

Interrupted schema migration

Database provider failure

Unauthorised cross-Book query

Expired authorisation during export

Insufficient storage during restore

Dataset containing more than 500 records

Monetary precision loss during transformation

Interrupted distributed execution

Engineering acceptance checklist. No tests are marked as passed because this design review did not execute them.

### 27\. Existing implementation migration

A separate V2 Data crate is unnecessary.

| Existing file | Migration destination                        |
| ------------- | -------------------------------------------- |
| backup.rs     | backup/mod.rs and specialised backup modules |
| pipelines.rs  | pipelines/mod.rs and execution modules       |
| warehouse.rs  | warehouse/mod.rs, loading and query modules  |
| lib.rs        | Expanded controlled public module interface  |
| Cargo.toml    | Verified workspace dependency expansion      |

Existing public entry points should remain available through compatibility façades during migration.

Legacy backup records must not be retrospectively classified as verified archives. Legacy pipeline runs must not be represented as evidence of actual data processing.

Historical simulated records should carry an explicit legacy or unverified execution classification.

### 28\. Implementation order

Development shall proceed dependency-first.

* Foundation and compatibility

    Typed contracts, invariants, error handling, existing record preservation and removal of unsafe numeric conversions.

* Persistence and ports

    Complete pagination, transactional contracts, provider capabilities and application integration.

* Catalog, schemas and datasets

    Versioned definitions, manifests, snapshots and publication.

* Ingestion and quality

    Actual ingestion, staging, validation, deduplication and reconciliation.

* Transformation and pipelines

    Executable plans, durable run histories and recovery.

* Warehouse and query

    Actual materialisation, exact queries and incremental refresh.

* Backup and restore

    Real archives, encryption integration, content verification and recovery drills.

* Governance and portability

    Retention, privacy, sovereignty, imports, exports and migrations.

* Concurrency and distributed operation

    Publication fencing, partitioned processing, federation and offline recovery.

* Production verification

    Security, performance, failure injection, backend conformance and end-to-end acceptance.

### 29\. Documentation requirements

Every source file, directory and nested directory shall have a corresponding design specification.

Each specification must define its purpose, ownership, exclusions, dependencies, public contracts, inputs, outputs, invariants, state transitions, failure semantics, concurrency guarantees, security obligations, resource behaviour, compatibility requirements, tests and freeze criteria.

No file shall be classified as implementation-ready while its authoritative ownership or required behaviour remains unresolved.

### 30\. Readiness assessment

| Capability                      | Verified current state              |
| ------------------------------- | ----------------------------------- |
| Crate existence                 | Verified                            |
| Safe Rust declaration           | Verified                            |
| Book-scoped metadata operations | Present                             |
| Backup metadata                 | Present                             |
| Actual backup creation          | Not implemented in inspected module |
| Actual restoration              | Not implemented in inspected module |
| Pipeline definitions            | Present                             |
| Actual ETL execution            | Not implemented in inspected module |
| Warehouse definitions           | Present                             |
| Actual warehouse queries        | Not implemented in inspected module |
| Complete pagination             | Requires correction                 |
| Distributed data management     | Not demonstrated                    |
| Production recovery             | Not demonstrated                    |
| End-to-end production readiness | Not established                     |

### 30.1 D4 freeze criteria

The design may be classified as D4 only after every proposed module has a sufficiently detailed implementation contract, applicable repository instructions have been reconciled, dependency interfaces have been verified and unresolved architectural decisions have been closed.

This comprehensive architecture is a foundation for D4, not a certification that D4 has already been achieved.

### 31\. Final architectural mandate

Vimbai Data shall become a sovereign, secure, exact, scalable, resilient and independently verifiable data management domain capable of operating across:

* Individuals, households and communities.

* Sole traders and companies.

* Financial institutions and multinational organisations.

* Governments and international organisations.

* Offline devices and self-hosted infrastructure.

* Distributed and federated environments.

It shall scale from small local datasets to billions of records through appropriate provider capabilities and deployment resources, without requiring a rewrite of its domain architecture.

Ledger Core remains the authoritative financial truth. Data manages the acquisition, organisation, preservation, movement, quality and accessibility of information without compromising that truth.



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 093 implementation handoff reconciliation.** Preserve original bytes, receipts, historical profile and isolated readback on restore. See [operation contracts](../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 087 implementation handoff reconciliation.** Use real archive-byte digest and disposable restore witness rather than completed metadata. See [operation contracts](../../../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 077 implementation handoff reconciliation.** Qualify backup using actual bytes and isolated restore; deployment success is independent of failure recovery and target-state correctness. See [operation contracts](../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 076 implementation handoff reconciliation.** Verify actual export/backup bytes under specific package kind; isolated read-only validation is not proof of complete restore or replication. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Restore verified archive bytes and exact proof reservations and dispositions in isolation without re-dispatch or billing side effects. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Restore actual lease/statement archive bytes and exact independent Ledger outcomes in isolation without payment or external fetch. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Verify original archive bytes plus posted allowance, AR, write-off and independent recovery lineage in isolation. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 072 implementation handoff reconciliation.** Verify actual bytes and isolated restore of overlapping originals, native aliases, correction chain and owner outcome evidence. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Reproduce exact archived physical and financial edges before claiming restoration; keep original scope and owner identity. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Verify actual bytes and isolated restore of both statements, valuation/fee evidence, cuts and outcomes without bank or provider actions. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Restoring bytes alone is insufficient: verify job, movement, quality and cost lineage in isolation before qualifying restored state. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Restore actual archive bytes, exact series and slot revisions, issued artifacts and original results without running live scheduler or sends. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Verify actual archive bytes and restore original deposit, allocation and refund edges plus owner outcomes in isolation. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Restore actual archive bytes, explicit relationship edges and per-owner cuts in isolation; absent member evidence cannot be inferred. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Verified isolated archive recovery must preserve bank, pledge, restriction and use evidence independently without reconstructing cash from report totals. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Isolated restore verifies actual bytes plus receipt, issue, amendment and posting evidence; do not regenerate missing lot identities by label. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Validate actual archive bytes and isolated restore of source lineage, opening receipt, control balances and writer fences. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Isolated restore verifies actual receipt bytes and lineage before declaring evidence complete; never fetch remote OCR as a recovery fallback. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Isolated restore verifies bytes and exact fences, source cuts, issued edition digests and original operation outcomes. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Managed storage lifecycle is a separate policy; neither plan lapse, device state nor catalog rollback revokes local keys or records. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Isolated restoral must reproduce retired, posted and settled states separately with backup bytes and original lineage. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Recover Payroll, Accounting and payment evidence at a named cut in isolation; verify actual archive bytes and restrict restored access. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Certified restore requires actual archive bytes and closed evidence lineage across receipt, quote, allocation, period and owner outcomes. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Restore journal, projections, operation outcomes and funding fences at one cut; verify actual archive bytes and isolated replay. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Verify archives and isolated restore against original settlement and later partial dispute cuts; recovery cannot invent a debit, resale, posting or provider action. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Restore independently qualified cash, provider and bank evidence by frozen cut, without reinjecting callbacks or triggering a disbursement. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Restore exact earlier and later cuts, original evidence and committed consumption without rerunning AP or bank actions. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Restore as-of physical/held/available values and original issue proofs without rerunning fulfillment or carrier requests. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Test isolate-restore at in-transit and partially received cuts. Restore must reproduce original outstanding capacity without redispatch. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Archive byte integrity, isolated restore and attendance of every required movement/cut proof are independent of the backup identity digest. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Recover frozen cross-owner cuts and receipt consumption without re-receiving or reposting. Independently prove bytes and isolated restore. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Differentiate backup metadata, actual byte custody, isolated restore and portable logical exchange. Backup identity SHA-256 is not the archive digest. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Prove archive bytes plus isolated restore and exact owner readback to qualify a month packet, not merely backup metadata or identity hash. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Archive integrity and readback qualify the exact historical snapshot, not accounting-period effects. Actual bytes, isolated restoration, continuity and owning receipts must be proved separately before promotion. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** For backup and restoration, separate signed/custodied actual archive bytes, isolated target readback and eligibility for active promotion. Omitted bytes, unavailable partitions and scoped restored receipts stop readiness. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Record independently three different proofs: matching archive bytes, a successful isolated restore and exact owning-state readback at an identified cut. Restored totals alone, a job state and a source metadata hash cannot qualify activation; retain the old source authority if any required suffix is missing. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 042 reconciliation.** Added 7 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Pinned backup metadata is not archive-byte integrity or proof of restoration. Qualify actual bytes, isolated restore and verified readback independently. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.

**Batch 102 reconciliation.** Completed archive metadata does not qualify restore or recovery; bind byte integrity and isolated readback to exact cut. See [depth review](../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md).

**Batch 110 reconciliation.** Separate metadata from authentic actual archive bytes and matching isolated semantic readback. See [depth review](../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md).


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns dataset definition, transformations and qualified source coverage.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/domains/data/src/warehouse.rs:60` (`pub fn dimensions(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {`): The warehouse module offers dimension collection lookup independent of stored facts and queries.

Revision 76 source evidence: Pinned source rust/crates/domains/data/DATA-DESIGN.md (blob fb6ec8b69f7d8579dd06f881c144f0e981609658): The master retains legacy warehouse and simulated pipeline paths and proposes specialized owned execution modules.

Required behavior: Separate recorded query from actual run and qualified empty result. Verify isolated load scope and lineage.

Revision 42 source observation at 2187ba166dcc (blob fb6ec8b69f7d8579dd06f881c144f0e981609658): Data exports warehouse, backup and pipeline compatibility modules.
Proposed protected behavior: Each published dataset edition binds verified source coverage, transformation revision and precise cut; no authority inferred from an ETL status.

Reconciliation rule: Retain dimension identity and edition in warehouse read metadata, and keep fact references and query coverage independently qualified.

# Integration

```text
authorized source evidence and policy cut
   ↓
dataset definition, transformations and qualified source coverage
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible datasets, rows or editions. Apply explicit work and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Read two mock dimension entries with equal label and different IDs; keep both and leave fact coverage unresolved without independently retrieved fact records.

Proposed acceptance IDs AR05, AR06, AR07, AR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

AR76-01 (NotRun): Query with no authorized matching rows, an unimplemented source, and a verified measured zero in three passes. Expected: Distinct Empty, NotRun/Unsupported and ObservedZero outcomes; no fabricated dataframe or amount. AR76-14 (NotRun): A migration preserves dimensions and row counts but changes account mapping, snapshot reference or publication audience. Expected: Block activation from exact identity/link comparison despite numerically equal totals. AR76-15 (NotRun): Report generation exceeds memory/work budget, then resumes under a changed source cut. Expected: No partial artifact qualifies as generated. Resume only against the same durable identity/cut, or explicitly restart as new edition.


---

[Original pinned companion retained verbatim above.]

---

## Revision 42: staged datasets, completeness and promotion

**Data contract.** SourceCut binds Book, dataset family, immutable cut vector per authoritative source, expected partitions and dimensions, actor and policy cut. A qualified SourceReceipt confirms the source revision and interval coverage; all partitions must be independently covered. Track counts, digests and expected checkpoints but do not substitute totals for coverage. Canonical source row key includes source namespace, stable ID and business revision; identical bytes deduplicate, conflicting bytes quarantine and block promotion. Missing, null, invalid, withheld, exact zero and empty executed result have distinct types. Cross-source aggregates reconcile their keys and units with explicit output basis; never invent FX. Pure transform records algorithm revision and rejects including reason class, identifier and auditable exact input placement.

**State.** Define → Admit → Stage → Verify → Promote is monotone per edition. Preserve empty-definition legacy runs but label NotRun; only a verified complete scan may prove empty. Staging is inaccessible as a published snapshot and never writes source systems. A checkpoint pins immutable source vector, accepted IDs/range, immutable staging parent and schema. Use safe atomic promotion with owner-receipt; compare expected active edition and update pointer only after verifying chunks/digests and tombstones. On lost reply check original operation and digest before resuming; cancellation cannot erase committed editions. Backpressure returns bounded continuation and releases resources. Stale rights block resume or output, even if earlier input was allowed.

**Restore and proof.** Restore actual archive bytes to an isolated environment, verify digests and qualified source cut readbacks, ensure original committed operation IDs survive, and require separate writer activation. Historical descriptions, simulated row counts and identity digests remain as evidence about what the old service recorded, not proof of data content. AR05–AR09 are proposed fixtures.


### Revision 76: Qualified query and report evidence

Pinned source rust/crates/domains/data/DATA-DESIGN.md (blob fb6ec8b69f7d8579dd06f881c144f0e981609658): The master retains legacy warehouse and simulated pipeline paths and proposes specialized owned execution modules.

Proposed: Separate recorded query from actual run and qualified empty result. Verify isolated load scope and lineage.

Acceptance: AR76-01 (NotRun): Query with no authorized matching rows, an unimplemented source, and a verified measured zero in three passes. Expected: Distinct Empty, NotRun/Unsupported and ObservedZero outcomes; no fabricated dataframe or amount. AR76-14 (NotRun): A migration preserves dimensions and row counts but changes account mapping, snapshot reference or publication audience. Expected: Block activation from exact identity/link comparison despite numerically equal totals. AR76-15 (NotRun): Report generation exceeds memory/work budget, then resumes under a changed source cut. Expected: No partial artifact qualifies as generated. Resume only against the same durable identity/cut, or explicitly restart as new edition.

### Revision 76: Qualified data load and query protocol

The legacy warehouse endpoint records a query with an empty results array; it does not aggregate. Preserve this compatibility shape without claiming it proves a measured zero or complete empty population. A qualified provider must separately identify exact scope, schema, snapshot, plan, query execution outcome, completeness and evidence. Verify authoritative links with both canonical record and scope IDs. Keep partial loads staged; activate by qualified receipt, never by observed row counts or matching totals alone.

## Rev176: Data file-level implementation readiness

The pinned map contains 425 Rust paths. This overlay adds 399 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](DATA-ACCEPTANCE-176.md) documents the qualified boundary; new acceptance is NotRun. Existing source and prior designs stay unchanged.

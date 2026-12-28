**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI DATABASE ADAPTER — COMPREHENSIVE SYSTEM DESIGN

Target directory: `rust/crates/adapters/database/` Existing Cargo package: `vimbai_store` Architectural layer: Infrastructure adapters Design strategy: Expand, restructure and strengthen the existing implementation Target design readiness: D4 Implementation language: Safe Rust Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai)

### PART I — Repository inspection

### 1\. Verified repository baseline

I accessed the Vimbai repository through the Repository Manager and inspected the database adapter directory at commit:

```text
1b6e3ffeec15e9a4417b86227861241b64267dac
```

Unlike some of the proposed domain crates, the Database adapter already contains a substantial implementation. It must be expanded rather than replaced with an unrelated database architecture.

### 2\. Existing directory structure

The following structure was returned directly from the repository:

```text
rust/crates/adapters/database/
├── Cargo.toml
├── src/
│   ├── amounts.rs
│   ├── choose.rs
│   ├── columns.rs
│   ├── dump.rs
│   ├── fake.rs
│   ├── file.rs
│   ├── lib.rs
│   ├── migrations.rs
│   ├── neo4j_client.rs
│   ├── postgres.rs
│   ├── query.rs
│   ├── read.rs
│   ├── shared.rs
│   ├── sqlite.rs
│   └── write.rs
│
└── tests/
    ├── conformance/
    │   └── mod.rs
    ├── doors.rs
    ├── every_store_keeps_the_same_rules.rs
    ├── journal_append.rs
    ├── postgres_store.rs
    ├── shared_rows_on_disk.rs
    ├── sqlite_store.rs
    └── swap.rs
```

Existing Rust source files

### 16

Existing test files

### 8

Existing source size

### 355 KB

Existing lib.rs alone

### 140 KB

The size and responsibilities of `lib.rs`, `sqlite.rs`, `postgres.rs` and `fake.rs` make modular restructuring particularly important.

### 3\. Existing dependencies

The actual `Cargo.toml` declares:

| Dependency          | Existing purpose                            |
| ------------------- | ------------------------------------------- |
| neo4j 0.2           | Graph database connectivity                 |
| rusqlite 0.42.0     | Embedded SQLite with bundled native library |
| postgres 0.19       | PostgreSQL connectivity                     |
| vimbai_common       | Shared types and primitives                 |
| vimbai-ledger-core  | Authoritative ledger rules                  |
| serde               | Serialization                               |
| serde_json          | Record representation                       |
| tempfile            | Test infrastructure                         |
| vimbai_test_support | Shared verification infrastructure          |

The package name `vimbai_store` should be preserved to avoid unnecessary changes across existing consumers.

The existing package description focuses on Neo4j, although the crate now supports additional storage backends. Its description should be updated to reflect its broader responsibility.

### 4\. Existing architectural foundations

The inspected source establishes several important foundations:

* A common `Graph` abstraction through which service crates access persistence.

* `BookScope`, carrying user identity, Book identity and an optional pagination cursor.

* Record types represented through labels and ownership relationships.

* Parameterised database operations.

* SQLite as an embedded transactional store.

* PostgreSQL as a deployment-oriented transactional store.

* Shared migration planning.

* Exact monetary values represented as strings.

* Transactional journal persistence.

* Book-level coordination in PostgreSQL.

* Semantic storage operations rather than unrestricted backend-specific statements.

* Existing cross-backend conformance tests.

These foundations shall be retained and strengthened.

### 5\. Additional verified implementation details

Further source inspection establishes the following:

| Existing file   | Current responsibility                                            |
| --------------- | ----------------------------------------------------------------- |
| amounts.rs      | Reading and serializing monetary amounts                          |
| choose.rs       | Centralised deployment database selection                         |
| columns.rs      | Shared database column and property utilities                     |
| dump.rs         | Database portability                                              |
| fake.rs         | Test database implementation                                      |
| file.rs         | File-based persistence                                            |
| lib.rs          | Core storage contracts, record definitions and storage operations |
| migrations.rs   | Shared schema migration planning                                  |
| neo4j_client.rs | Neo4j connectivity                                                |
| postgres.rs     | PostgreSQL persistence                                            |
| query.rs        | Query-related functionality                                       |
| read.rs         | Shared record-reading helpers                                     |
| shared.rs       | Book-owned shared records                                         |
| sqlite.rs       | Embedded SQLite persistence                                       |
| write.rs        | Shared record-writing helpers                                     |

### 5.1 Database selection

The existing `choose.rs` explicitly establishes PostgreSQL as the deployment database under ADR-007.

It uses:

```text
VIMBAI_POSTGRES_URL
```

There is no automatic deployment fallback to Neo4j or another database.

Neo4j is retained for migration purposes through `vimbai-store-move`.

This architectural decision shall be preserved unless formally superseded by another ADR.

### 5.2 Existing shared Book persistence

The existing implementation distinguishes:

* Person-owned records scoped by `user_id` and `book_id`.

* Shared records scoped by `book_id`.

The current `SharedRecords` implementation explicitly requires callers to establish membership before accessing shared records.

The database adapter must strengthen this boundary without creating a competing membership or security engine.

### 6\. Identified weaknesses and architectural risks

These findings arise from the inspected source. They are not a complete security or correctness audit.

| Finding                                                            | Required improvement                                                             |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------------- |
| Monetary numeric input passes through as_f64()                     | Preserve exact decimal input without binary floating-point conversion            |
| Some numeric conversion failures fall back to zero                 | Reject invalid financial values rather than silently substituting zero           |
| Missing stored amounts may become zero                             | Distinguish absent, optional, invalid and genuinely zero values                  |
| Shared record access relies on prior caller checks                 | Require validated, appropriately scoped authority at the persistence boundary    |
| PostgreSQL source imports NoTls                                    | Verify actual connection paths and require protected production transport        |
| Negative schema versions are treated as an initial migration state | Treat invalid schema metadata as corruption or an explicit recovery condition    |
| SQLite record primary key is (kind, id)                            | Verify cross-Book identity uniqueness and collision isolation                    |
| SQLite edge identity uses endpoint IDs and relationship label      | Verify that relationship operations cannot cross unauthorised scopes             |
| PostgreSQL imports financial-specific helper functions             | Reconcile financial rule ownership with Ledger Core and domain crates            |
| lib.rs contains approximately 140 KB of source                     | Extract cohesive modules while preserving public compatibility                   |
| SQLite and PostgreSQL each contain substantial implementations     | Establish shared semantic conformance and prevent backend behavioural divergence |
| Write helpers can fill missing response fields from request data   | Distinguish persisted facts from echoed request fields                           |

The existence of transaction-related code and tests is encouraging, but it does not independently establish that every transaction is atomic, durable, secure and recoverable.

### PART II — Institutional purpose

### 7\. What Vimbai Database shall become

Vimbai Database shall become the universal persistence infrastructure supporting every Vimbai component.

It shall provide:

* Durable record storage.

* Exact monetary persistence.

* Transactional operations.

* Concurrent access.

* Database isolation.

* Secure scoped persistence.

* Historical record preservation.

* Efficient retrieval.

* Schema evolution.

* Independent verification.

* Database portability.

* Backup and restoration.

* Failure recovery.

* Embedded and distributed deployment support.

It shall support the entire Vimbai architecture, from a single offline mobile device to distributed organisations managing substantial financial and operational datasets.

It must not become another accounting engine, ledger engine, security engine or application runtime.

### 8\. Architectural position

Accounting

Inventory

Transport

Catalogue

Treasury

Documents

Books

Identity

Other domains

Application orchestration

Ledger CoreFinancial invariants

SecurityAuthoritative security decisions

### VIMBAI DATABASE

Transactions

Records

Relationships

Queries

Isolation

Concurrency

Migrations

Durability

Recovery

Portability

Verification

Resources

SQLiteEmbedded operation

PostgreSQLDeployment operation

Neo4jLegacy migration

File / FakeCompatibility and testing

### PART III — Responsibility boundaries

### 9\. Authoritative ownership

| Component         | Responsibility                                                           |
| ----------------- | ------------------------------------------------------------------------ |
| Database          | Physical persistence, storage transactions and retrieval                 |
| Ledger Core       | Financial commitment rules, balancing, reversals and financial integrity |
| Ledger Services   | Ledger-derived queries and financial reconciliation                      |
| Accounting        | Recognition, measurement and accounting treatment                        |
| Common            | Exact money, units, identifiers and shared primitives                    |
| Security          | Security policies, cryptographic policies and security decisions         |
| RBAC/ABAC         | Authorisation evaluation                                                 |
| Platform Identity | Authentication                                                           |
| Domain Identity   | Economic and legal identities                                            |
| Tenancy           | Organisation and Book access authority                                   |
| Books             | Book lifecycle and encrypted container composition                       |
| Documents         | Document semantics, lifecycle and representation                         |
| Inventory         | Physical stock invariants and movements                                  |
| Catalogue         | Product and service definitions                                          |
| Transport         | Transportation operations                                                |
| Runtime           | Execution, scheduling and resource coordination                          |
| Offline Sync      | Replication and synchronisation protocols                                |
| Events            | Event semantics distribution and publication                             |
| Cache             | General application caching                                              |
| Data              | Data governance and domain-level data processing                         |
| Audit             | Independent audit assessment                                             |
| Compliance        | Regulatory requirements                                                  |
| Integrations      | External connectivity and system exchange                                |
| Wire              | Published serialization contracts                                        |
| Gateway           | API transport and request routing                                        |
| Application       | Cross-component orchestration                                            |

### 10\. Database non-responsibilities

The Database adapter shall not implement independent versions of:

```text
Double-entry accounting
Financial recognition
Ledger hash-chain algorithms
Financial valuation
Tax calculations
Actuarial calculations
Inventory valuation methods
Product pricing
Payroll calculations
Identity verification
Security policy evaluation
RBAC or ABAC
Document rendering
OCR or multimodal extraction
Book encryption formats
Replication conflict-resolution policies
General workflow engines
General scheduling engines
Financial reporting calculations
Money transfer networks
```

Database may enforce storage constraints required by these components, but the underlying business rules must remain with their authoritative owners.

### PART IV — Complete root structure

### 11\. Proposed expanded crate

```text
rust/crates/adapters/database/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── DATABASE-DESIGN.md
├── DATABASE-CONTRACT.md
│
├── src/
├── docs/
├── contracts/
├── specifications/
├── schemas/
├── migrations/
├── configuration/
├── fixtures/
├── tests/
├── benches/
├── examples/
└── tools/
```

The existing package shall remain `vimbai_store`.

A new competing database crate shall not be created.

### 12\. Existing source migration strategy

| Existing file   | Proposed destination                           |
| --------------- | ---------------------------------------------- |
| lib.rs          | Public facade and extracted semantic contracts |
| amounts.rs      | encoding/monetary/                             |
| choose.rs       | configuration/selection/                       |
| columns.rs      | schema/columns/                                |
| dump.rs         | portability/                                   |
| fake.rs         | backends/fake/                                 |
| file.rs         | backends/file/                                 |
| migrations.rs   | migration/                                     |
| neo4j_client.rs | backends/neo4j/                                |
| postgres.rs     | backends/postgres/                             |
| query.rs        | queries/                                       |
| read.rs         | records/read/ and compatibility helpers        |
| shared.rs       | scoping/shared/                                |
| sqlite.rs       | backends/sqlite/                               |
| write.rs        | records/write/                                 |

Existing public modules may remain as compatibility facades until all consumers have migrated.

There must not be two authoritative implementations of the same operation.

### PART V — Database foundations

### 13\. Canonical foundations

```text
src/
├── lib.rs
│
├── foundation/
│   ├── mod.rs
│   ├── store_identity.rs
│   ├── store_instance.rs
│   ├── backend_identity.rs
│   ├── record_identity.rs
│   ├── transaction_identity.rs
│   ├── operation_identity.rs
│   ├── relationship_identity.rs
│   ├── schema_identity.rs
│   ├── revision.rs
│   ├── sequence.rs
│   ├── checkpoint.rs
│   ├── temporal_context.rs
│   └── invariants.rs
│
├── contracts/
│   ├── mod.rs
│   ├── graph.rs
│   ├── record_store.rs
│   ├── relationship_store.rs
│   ├── transaction_store.rs
│   ├── query_store.rs
│   ├── snapshot_store.rs
│   ├── migration_store.rs
│   ├── backup_store.rs
│   ├── streaming_store.rs
│   ├── capability_contract.rs
│   └── conformance_contract.rs
│
└── capabilities/
    ├── mod.rs
    ├── backend_capability.rs
    ├── capability_registry.rs
    ├── capability_negotiation.rs
    ├── transaction_capability.rs
    ├── isolation_capability.rs
    ├── streaming_capability.rs
    ├── recovery_capability.rs
    └── capability_validation.rs
```

The existing `Graph` contract shall be expanded or decomposed carefully, without requiring every backend to emulate unsupported functionality.

A backend must explicitly declare its capabilities.

It must never claim to support atomic transactions, durable commitments or isolation guarantees that it cannot provide.

### PART VI — Database backend architecture

### 14\. Backend structure

```text
src/backends/
├── mod.rs
├── backend.rs
├── backend_registry.rs
├── backend_factory.rs
├── backend_capabilities.rs
├── backend_lifecycle.rs
├── backend_validation.rs
│
├── sqlite/
├── postgres/
├── neo4j/
├── file/
└── fake/
```

### 15\. Backend positioning

| Backend    | Intended role                                   |
| ---------- | ----------------------------------------------- |
| SQLite     | Embedded, mobile, desktop and local runtime     |
| PostgreSQL | Server, self-hosted and enterprise deployment   |
| Neo4j      | Existing data compatibility and migration       |
| File       | Legacy portability and controlled compatibility |
| Fake       | Deterministic testing                           |

Additional database backends may be introduced only through an approved architectural decision and complete conformance verification.

Supporting another database shall not require rewriting Accounting, Inventory, Transport, Documents or other domains.

### PART VII — SQLite

### 16\. Comprehensive embedded backend

```text
src/backends/sqlite/
├── mod.rs
├── backend.rs
├── configuration.rs
├── capabilities.rs
├── connection.rs
├── connection_factory.rs
├── lifecycle.rs
│
├── schema/
│   ├── mod.rs
│   ├── records.rs
│   ├── relationships.rs
│   ├── indexes.rs
│   ├── constraints.rs
│   ├── metadata.rs
│   ├── migrations.rs
│   └── verification.rs
│
├── transactions/
│   ├── mod.rs
│   ├── read_transaction.rs
│   ├── write_transaction.rs
│   ├── immediate_transaction.rs
│   ├── savepoint.rs
│   ├── commit.rs
│   ├── rollback.rs
│   ├── busy_handling.rs
│   └── transaction_verification.rs
│
├── records/
│   ├── mod.rs
│   ├── insert.rs
│   ├── update.rs
│   ├── conditional_update.rs
│   ├── read.rs
│   ├── delete.rs
│   ├── batch.rs
│   └── pagination.rs
│
├── relationships/
│   ├── mod.rs
│   ├── insert.rs
│   ├── read.rs
│   ├── delete.rs
│   └── traversal.rs
│
├── concurrency/
│   ├── mod.rs
│   ├── writer_coordination.rs
│   ├── reader_coordination.rs
│   ├── contention.rs
│   ├── revision_guard.rs
│   └── concurrency_verification.rs
│
├── wal/
│   ├── mod.rs
│   ├── configuration.rs
│   ├── checkpoint.rs
│   ├── checkpoint_policy.rs
│   ├── wal_monitoring.rs
│   └── wal_recovery.rs
│
├── journal_persistence/
│   ├── mod.rs
│   ├── append.rs
│   ├── predecessor_guard.rs
│   ├── posting_identity_guard.rs
│   ├── account_reference_guard.rs
│   └── commitment_receipt.rs
│
├── maintenance/
│   ├── mod.rs
│   ├── integrity_check.rs
│   ├── index_maintenance.rs
│   ├── statistics.rs
│   ├── vacuum.rs
│   └── maintenance_policy.rs
│
├── backup/
│   ├── mod.rs
│   ├── online_backup.rs
│   ├── snapshot.rs
│   ├── restoration.rs
│   └── verification.rs
│
├── resources/
│   ├── mod.rs
│   ├── memory_budget.rs
│   ├── page_cache.rs
│   ├── disk_budget.rs
│   └── connection_budget.rs
│
├── security_binding.rs
├── diagnostics.rs
├── errors.rs
└── compatibility.rs
```

### 17\. SQLite operational requirements

SQLite shall support:

* Offline operation without an internet connection.

* Atomic multi-record transactions.

* Crash-safe persistence under documented filesystem assumptions.

* Concurrent readers and coordinated writers.

* Appropriate write-ahead logging configuration.

* Consistent snapshots.

* Indexed Book-scoped queries.

* Incremental retrieval.

* Database integrity checking.

* Safe online backups.

* Resource-constrained devices.

SQLite's single-writer characteristics must be respected.

The adapter shall not pretend that SQLite provides PostgreSQL-style concurrent row-level writers.

### 18\. Mobile and low-resource operation

SQLite must remain usable under:

| Condition                 | Required behaviour                          |
| ------------------------- | ------------------------------------------- |
| Limited RAM               | Bounded memory consumption                  |
| Limited storage           | Explicit storage exhaustion handling        |
| Battery-powered operation | Configurable maintenance scheduling         |
| Sudden power loss         | Recoverable committed transactions          |
| Application termination   | Transaction rollback or verified commitment |
| Intermittent connectivity | Independent local persistence               |
| Large Books               | Indexed, paginated and streaming access     |
| Multiple local processes  | Correct database locking                    |
| Interrupted maintenance   | Recoverable maintenance state               |

Maintenance operations must not compromise financial durability merely to reduce battery consumption.

### PART VIII — PostgreSQL

### 19\. Comprehensive deployment backend

```text
src/backends/postgres/
├── mod.rs
├── backend.rs
├── configuration.rs
├── capabilities.rs
├── connection.rs
├── connection_factory.rs
├── lifecycle.rs
│
├── pool/
│   ├── mod.rs
│   ├── pool_configuration.rs
│   ├── connection_pool.rs
│   ├── connection_checkout.rs
│   ├── connection_return.rs
│   ├── connection_validation.rs
│   ├── connection_replacement.rs
│   ├── pool_timeout.rs
│   └── pool_metrics.rs
│
├── schema/
│   ├── mod.rs
│   ├── records.rs
│   ├── relationships.rs
│   ├── indexes.rs
│   ├── constraints.rs
│   ├── metadata.rs
│   ├── migrations.rs
│   ├── partitioning.rs
│   └── verification.rs
│
├── transactions/
│   ├── mod.rs
│   ├── read_transaction.rs
│   ├── write_transaction.rs
│   ├── serializable_transaction.rs
│   ├── repeatable_read.rs
│   ├── savepoint.rs
│   ├── commit.rs
│   ├── rollback.rs
│   ├── serialization_failure.rs
│   └── transaction_verification.rs
│
├── locking/
│   ├── mod.rs
│   ├── row_lock.rs
│   ├── book_lock.rs
│   ├── advisory_lock_binding.rs
│   ├── lock_ordering.rs
│   ├── lock_timeout.rs
│   ├── deadlock_detection.rs
│   └── lock_verification.rs
│
├── records/
│   ├── mod.rs
│   ├── insert.rs
│   ├── update.rs
│   ├── conditional_update.rs
│   ├── read.rs
│   ├── delete.rs
│   ├── batch.rs
│   └── pagination.rs
│
├── relationships/
│   ├── mod.rs
│   ├── insert.rs
│   ├── read.rs
│   ├── delete.rs
│   └── traversal.rs
│
├── journal_persistence/
│   ├── mod.rs
│   ├── append.rs
│   ├── book_coordination.rs
│   ├── predecessor_guard.rs
│   ├── posting_identity_guard.rs
│   ├── account_reference_guard.rs
│   └── commitment_receipt.rs
│
├── replication_binding/
│   ├── mod.rs
│   ├── primary_reference.rs
│   ├── replica_reference.rs
│   ├── replication_position.rs
│   ├── replication_lag.rs
│   ├── read_consistency.rs
│   └── failover_binding.rs
│
├── maintenance/
│   ├── mod.rs
│   ├── vacuum_binding.rs
│   ├── statistics.rs
│   ├── index_maintenance.rs
│   ├── partition_maintenance.rs
│   └── maintenance_verification.rs
│
├── backup/
│   ├── mod.rs
│   ├── logical_backup.rs
│   ├── physical_backup_binding.rs
│   ├── wal_archive_binding.rs
│   ├── point_in_time_recovery.rs
│   └── restoration_verification.rs
│
├── transport_security/
│   ├── mod.rs
│   ├── tls_binding.rs
│   ├── certificate_validation.rs
│   ├── server_identity_validation.rs
│   └── credential_binding.rs
│
├── diagnostics.rs
├── errors.rs
└── compatibility.rs
```

### 20\. PostgreSQL guarantees

PostgreSQL shall support:

* Concurrent transactions across Books.

* Book-level coordination where financial consistency requires it.

* Atomic record and relationship persistence.

* Transactional journal append.

* Configurable connection pools.

* Bounded connection waiting.

* Deadlock handling.

* Serializable transaction support.

* Consistent read snapshots.

* High-availability deployment integration.

* Read replica integration.

* Point-in-time recovery integration.

* Database transport encryption.

* Large-scale storage partitioning.

A connection pool shall not block indefinitely without cancellation, deadlines or operational visibility.

PostgreSQL replication, failover and physical backup facilities should be reused rather than recreated in Rust.

### PART IX — Legacy and test backends

### 21\. Neo4j compatibility

```text
src/backends/neo4j/
├── mod.rs
├── legacy_backend.rs
├── connection.rs
├── configuration.rs
├── legacy_schema.rs
├── cypher_binding.rs
├── parameter_binding.rs
├── legacy_record_reader.rs
├── legacy_relationship_reader.rs
├── legacy_export.rs
├── migration_source.rs
├── compatibility.rs
└── diagnostics.rs
```

Neo4j shall retain the capabilities required for supported historical migration and compatibility.

It shall not silently become the deployment database again.

### 22\. File-based compatibility

```text
src/backends/file/
├── mod.rs
├── legacy_file_backend.rs
├── file_format.rs
├── file_reader.rs
├── file_writer.rs
├── atomic_replace.rs
├── filesystem_binding.rs
├── file_locking.rs
├── integrity_verification.rs
├── interrupted_write_recovery.rs
├── migration_source.rs
└── compatibility.rs
```

The file backend must explicitly declare its limitations.

Atomic file replacement is not automatically equivalent to a complete transactional database with independently verified durability.

### 23\. Fake database

```text
src/backends/fake/
├── mod.rs
├── fake_backend.rs
├── scripted_response.rs
├── operation_recorder.rs
├── deterministic_state.rs
├── transaction_simulation.rs
├── conflict_simulation.rs
├── failure_simulation.rs
├── recovery_simulation.rs
└── conformance_binding.rs
```

The fake backend shall support testing of service crates without requiring a running database.

Passing fake-backend tests must not substitute for real SQLite and PostgreSQL verification.

### PART X — Configuration

### 24\. Centralised database configuration

```text
src/configuration/
├── mod.rs
├── database_configuration.rs
├── configuration_schema.rs
├── configuration_revision.rs
├── configuration_validation.rs
│
├── selection/
│   ├── mod.rs
│   ├── deployment_selection.rs
│   ├── local_selection.rs
│   ├── migration_selection.rs
│   └── backend_selection_validation.rs
│
├── sources/
│   ├── mod.rs
│   ├── environment.rs
│   ├── configuration_file.rs
│   ├── deployment_binding.rs
│   └── secret_reference.rs
│
├── policies/
│   ├── mod.rs
│   ├── durability_policy.rs
│   ├── isolation_policy.rs
│   ├── connection_policy.rs
│   ├── maintenance_policy.rs
│   └── resource_policy.rs
│
└── compatibility/
    ├── mod.rs
    ├── legacy_environment.rs
    └── configuration_migration.rs
```

Every Vimbai executable must obtain database configuration through the same authoritative selection contract.

This includes the API server, worker, local runtime, sync server and migration utilities.

No component may silently open a different database because its preferred database is unavailable.

### PART XI — Record persistence

### 25\. Canonical record model

```text
src/records/
├── mod.rs
├── record.rs
├── record_kind.rs
├── record_key.rs
├── record_scope.rs
├── record_metadata.rs
├── record_revision.rs
├── record_registry.rs
├── record_schema_binding.rs
│
├── read/
│   ├── mod.rs
│   ├── get.rs
│   ├── find.rs
│   ├── list.rs
│   ├── exists.rs
│   ├── count.rs
│   ├── snapshot_read.rs
│   └── read_receipt.rs
│
├── write/
│   ├── mod.rs
│   ├── create.rs
│   ├── insert.rs
│   ├── update.rs
│   ├── replace.rs
│   ├── patch.rs
│   ├── conditional_update.rs
│   ├── upsert.rs
│   └── write_receipt.rs
│
├── deletion/
│   ├── mod.rs
│   ├── deletion_request.rs
│   ├── deletion_eligibility.rs
│   ├── tombstone.rs
│   ├── soft_delete.rs
│   ├── physical_delete.rs
│   └── deletion_receipt.rs
│
├── batch/
│   ├── mod.rs
│   ├── batch_read.rs
│   ├── batch_insert.rs
│   ├── batch_update.rs
│   ├── batch_delete.rs
│   └── batch_receipt.rs
│
└── validation/
    ├── mod.rs
    ├── identity_validation.rs
    ├── scope_validation.rs
    ├── revision_validation.rs
    ├── schema_validation_binding.rs
    └── record_integrity.rs
```

Record kinds shall identify their authoritative component, schema revision, scope requirements and mutation constraints.

Adding a new domain must not require modifying numerous database algorithms.

### PART XII — Record registration

### 26\. Extensible record catalogue

```text
src/registry/
├── mod.rs
├── record_kind_registry.rs
├── relationship_kind_registry.rs
├── schema_registry.rs
├── component_registry.rs
├── storage_contract_registry.rs
├── migration_registry.rs
├── registry_revision.rs
├── registry_validation.rs
└── compatibility.rs
```

Each domain shall publish its storage requirements through an approved contract.

The database shall register and validate those requirements.

For example:

| Domain     | Record families                                      |
| ---------- | ---------------------------------------------------- |
| Inventory  | Stock movements, positions, reservations and batches |
| Transport  | Trips, vehicle operations and transport commitments  |
| Catalogue  | Products, services and variants                      |
| Documents  | Document metadata and content references             |
| Books      | Book definitions and component references            |
| Identity   | Authoritative identity records                       |
| Accounting | Accounting operation records                         |
| Ledger     | Authoritative financial commitments                  |

These record families are illustrative target contracts, not claims that every listed domain is currently implemented.

The database shall not contain each domain's business model.

### PART XIII — Relationships

### 27\. Semantic relationship persistence

```text
src/relationships/
├── mod.rs
├── relationship.rs
├── relationship_kind.rs
├── relationship_key.rs
├── relationship_scope.rs
├── relationship_metadata.rs
├── relationship_revision.rs
│
├── operations/
│   ├── mod.rs
│   ├── create.rs
│   ├── read.rs
│   ├── update.rs
│   ├── delete.rs
│   └── conditional_create.rs
│
├── traversal/
│   ├── mod.rs
│   ├── incoming.rs
│   ├── outgoing.rs
│   ├── bounded_traversal.rs
│   ├── path_query.rs
│   └── traversal_cursor.rs
│
└── integrity/
    ├── mod.rs
    ├── endpoint_validation.rs
    ├── scope_validation.rs
    ├── uniqueness_validation.rs
    ├── orphan_detection.rs
    └── relationship_verification.rs
```

Relationships must preserve their meaning across SQLite, PostgreSQL and supported legacy imports.

A relationship shall not provide a way to bypass Book or tenant isolation.

Cross-Book references shall require explicit contracts and authorised scope.

### PART XIV — Scoping and isolation

### 28\. Book and tenant persistence

```text
src/scoping/
├── mod.rs
├── storage_scope.rs
├── scope_identity.rs
├── scope_kind.rs
├── scope_validation.rs
├── scope_binding.rs
│
├── personal/
│   ├── mod.rs
│   ├── personal_scope.rs
│   └── personal_record_binding.rs
│
├── shared/
│   ├── mod.rs
│   ├── shared_book_scope.rs
│   ├── shared_records.rs
│   └── shared_record_binding.rs
│
├── organisation/
│   ├── mod.rs
│   ├── organisation_scope.rs
│   ├── organisation_book_binding.rs
│   └── organisation_record_binding.rs
│
├── global/
│   ├── mod.rs
│   ├── global_reference_scope.rs
│   └── global_record_binding.rs
│
└── enforcement/
    ├── mod.rs
    ├── read_scope_guard.rs
    ├── write_scope_guard.rs
    ├── relationship_scope_guard.rs
    ├── transaction_scope_guard.rs
    ├── snapshot_scope_guard.rs
    └── export_scope_guard.rs
```

The existing `BookScope` and `SharedRecords` contracts shall be preserved during migration.

However, the canonical model must distinguish:

* The authenticated actor.

* The authoritative tenant.

* The Book owning the record.

* The record's actual owner.

* The actor's validated access authority.

* The operation's permitted scope.

These are not interchangeable concepts.

### 29\. Storage authority model

Platform Identity — authenticated principal

Tenancy — organisation and Book authority

Security and access control — authorised operation

Validated storage scope

Database transaction and scope enforcement

The Database adapter shall consume authoritative evidence rather than determine membership, roles or permissions independently.

### PART XV — Exact data representation

### 30\. Canonical encoding

```text
src/encoding/
├── mod.rs
├── encoding_context.rs
├── encoding_revision.rs
├── canonical_binding.rs
│
├── monetary/
│   ├── mod.rs
│   ├── money_binding.rs
│   ├── decimal_encoding.rs
│   ├── decimal_decoding.rs
│   ├── legacy_numeric_conversion.rs
│   ├── currency_reference.rs
│   └── monetary_verification.rs
│
├── quantities/
│   ├── mod.rs
│   ├── exact_quantity_binding.rs
│   ├── unit_reference.rs
│   ├── quantity_encoding.rs
│   └── quantity_verification.rs
│
├── temporal/
│   ├── mod.rs
│   ├── date_encoding.rs
│   ├── timestamp_encoding.rs
│   ├── effective_time.rs
│   └── temporal_verification.rs
│
├── identifiers/
│   ├── mod.rs
│   ├── identifier_encoding.rs
│   ├── identifier_decoding.rs
│   └── identifier_validation.rs
│
├── structured/
│   ├── mod.rs
│   ├── json_encoding.rs
│   ├── json_decoding.rs
│   ├── canonical_record_binding.rs
│   └── schema_revision_binding.rs
│
└── binary/
    ├── mod.rs
    ├── binary_encoding.rs
    ├── binary_decoding.rs
    ├── binary_reference.rs
    └── binary_integrity.rs
```

### 31\. Monetary persistence

Vimbai shall continue using the authoritative `vimbai_common::Money` type.

The database shall preserve exact monetary values without introducing:

* Binary floating-point rounding.

* Silent truncation.

* Unauthorised decimal quantisation.

* Implicit currency conversion.

* Silent substitution of invalid values with zero.

For example:

```text
Input:
12345678901234567890.123456

Persisted:
"12345678901234567890.123456"

Retrieved:
"12345678901234567890.123456"
```

The exact value must survive storage, retrieval, export, import, migration and restoration.

The six-decimal wire policy previously established for Vimbai shall not be confused with an arbitrary six-decimal internal storage limit.

Wire-boundary rounding belongs to the authoritative monetary and serialization contracts.

### 32\. Exact quantities

Inventory quantities, commodity measurements, interest rates, actuarial inputs, exchange rates and other exact numeric values must retain their approved precision.

The Database adapter shall not invent independent financial or measurement arithmetic.

### PART XVI — Schema architecture

### 33\. Schema definitions

```text
src/schema/
├── mod.rs
├── schema_definition.rs
├── schema_identity.rs
├── schema_revision.rs
├── schema_registry.rs
├── schema_validation.rs
│
├── tables/
│   ├── mod.rs
│   ├── record_table.rs
│   ├── relationship_table.rs
│   ├── metadata_table.rs
│   └── table_binding.rs
│
├── columns/
│   ├── mod.rs
│   ├── column_definition.rs
│   ├── column_type.rs
│   ├── property_mapping.rs
│   ├── indexed_property.rs
│   └── column_validation.rs
│
├── constraints/
│   ├── mod.rs
│   ├── primary_key.rs
│   ├── foreign_key.rs
│   ├── uniqueness.rs
│   ├── nullability.rs
│   ├── check_constraint.rs
│   ├── scope_constraint.rs
│   └── constraint_verification.rs
│
└── compatibility/
    ├── mod.rs
    ├── schema_compatibility.rs
    ├── legacy_schema_mapping.rs
    └── schema_difference.rs
```

The existing generic record and relationship storage model shall be retained where it satisfies correctness and performance requirements.

Specialised physical tables may be introduced where evidence demonstrates that they are necessary.

Such tables shall remain implementations of the same semantic storage contracts, not independent domain databases.

### PART XVII — Transactions

### 34\. Transaction infrastructure

```text
src/transactions/
├── mod.rs
├── transaction.rs
├── transaction_identity.rs
├── transaction_context.rs
├── transaction_options.rs
├── transaction_scope.rs
├── transaction_state.rs
├── transaction_receipt.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── begin.rs
│   ├── prepare.rs
│   ├── execute.rs
│   ├── commit.rs
│   ├── rollback.rs
│   └── completion.rs
│
├── savepoints/
│   ├── mod.rs
│   ├── savepoint.rs
│   ├── create.rs
│   ├── release.rs
│   └── rollback_to.rs
│
├── isolation/
│   ├── mod.rs
│   ├── isolation_level.rs
│   ├── isolation_requirement.rs
│   ├── isolation_negotiation.rs
│   └── isolation_verification.rs
│
├── coordination/
│   ├── mod.rs
│   ├── multi_record_transaction.rs
│   ├── multi_relationship_transaction.rs
│   ├── conditional_transaction.rs
│   ├── shared_transaction_binding.rs
│   └── transaction_verification.rs
│
└── outcomes/
    ├── mod.rs
    ├── committed.rs
    ├── rolled_back.rs
    ├── rejected.rs
    ├── retryable_failure.rs
    ├── uncertain_commit.rs
    └── outcome_reconciliation.rs
```

### 35\. Transaction guarantees

| Guarantee      | Database responsibility                                                     |
| -------------- | --------------------------------------------------------------------------- |
| Atomicity      | All required writes commit together or none commit                          |
| Consistency    | Storage constraints and authoritative validation contracts remain satisfied |
| Isolation      | Concurrent operations cannot violate required invariants                    |
| Durability     | Acknowledged commitments survive documented failure conditions              |
| Determinism    | Equivalent validated inputs produce equivalent semantic outcomes            |
| Idempotency    | Retrying an operation cannot duplicate its effect                           |
| Traceability   | Commitments retain operation and transaction references                     |
| Recoverability | Interrupted operations can be reconciled                                    |

Database consistency does not replace domain correctness.

A perfectly atomic database transaction can still contain an invalid accounting transaction unless Ledger Core validates it.

### 36\. Transaction state machine

An uncertain commit must be reconciled before it is retried as a new operation.

A lost connection during commitment must not automatically be interpreted as a rollback.

### PART XVIII — Concurrency

### 37\. Concurrent storage operations

```text
src/concurrency/
├── mod.rs
├── concurrency_context.rs
├── concurrency_requirement.rs
│
├── optimistic/
│   ├── mod.rs
│   ├── expected_revision.rs
│   ├── compare_and_swap.rs
│   ├── conditional_write.rs
│   └── revision_conflict.rs
│
├── pessimistic/
│   ├── mod.rs
│   ├── lock_request.rs
│   ├── lock_scope.rs
│   ├── lock_ordering.rs
│   └── lock_release.rs
│
├── coordination/
│   ├── mod.rs
│   ├── book_coordination.rs
│   ├── record_coordination.rs
│   ├── sequence_coordination.rs
│   ├── lease_binding.rs
│   └── fencing_binding.rs
│
├── conflicts/
│   ├── mod.rs
│   ├── write_conflict.rs
│   ├── uniqueness_conflict.rs
│   ├── serialization_conflict.rs
│   ├── deadlock.rs
│   └── conflict_classification.rs
│
└── verification/
    ├── mod.rs
    ├── lost_update_verification.rs
    ├── write_skew_verification.rs
    ├── phantom_read_verification.rs
    └── concurrency_conformance.rs
```

### 38\. Required concurrent outcomes

| Concurrent operation                             | Required outcome                                     |
| ------------------------------------------------ | ---------------------------------------------------- |
| Two journal entries consume the same predecessor | No invalid financial chain fork                      |
| Two users create the same unique record          | One eligible commitment                              |
| Two inventory operations reserve the final stock | No unauthorised double reservation                   |
| Two workers process one operation                | No duplicate committed effect                        |
| Two users update one revision                    | Explicit conflict or authorised merge                |
| Two Books receive independent writes             | No unnecessary global coordination                   |
| Migration races with application writes          | Safe migration compatibility or controlled exclusion |
| Backup occurs during active transactions         | Consistent backup checkpoint                         |

Domain-specific eligibility rules remain in their respective domains.

Database provides the atomic primitives required to enforce them.

### PART XIX — Idempotency

### 39\. Durable operation identity

```text
src/idempotency/
├── mod.rs
├── operation_key.rs
├── operation_scope.rs
├── request_fingerprint_binding.rs
├── operation_registry.rs
├── operation_claim.rs
├── operation_state.rs
├── commitment_receipt.rs
├── duplicate_detection.rs
├── conflicting_operation.rs
├── uncertain_operation.rs
├── replay.rs
├── retention_binding.rs
└── idempotency_verification.rs
```

The operation record and its committed effects must be persisted atomically where the operation is executed within one database transaction.

An identical retry returns the existing outcome.

A different request using the same operation identity produces a conflict.

Idempotency records must not be deleted while a legitimate retry could still cause a duplicate financial or operational effect.

### PART XX — Ledger Core integration

### 40\. Financial persistence boundary

This is one of the most important sections of the entire Database design.

```text
src/ledger_binding/
├── mod.rs
├── ledger_storage_contract.rs
├── ledger_scope.rs
├── validated_posting_binding.rs
├── ledger_commitment_reference.rs
│
├── journal/
│   ├── mod.rs
│   ├── journal_entry_persistence.rs
│   ├── journal_line_persistence.rs
│   ├── journal_relationship_persistence.rs
│   ├── journal_append_transaction.rs
│   ├── journal_predecessor_guard.rs
│   ├── journal_sequence_guard.rs
│   ├── journal_identity_guard.rs
│   └── journal_commitment_receipt.rs
│
├── accounts/
│   ├── mod.rs
│   ├── account_reference_persistence.rs
│   ├── account_existence_guard.rs
│   ├── atomic_account_creation_binding.rs
│   └── account_relationship_binding.rs
│
├── corrections/
│   ├── mod.rs
│   ├── reversal_reference_persistence.rs
│   ├── duplicate_reversal_guard.rs
│   ├── original_commitment_guard.rs
│   └── correction_commitment_receipt.rs
│
├── integrity/
│   ├── mod.rs
│   ├── ledger_hash_binding.rs
│   ├── ledger_checkpoint_binding.rs
│   ├── immutable_record_guard.rs
│   ├── commitment_verification_binding.rs
│   └── ledger_reconciliation_binding.rs
│
└── compatibility/
    ├── mod.rs
    ├── legacy_journal_contract.rs
    ├── legacy_posting_receipt.rs
    └── legacy_operation_mapping.rs
```

### 41\. What Ledger Core shall own

Ledger Core remains authoritative for:

* Double-entry validation.

* Financial posting invariants.

* Debit and credit correctness.

* Financial hash-chain semantics.

* Reversal validity.

* Financial commitment integrity.

* Applicable financial state transitions.

Database shall persist the validated result and enforce the transactional preconditions necessary to prevent concurrent invalidation.

### 42\. What Database shall own

Database shall provide:

* Atomic journal entry and line persistence.

* Atomic account relationship persistence.

* Unique posting identity enforcement.

* Expected predecessor comparison.

* Sequence coordination.

* Transaction isolation.

* Immutable storage restrictions.

* Durable commitment receipts.

* Crash recovery.

* Efficient retrieval.

It must not independently calculate what the debit and credit entries should be.

### 43\. Financial commitment process

* Application submits the authorised financial operation.

* Accounting establishes applicable financial treatment.

* Ledger Core validates the financial commitment.

* Database opens the required transaction.

* Database checks authoritative revisions and predecessor state.

* Entry, lines, relationships and operation identity are persisted atomically.

* Database commits and returns a durable commitment receipt.

* Application coordinates subsequent event publication and reporting.

If authoritative financial state changes between validation and commitment, the operation must be revalidated or rejected according to Ledger Core's contract.

### PART XXI — Immutability

### 44\. Immutable storage requirements

```text
src/immutability/
├── mod.rs
├── mutation_policy.rs
├── immutable_record_binding.rs
├── append_only_binding.rs
├── revisioned_record_binding.rs
├── mutation_guard.rs
├── deletion_guard.rs
├── correction_reference.rs
├── retention_authority_binding.rs
└── immutability_verification.rs
```

Not every record must be immutable.

| Record category              | Permitted behaviour                          |
| ---------------------------- | -------------------------------------------- |
| Draft document               | Authorised revision                          |
| User preference              | Authorised replacement                       |
| Committed journal entry      | No ordinary update or deletion               |
| Committed inventory movement | Authorised compensating movement             |
| Issued document              | Revision or supersession under its contract  |
| Audit evidence               | Protected append-only history where required |
| Temporary projection         | Reconstructable replacement                  |

The authoritative component determines the applicable mutation policy.

Database enforces that policy at the persistence boundary.

A privileged database administrator may still have physical access to database files. Consequently, application-level immutability must be supplemented by restricted credentials, independent verification, protected backups and appropriate operational controls.

### PART XXII — Queries

### 45\. Semantic query infrastructure

```text
src/queries/
├── mod.rs
├── query.rs
├── query_context.rs
├── query_scope.rs
├── query_identity.rs
├── query_capabilities.rs
│
├── expressions/
│   ├── mod.rs
│   ├── field_reference.rs
│   ├── comparison.rs
│   ├── logical_expression.rs
│   ├── range_expression.rs
│   ├── membership_expression.rs
│   └── expression_validation.rs
│
├── filters/
│   ├── mod.rs
│   ├── equality.rs
│   ├── range.rs
│   ├── existence.rs
│   ├── temporal.rs
│   ├── relationship.rs
│   └── scope_filter.rs
│
├── ordering/
│   ├── mod.rs
│   ├── sort_field.rs
│   ├── sort_direction.rs
│   ├── stable_order.rs
│   └── null_ordering.rs
│
├── projection/
│   ├── mod.rs
│   ├── field_projection.rs
│   ├── record_projection.rs
│   ├── relationship_projection.rs
│   └── projection_validation.rs
│
├── planning/
│   ├── mod.rs
│   ├── semantic_query_plan.rs
│   ├── capability_validation.rs
│   ├── resource_estimation.rs
│   └── query_plan_binding.rs
│
└── execution/
    ├── mod.rs
    ├── query_execution.rs
    ├── parameter_binding.rs
    ├── query_cancellation.rs
    ├── query_deadline.rs
    └── query_receipt.rs
```

Domain crates must not embed unrestricted SQL or Cypher.

The existing semantic storage approach shall be preserved.

Backend-specific query compilation belongs exclusively to the Database adapter.

### PART XXIII — Pagination and streaming

### 46\. Scalable data retrieval

```text
src/pagination/
├── mod.rs
├── pagination_request.rs
├── pagination_policy.rs
├── cursor.rs
├── cursor_encoding_binding.rs
├── cursor_scope_binding.rs
├── cursor_validation.rs
├── keyset_pagination.rs
├── stable_ordering.rs
├── snapshot_pagination.rs
└── pagination_receipt.rs

src/streaming/
├── mod.rs
├── record_stream.rs
├── relationship_stream.rs
├── binary_stream.rs
├── stream_checkpoint.rs
├── stream_resume.rs
├── stream_cancellation.rs
├── backpressure_binding.rs
├── stream_resource_budget.rs
└── stream_verification.rs
```

Vimbai must not assume that a Book contains only 100, 1,000 or 10,000 records.

A page size is a resource-management parameter, not a business capacity limit.

A Book containing millions of transactions shall remain accessible without loading the entire Book into memory.

### PART XXIV — Indexing

### 47\. Storage indexing

```text
src/indexing/
├── mod.rs
├── index_definition.rs
├── index_registry.rs
├── index_capabilities.rs
│
├── types/
│   ├── mod.rs
│   ├── primary_index.rs
│   ├── unique_index.rs
│   ├── composite_index.rs
│   ├── partial_index.rs
│   ├── expression_index.rs
│   ├── temporal_index.rs
│   └── relationship_index.rs
│
├── planning/
│   ├── mod.rs
│   ├── index_requirement.rs
│   ├── query_index_binding.rs
│   ├── index_cost_estimation.rs
│   └── index_validation.rs
│
└── maintenance/
    ├── mod.rs
    ├── index_creation.rs
    ├── index_rebuild.rs
    ├── index_verification.rs
    └── index_retirement.rs
```

Required indexing dimensions shall include applicable tenant, Book, record kind, identity, revision, temporal and relationship dimensions.

Search-specific semantic interpretation remains with the appropriate domain or search component.

### PART XXV — Temporal persistence

### 48\. Historical data

```text
src/temporal/
├── mod.rs
├── temporal_context.rs
├── effective_time.rs
├── recorded_time.rs
├── committed_time.rs
├── revision_time.rs
├── temporal_interval.rs
├── as_of_query.rs
├── historical_revision.rs
├── historical_snapshot.rs
└── temporal_verification.rs
```

Database shall distinguish when an event occurred, when it was recorded and when it was committed.

This is essential for continuous accounting, inventory history, historical documents, backdated transactions and independent verification.

### PART XXVI — Consistent snapshots

### 49\. Snapshot infrastructure

```text
src/snapshots/
├── mod.rs
├── snapshot.rs
├── snapshot_identity.rs
├── snapshot_scope.rs
├── snapshot_checkpoint.rs
├── snapshot_manifest.rs
│
├── creation/
│   ├── mod.rs
│   ├── consistent_read_snapshot.rs
│   ├── book_snapshot.rs
│   ├── component_snapshot.rs
│   └── database_snapshot.rs
│
├── access/
│   ├── mod.rs
│   ├── snapshot_reader.rs
│   ├── snapshot_cursor.rs
│   ├── snapshot_stream.rs
│   └── snapshot_release.rs
│
└── verification/
    ├── mod.rs
    ├── snapshot_completeness.rs
    ├── checkpoint_consistency.rs
    └── snapshot_verification.rs
```

### 50\. Continuous accounting support

Users shall be able to request authorised statements and reports at any minute, hour, day, month or year without waiting for an accounting period to close.

Database shall provide consistent financial and operational read checkpoints.

Accounting and Reporting shall determine the resulting statements.

A report must identify whether its underlying records are:

* Committed.

* Provisional.

* Pending recognition.

* Incomplete.

* Stale.

* Restated.

Database provides the supporting persistence evidence, not the accounting interpretation.

### PART XXVII — Migrations

### 51\. Schema migration infrastructure

```text
src/migration/
├── mod.rs
├── migration.rs
├── migration_identity.rs
├── migration_revision.rs
├── migration_registry.rs
├── migration_history.rs
├── migration_checksum_binding.rs
│
├── planning/
│   ├── mod.rs
│   ├── migration_plan.rs
│   ├── dependency_order.rs
│   ├── schema_difference.rs
│   ├── compatibility_check.rs
│   └── migration_preflight.rs
│
├── execution/
│   ├── mod.rs
│   ├── migration_transaction.rs
│   ├── forward_migration.rs
│   ├── reversible_migration.rs
│   ├── data_backfill.rs
│   ├── migration_checkpoint.rs
│   └── migration_receipt.rs
│
├── online/
│   ├── mod.rs
│   ├── expand_phase.rs
│   ├── backfill_phase.rs
│   ├── compatibility_phase.rs
│   ├── verification_phase.rs
│   └── contract_phase.rs
│
├── recovery/
│   ├── mod.rs
│   ├── interrupted_migration.rs
│   ├── failed_migration.rs
│   ├── rollback_eligibility.rs
│   └── migration_recovery.rs
│
└── verification/
    ├── mod.rs
    ├── migration_integrity.rs
    ├── schema_verification.rs
    ├── data_preservation.rs
    └── migration_conformance.rs
```

### 52\. Migration rules

A production migration shall:

* Identify the current schema and migration history.

* Verify applicable migration checksums.

* Establish compatibility and recovery requirements.

* Obtain appropriate migration coordination.

* Execute the approved schema or data transformation.

* Verify preserved records and relationships.

* Record the migration outcome.

* Resume compatible operation.

Previously released migration steps must not be silently rewritten.

A downgrade shall not be considered safe merely because a `down` SQL statement exists.

Destructive migrations require explicit recovery and data-preservation evidence.

### PART XXVIII — Binary content persistence

### 53\. Documents and large content

```text
src/content/
├── mod.rs
├── content_identity.rs
├── content_reference.rs
├── content_metadata.rs
├── content_scope.rs
│
├── storage/
│   ├── mod.rs
│   ├── binary_store_contract.rs
│   ├── inline_content.rs
│   ├── external_content_binding.rs
│   ├── content_chunk.rs
│   └── content_commitment.rs
│
├── streaming/
│   ├── mod.rs
│   ├── content_reader.rs
│   ├── content_writer.rs
│   ├── resumable_write.rs
│   └── content_checkpoint.rs
│
├── integrity/
│   ├── mod.rs
│   ├── checksum_binding.rs
│   ├── content_verification.rs
│   ├── missing_content.rs
│   └── orphan_content.rs
│
└── lifecycle/
    ├── mod.rs
    ├── reference_tracking.rs
    ├── content_retention_binding.rs
    └── authorised_content_cleanup.rs
```

Documents shall own the meaning, lifecycle and representation of business documents.

Database shall provide durable storage of document records, metadata, attachments and binary content references.

Large content shall support streaming rather than require an entire PDF, video, image or archive to be loaded into memory.

Where metadata and binary content are stored in different systems, durable staging and reconciliation shall prevent incomplete references from being presented as completed documents.

### PART XXIX — Comprehensive document integration

### 54\. All previously discussed document families

The Database adapter shall support persistence requirements for the complete Vimbai document architecture.

| Document family         | Representative documents                               |
| ----------------------- | ------------------------------------------------------ |
| Sales and commercial    | Quotations, sales orders, price lists                  |
| Procurement             | Requisitions, RFQs, purchase orders                    |
| Accounting              | Journals, trial balances, financial statements         |
| Inventory               | GRNs, bin cards, stock transfers, stocktake sheets     |
| Human resources         | Employee records, contracts, payslips                  |
| Legal                   | Agreements, contracts, legal evidence                  |
| Governance              | Resolutions, minutes, constitutions                    |
| Taxation                | Tax invoices, returns, assessments                     |
| Banking and treasury    | Statements, reconciliations, payment observations      |
| Assets                  | Asset registers, depreciation records                  |
| Budgeting               | Budgets, forecasts, budget revisions                   |
| Manufacturing           | Bills of materials, production orders                  |
| Transport and logistics | Waybills, trip sheets, manifests, delivery evidence    |
| Insurance and actuarial | Policies, claims, actuarial assessments                |
| Audit and compliance    | Audit findings, evidence, regulatory submissions       |
| Projects                | Project plans, progress reports, cost statements       |
| Government              | Public-sector financial and administrative records     |
| Nonprofit and community | Membership records, donation statements, grant records |
| Personal and household  | Receipts, bills, personal financial documents          |
| General administration  | Correspondence, forms, certificates                    |

All detailed document types established in the Inventory, Catalogue, Transport, Documents and other domain designs shall use the same underlying persistence architecture.

Database shall not create a separate storage engine for each document family.

### 55\. Document storage contracts

```text
src/document_binding/
├── mod.rs
├── document_record_binding.rs
├── document_identity_binding.rs
├── document_revision_binding.rs
├── document_content_binding.rs
├── document_attachment_binding.rs
├── document_relationship_binding.rs
├── document_signature_reference.rs
├── document_verification_reference.rs
├── document_retention_binding.rs
├── document_legal_hold_binding.rs
├── document_snapshot_binding.rs
├── document_import_binding.rs
└── document_export_binding.rs
```

The Documents crate shall remain responsible for document numbering, templates, approvals, signatures, issuance, archival and rendering.

Multimodal shall remain responsible for OCR+, scanning and extraction.

### PART XXX — Books integration

### 56\. Universal Book persistence

```text
src/book_binding/
├── mod.rs
├── book_storage_contract.rs
├── book_identity_binding.rs
├── book_scope_binding.rs
├── book_component_registry_binding.rs
├── book_storage_manifest.rs
├── book_snapshot_binding.rs
├── book_export_binding.rs
├── book_import_binding.rs
├── book_restore_binding.rs
├── book_checkpoint_binding.rs
└── book_storage_verification.rs
```

The same persistence infrastructure shall support Personal, Household, Community, Sole Trader, Company and other authorised Book types.

Adding a Book type shall not require rewriting the database.

### 57\. Encrypted Book formats

| Proposed format | Database contribution                            |
| --------------- | ------------------------------------------------ |
| .vbook          | Consistent Book record and content snapshot      |
| .vbooks         | Independently scoped snapshots of multiple Books |
| .vbackup        | Recoverable backup data and checkpoints          |
| .vdelta         | Authorised persisted changes                     |
| .vdoc           | Document record and content stream               |
| .vtemplate      | Authorised template and configuration records    |

Books shall own container composition and format semantics.

Security shall own applicable encryption and key-management policies.

Database shall supply consistent, complete and verifiable storage streams.

It shall not implement a competing encrypted Book format.

### PART XXXI — Security integration

### 58\. Zero-trust persistence

```text
src/security_binding/
├── mod.rs
├── storage_security_context.rs
├── validated_authority.rs
├── security_decision_reference.rs
│
├── enforcement/
│   ├── mod.rs
│   ├── read_enforcement.rs
│   ├── write_enforcement.rs
│   ├── transaction_enforcement.rs
│   ├── migration_enforcement.rs
│   ├── backup_enforcement.rs
│   ├── restore_enforcement.rs
│   └── export_enforcement.rs
│
├── credentials/
│   ├── mod.rs
│   ├── credential_reference.rs
│   ├── credential_provider_binding.rs
│   ├── credential_rotation_binding.rs
│   └── credential_redaction.rs
│
├── encryption/
│   ├── mod.rs
│   ├── encryption_policy_binding.rs
│   ├── storage_encryption_binding.rs
│   ├── field_encryption_binding.rs
│   ├── content_encryption_binding.rs
│   ├── key_reference.rs
│   └── encryption_verification.rs
│
├── injection_protection/
│   ├── mod.rs
│   ├── parameter_binding.rs
│   ├── identifier_validation.rs
│   ├── expression_validation.rs
│   └── query_injection_verification.rs
│
└── evidence/
    ├── mod.rs
    ├── storage_access_evidence.rs
    ├── privileged_operation_evidence.rs
    └── security_evidence_binding.rs
```

The expanded `domains/security/` implementation previously discussed shall be reused.

The Database adapter shall not implement independent cryptographic algorithms, security policy evaluation, identity authentication, RBAC, ABAC or approval engines.

The exact unpublished Security interfaces must be reconciled before implementation.

### 59\. Encryption requirements

In transit

Protected database connections

At rest

Protected database files and volumes

Field level

Sensitive record protection where required

Backups

Protected backup archives

Exports

Authorised encrypted containers

Temporary data

Protected staging and spill files

Standard bundled SQLite does not automatically provide encrypted database files.

PostgreSQL TLS does not automatically provide encryption at rest.

The deployment architecture must explicitly establish and verify the applicable protection mechanisms.

### PART XXXII — Privacy

### 60\. Privacy-aware storage

```text
src/privacy_binding/
├── mod.rs
├── data_classification_reference.rs
├── field_visibility_binding.rs
├── disclosure_scope.rs
├── data_minimisation_binding.rs
├── sensitive_field_binding.rs
├── retention_policy_binding.rs
├── legal_hold_binding.rs
├── authorised_erasure_binding.rs
├── anonymisation_binding.rs
├── diagnostic_redaction.rs
└── privacy_verification.rs
```

Sensitive financial, personal, medical, employment and commercial records must not leak through:

* Query errors.

* Database logs.

* Connection strings.

* Debug output.

* Backup metadata.

* Unauthorised indexes.

* Temporary files.

* Diagnostic exports.

* Cross-tenant relationships.

Privacy and retention decisions remain with the authoritative policy components.

### PART XXXIII — Durability

### 61\. Durable persistence

```text
src/durability/
├── mod.rs
├── durability_requirement.rs
├── durability_profile.rs
├── commitment_level.rs
├── persistence_barrier_binding.rs
├── transaction_log_binding.rs
├── checkpoint_binding.rs
├── filesystem_durability_binding.rs
├── storage_failure_detection.rs
├── durability_receipt.rs
└── durability_verification.rs
```

Durability guarantees must specify their failure model.

Surviving application termination is not the same as surviving power loss, disk destruction or regional infrastructure failure.

### 62\. Durability levels

| Failure condition      | Required protection                           |
| ---------------------- | --------------------------------------------- |
| Application crash      | Transaction recovery                          |
| Process termination    | Committed data preservation                   |
| Operating system crash | Durable database configuration                |
| Sudden power loss      | Verified storage and filesystem guarantees    |
| Disk failure           | Recoverable independent backup or replication |
| Server failure         | Deployment recovery or failover               |
| Regional disaster      | Appropriately separated recovery copies       |

Vimbai must never advertise a durability guarantee stronger than the configured and verified deployment can provide.

### PART XXXIV — Backup

### 63\. Backup infrastructure

```text
src/backup/
├── mod.rs
├── backup_identity.rs
├── backup_scope.rs
├── backup_configuration.rs
├── backup_manifest.rs
├── backup_checkpoint.rs
│
├── types/
│   ├── mod.rs
│   ├── full_backup.rs
│   ├── incremental_backup_binding.rs
│   ├── differential_backup_binding.rs
│   ├── logical_backup.rs
│   └── physical_backup_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── backup_preparation.rs
│   ├── backup_snapshot.rs
│   ├── backup_stream.rs
│   ├── backup_completion.rs
│   └── backup_receipt.rs
│
├── verification/
│   ├── mod.rs
│   ├── backup_integrity.rs
│   ├── backup_completeness.rs
│   ├── checkpoint_verification.rs
│   └── restoration_test_binding.rs
│
└── retention/
    ├── mod.rs
    ├── backup_retention_binding.rs
    ├── backup_dependency_tracking.rs
    └── authorised_backup_expiration.rs
```

Incremental and differential backup capabilities shall only be advertised where the selected backend and deployment actually support them.

The Database adapter provides the underlying database backup mechanisms.

Books coordinates portable encrypted Book backups.

Runtime coordinates scheduling.

Security establishes encryption and access requirements.

### PART XXXV — Restoration

### 64\. Restoration infrastructure

```text
src/restoration/
├── mod.rs
├── restoration_request.rs
├── restoration_scope.rs
├── restoration_plan.rs
├── restoration_checkpoint.rs
│
├── preparation/
│   ├── mod.rs
│   ├── backup_validation.rs
│   ├── schema_compatibility.rs
│   ├── storage_capacity_validation.rs
│   └── restoration_authority_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── staging_restore.rs
│   ├── full_restore.rs
│   ├── selective_restore_binding.rs
│   ├── point_in_time_restore_binding.rs
│   ├── restoration_commitment.rs
│   └── restoration_receipt.rs
│
└── verification/
    ├── mod.rs
    ├── record_verification.rs
    ├── relationship_verification.rs
    ├── checkpoint_verification.rs
    ├── ledger_verification_binding.rs
    ├── domain_verification_binding.rs
    └── restoration_verification.rs
```

A backup shall not be considered verified merely because its file exists.

Restoration must be tested and reconciled.

A restored database shall not automatically resume external operations, publish historical events or repeat financial postings without appropriate recovery coordination.

### PART XXXVI — Recovery

### 65\. Failure recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_plan.rs
├── recovery_checkpoint.rs
├── recovery_receipt.rs
│
├── transactions/
│   ├── mod.rs
│   ├── interrupted_transaction.rs
│   ├── uncertain_commit.rs
│   ├── transaction_reconciliation.rs
│   └── operation_recovery.rs
│
├── corruption/
│   ├── mod.rs
│   ├── corruption_detection.rs
│   ├── damaged_record.rs
│   ├── damaged_relationship.rs
│   ├── damaged_index.rs
│   ├── quarantine_binding.rs
│   └── corruption_recovery.rs
│
├── reconstruction/
│   ├── mod.rs
│   ├── index_reconstruction.rs
│   ├── projection_reconstruction_binding.rs
│   ├── relationship_reconciliation.rs
│   └── reconstruction_verification.rs
│
└── disaster/
    ├── mod.rs
    ├── disaster_recovery_binding.rs
    ├── recovery_source_selection.rs
    ├── recovery_point_binding.rs
    ├── recovery_time_binding.rs
    └── disaster_recovery_verification.rs
```

### 66\. Failure behaviour

| Failure                       | Required response                                       |
| ----------------------------- | ------------------------------------------------------- |
| Disk full                     | Reject incomplete commitment and preserve existing data |
| Database unavailable          | Explicit unavailable state                              |
| Connection lost during commit | Uncertain outcome and reconciliation                    |
| Duplicate retry               | Return existing outcome                                 |
| Deadlock                      | Controlled rollback and eligible retry                  |
| Corrupted index               | Detect and reconstruct where safe                       |
| Corrupted financial record    | Preserve evidence and restrict unsafe operations        |
| Failed migration              | Recover or stop incompatible access                     |
| Invalid backup                | Refuse restoration                                      |
| Unauthorised access           | Reject without exposing protected records               |
| Organisation-specific failure | Isolate affected scope where infrastructure permits     |

Recovery must not silently alter financial history to make an integrity check pass.

### PART XXXVII — Offline operation

### 67\. Offline persistence

```text
src/offline_binding/
├── mod.rs
├── local_store_context.rs
├── local_book_snapshot.rs
├── local_transaction_binding.rs
├── local_commitment_receipt.rs
├── delegated_authority_binding.rs
├── provisional_record_binding.rs
├── durable_pending_operation.rs
├── local_checkpoint.rs
├── sync_checkpoint_binding.rs
├── offline_recovery.rs
└── offline_verification.rs
```

The Database adapter shall provide reliable local persistence regardless of network connectivity.

Offline Sync shall determine replication, synchronisation, causal relationships and conflict resolution.

Database shall not implement a competing synchronisation protocol.

### PART XXXVIII — Replication integration

### 68\. Durable change persistence

```text
src/replication_binding/
├── mod.rs
├── replication_context.rs
├── change_identity.rs
├── change_record.rs
├── change_checkpoint.rs
├── change_stream.rs
├── committed_change_binding.rs
├── replica_position_binding.rs
├── replicated_write_binding.rs
├── replication_receipt.rs
├── replication_reconciliation.rs
└── replication_verification.rs
```

Database-native replication and Vimbai Offline Sync are distinct.

| Mechanism              | Purpose                                      |
| ---------------------- | -------------------------------------------- |
| PostgreSQL replication | Database deployment availability and copies  |
| Vimbai Offline Sync    | Authorised application-level synchronisation |
| Book export            | Portable independent Book representation     |
| Backup                 | Recovery from data loss or corruption        |

They must not be confused or treated as interchangeable.

### PART XXXIX — Distributed persistence

### 69\. Distributed deployment integration

```text
src/distributed/
├── mod.rs
├── distributed_storage_context.rs
│
├── partitioning/
│   ├── mod.rs
│   ├── partition_identity.rs
│   ├── partition_scope.rs
│   ├── organisation_partition.rs
│   ├── book_partition.rs
│   ├── partition_mapping.rs
│   └── partition_verification.rs
│
├── routing/
│   ├── mod.rs
│   ├── storage_location_reference.rs
│   ├── partition_route.rs
│   ├── read_route.rs
│   ├── write_route.rs
│   └── routing_verification.rs
│
├── coordination/
│   ├── mod.rs
│   ├── authority_epoch_binding.rs
│   ├── lease_binding.rs
│   ├── fencing_binding.rs
│   └── coordination_verification.rs
│
└── availability/
    ├── mod.rs
    ├── primary_binding.rs
    ├── replica_binding.rs
    ├── failover_binding.rs
    ├── split_brain_protection_binding.rs
    └── availability_verification.rs
```

The Database adapter shall integrate with established database and deployment coordination mechanisms.

It shall not create an unnecessary independent consensus algorithm or distributed database engine.

### 70\. Scaling architecture

Vimbai application instances

Storage routing and validated scope

Organisation A

Authoritative partition

Recovery copy

Organisation B

Authoritative partition

Recovery copy

Organisation C

Authoritative partition

Recovery copy

Illustrative future partitioned deployment. This is not a claim that the current repository implements sharding.

An organisation's failure should not bring unrelated organisations down.

However, organisations sharing the same physical database instance necessarily share some infrastructure failure risks.

Stronger failure isolation requires appropriate physical or logical deployment partitioning.

### PART XL — Federation

### 71\. Sovereign database deployments

```text
src/federation_binding/
├── mod.rs
├── federated_store_reference.rs
├── deployment_identity_binding.rs
├── external_book_reference.rs
├── authorised_exchange_binding.rs
├── external_checkpoint_reference.rs
├── federated_snapshot_binding.rs
├── federation_reconciliation.rs
└── federation_verification.rs
```

Independent organisations shall be able to self-host Vimbai and retain authority over their databases.

Database shall not require a central Vimbai-operated cloud service.

Federated communication and trust policies shall remain with their authoritative platform components.

### PART XLI — Event persistence

### 72\. Transactional event infrastructure

```text
src/event_binding/
├── mod.rs
├── event_record_binding.rs
├── event_identity_binding.rs
├── event_commitment_reference.rs
│
├── outbox/
│   ├── mod.rs
│   ├── outbox_record.rs
│   ├── outbox_transaction_binding.rs
│   ├── outbox_claim.rs
│   ├── outbox_checkpoint.rs
│   └── outbox_receipt.rs
│
├── inbox/
│   ├── mod.rs
│   ├── inbox_record.rs
│   ├── inbox_identity_guard.rs
│   ├── inbox_commitment_binding.rs
│   └── inbox_receipt.rs
│
└── verification/
    ├── mod.rs
    ├── event_commitment_consistency.rs
    └── event_persistence_verification.rs
```

Database provides atomic persistence and claim primitives.

Platform Events owns event publication, subscription semantics and delivery coordination.

Where required, the business commitment and corresponding durable event intent shall be persisted in the same transaction.

A failed webhook or notification must not reverse a committed financial transaction.

### PART XLII — Cross-domain integration

### 73\. Storage contract bindings

```text
src/integration/
├── mod.rs
├── component_storage_contract.rs
├── component_storage_registration.rs
├── component_transaction_binding.rs
├── component_snapshot_binding.rs
├── component_migration_binding.rs
├── component_recovery_binding.rs
│
├── application/
│   ├── mod.rs
│   ├── transaction_context.rs
│   ├── unit_of_work_binding.rs
│   └── commitment_coordination.rs
│
├── runtime/
│   ├── mod.rs
│   ├── execution_context.rs
│   ├── cancellation_binding.rs
│   ├── deadline_binding.rs
│   └── workload_binding.rs
│
├── security/
│   ├── mod.rs
│   ├── authority_binding.rs
│   └── evidence_binding.rs
│
├── tenancy/
│   ├── mod.rs
│   ├── organisation_scope_binding.rs
│   └── book_scope_binding.rs
│
└── cache/
    ├── mod.rs
    ├── committed_revision_binding.rs
    ├── invalidation_fact.rs
    └── cache_consistency_binding.rs
```

Every domain shall consume the shared persistence contracts.

There is no requirement to create a separate database subsystem for every domain.

Domain-specific record definitions shall remain with their respective owners.

### PART XLIII — Inventory integration

### 74\. Inventory storage requirements

The Database adapter shall satisfy the comprehensive Inventory design previously established.

| Inventory requirement    | Database primitive                                 |
| ------------------------ | -------------------------------------------------- |
| Stock receipt            | Atomic record creation and position update         |
| Stock issue              | Conditional quantity update                        |
| Reservation              | Atomic availability guard                          |
| Serial uniqueness        | Scoped uniqueness constraint                       |
| Batch genealogy          | Relationship persistence                           |
| Stock transfer           | Atomic local transfer or durable coordinated state |
| Stock counting           | Consistent snapshot                                |
| FIFO cost layers         | Ordered retrieval and conditional consumption      |
| Quality restrictions     | Validated revision and conditional write           |
| Historical stock reports | Temporal queries                                   |
| Inventory documents      | Document record and content persistence            |

Inventory remains authoritative for physical stock quantities, cost-layer eligibility and movement rules.

Database shall not recreate Inventory.

### PART XLIV — Catalogue and Transport integration

### 75\. Catalogue persistence

Database shall support:

* Product and service records.

* Product variants.

* Configurable attributes.

* Price revisions.

* Commercial relationships.

* Catalogue history.

* Product document references.

Catalogue owns their meaning and validation.

### 76\. Transport persistence

Database shall support:

* Transport operation records.

* Vehicle references.

* Trip records.

* Route references.

* Freight records.

* Passenger records where authorised.

* Ticket records.

* Fuel consumption evidence.

* Maintenance references.

* Delivery and custody evidence.

Transport owns operational rules.

Inventory owns physical stock movements.

Assets owns applicable financial asset records.

Costing owns applicable transport cost calculations.

Database supplies shared persistence without duplicating any of them.

### PART XLV — Financial and operational domain coverage

### 77\. Universal domain support

The database architecture shall support the persistence requirements of:

```text
domains/
├── accounting/
├── analytics/
├── assets/
├── audit/
├── automation/
├── banking/
├── budgeting/
├── catalogue/
├── compliance/
├── costing/
├── data/
├── environmental/
├── equity/
├── finance/
├── identity/
├── insurance/
├── inventory/
├── investment/
├── invoicing/
├── liabilities/
├── multimodal/
├── npo/
├── ownership/
├── partnerships/
├── payables/
├── payments/
├── payroll/
├── pensions/
├── receivables/
├── reporting/
├── risk/
├── security/
├── taxation/
├── transport/
├── treasury/
└── workflow/
```

This list combines existing and previously proposed domains.

It is a target integration inventory, not a verified statement that all these directories exist at the inspected commit.

Calculation crates shall remain independent of database infrastructure wherever they perform pure calculations.

### PART XLVI — Data portability

### 78\. Database-independent exchange

```text
src/portability/
├── mod.rs
├── portability_context.rs
├── portable_record.rs
├── portable_relationship.rs
├── portable_schema_reference.rs
├── portability_manifest.rs
│
├── export/
│   ├── mod.rs
│   ├── export_request.rs
│   ├── export_scope.rs
│   ├── export_snapshot.rs
│   ├── record_export.rs
│   ├── relationship_export.rs
│   ├── content_export.rs
│   ├── streaming_export.rs
│   └── export_receipt.rs
│
├── import/
│   ├── mod.rs
│   ├── import_request.rs
│   ├── import_manifest.rs
│   ├── staged_import.rs
│   ├── record_import.rs
│   ├── relationship_import.rs
│   ├── content_import.rs
│   ├── import_checkpoint.rs
│   └── import_receipt.rs
│
└── verification/
    ├── mod.rs
    ├── identity_preservation.rs
    ├── scope_preservation.rs
    ├── monetary_preservation.rs
    ├── relationship_preservation.rs
    └── portability_verification.rs
```

### 79\. Backend migration

Neo4j

Legacy file

Consistent export

Validate identities, records, relationships and exact amounts

SQLite

PostgreSQL

Independent reconciliation and authorised cutover

The existing `dump.rs` and `vimbai-store-move` functionality shall be strengthened rather than replaced with competing migration utilities.

Moving an existing ledger between backends must not repost its financial transactions.

### PART XLVII — Bulk operations

### 80\. High-volume persistence

```text
src/bulk/
├── mod.rs
├── bulk_operation.rs
├── bulk_operation_identity.rs
├── bulk_scope.rs
├── bulk_resource_budget.rs
├── bulk_validation.rs
│
├── operations/
│   ├── mod.rs
│   ├── bulk_insert.rs
│   ├── bulk_update.rs
│   ├── bulk_read.rs
│   ├── bulk_relationship_write.rs
│   └── bulk_content_write.rs
│
├── execution/
│   ├── mod.rs
│   ├── batch_partitioning.rs
│   ├── batch_transaction.rs
│   ├── batch_checkpoint.rs
│   ├── batch_resume.rs
│   └── batch_receipt.rs
│
└── verification/
    ├── mod.rs
    ├── bulk_completeness.rs
    ├── bulk_idempotency.rs
    └── bulk_verification.rs
```

A large import shall support resumable processing.

The caller must be able to distinguish an atomic bulk operation from an incrementally committed bulk operation.

Partial completion shall never be presented as complete success.

### PART XLVIII — Connection management

### 81\. Connection lifecycle

```text
src/connections/
├── mod.rs
├── connection_identity.rs
├── connection_configuration.rs
├── connection_capabilities.rs
├── connection_lifecycle.rs
├── connection_health.rs
├── connection_validation.rs
├── connection_timeout.rs
├── connection_cancellation.rs
├── connection_recovery.rs
├── connection_metrics.rs
└── connection_verification.rs
```

Database connection management is a storage-specific responsibility.

Runtime owns general execution infrastructure.

Security owns credential and transport protection requirements.

### PART XLIX — Resource management

### 82\. Adaptive database resources

```text
src/resources/
├── mod.rs
├── resource_context.rs
├── resource_budget.rs
├── resource_usage.rs
│
├── memory/
│   ├── mod.rs
│   ├── query_memory_budget.rs
│   ├── transaction_memory_budget.rs
│   ├── stream_memory_budget.rs
│   └── memory_pressure.rs
│
├── storage/
│   ├── mod.rs
│   ├── storage_capacity.rs
│   ├── storage_reservation.rs
│   ├── storage_pressure.rs
│   ├── temporary_storage_budget.rs
│   └── storage_exhaustion.rs
│
├── connections/
│   ├── mod.rs
│   ├── connection_budget.rs
│   ├── pool_pressure.rs
│   └── connection_admission.rs
│
└── workload/
    ├── mod.rs
    ├── query_budget.rs
    ├── write_budget.rs
    ├── maintenance_budget.rs
    ├── backup_budget.rs
    └── backpressure_binding.rs
```

No arbitrary business limits shall be imposed on the number of Books, records, transactions, documents or relationships.

Nevertheless, every physical machine has finite resources.

Resource budgets, safe allocation limits, deadlines and backpressure are necessary to prevent a single operation from exhausting the entire system.

### PART L — Maintenance

### 83\. Storage maintenance

```text
src/maintenance/
├── mod.rs
├── maintenance_context.rs
├── maintenance_operation.rs
├── maintenance_policy.rs
├── maintenance_eligibility.rs
│
├── integrity/
│   ├── mod.rs
│   ├── database_integrity_check.rs
│   ├── record_integrity_check.rs
│   └── relationship_integrity_check.rs
│
├── optimisation/
│   ├── mod.rs
│   ├── statistics_binding.rs
│   ├── index_maintenance.rs
│   ├── storage_compaction_binding.rs
│   └── query_optimisation_binding.rs
│
└── execution/
    ├── mod.rs
    ├── maintenance_checkpoint.rs
    ├── maintenance_cancellation.rs
    ├── maintenance_recovery.rs
    └── maintenance_receipt.rs
```

Database owns storage-specific maintenance operations.

Runtime or the approved scheduling component determines when they execute.

### PART LI — Retention

### 84\. Data retention infrastructure

```text
src/retention/
├── mod.rs
├── retention_policy_reference.rs
├── retention_scope.rs
├── retention_eligibility.rs
├── legal_hold_reference.rs
├── protected_record_guard.rs
├── archival_binding.rs
├── tombstone_retention.rs
├── authorised_purge.rs
├── purge_receipt.rs
└── retention_verification.rs
```

Retention shall be governed by authoritative legal, regulatory, financial and privacy requirements.

The database shall not delete committed financial history simply because records have become old.

### PART LII — Independent verification

### 85\. Storage integrity

```text
src/verification/
├── mod.rs
├── verification_context.rs
├── verification_result.rs
├── verification_checkpoint.rs
│
├── structural/
│   ├── mod.rs
│   ├── schema_verification.rs
│   ├── record_verification.rs
│   ├── relationship_verification.rs
│   ├── index_verification.rs
│   └── scope_verification.rs
│
├── transactional/
│   ├── mod.rs
│   ├── atomicity_verification.rs
│   ├── isolation_verification.rs
│   ├── durability_verification.rs
│   ├── idempotency_verification.rs
│   └── commitment_verification.rs
│
├── financial/
│   ├── mod.rs
│   ├── exact_money_verification.rs
│   ├── ledger_integrity_binding.rs
│   ├── journal_relationship_verification.rs
│   └── financial_reconciliation_binding.rs
│
└── operational/
    ├── mod.rs
    ├── backup_verification.rs
    ├── restoration_verification.rs
    ├── migration_verification.rs
    ├── replication_verification.rs
    └── backend_conformance.rs
```

Database verification shall establish whether persistence satisfies its contracts.

Audit remains responsible for independent audit interpretation.

Ledger Core remains responsible for independent financial integrity validation.

### PART LIII — Observability

### 86\. Database operational evidence

```text
src/observability/
├── mod.rs
├── observation_context.rs
├── metric_definition.rs
│
├── metrics/
│   ├── mod.rs
│   ├── query_latency.rs
│   ├── transaction_latency.rs
│   ├── transaction_throughput.rs
│   ├── connection_usage.rs
│   ├── lock_contention.rs
│   ├── storage_usage.rs
│   ├── migration_status.rs
│   ├── replication_lag.rs
│   └── recovery_status.rs
│
├── tracing/
│   ├── mod.rs
│   ├── operation_trace.rs
│   ├── transaction_trace.rs
│   ├── query_trace.rs
│   └── trace_redaction.rs
│
└── health/
    ├── mod.rs
    ├── connectivity_health.rs
    ├── schema_health.rs
    ├── integrity_health.rs
    ├── capacity_health.rs
    └── health_evidence.rs
```

Health reporting must be based on actual evidence.

An unavailable database must not report itself as healthy merely because configuration exists.

Operational metrics must not expose sensitive record contents.

### PART LIV — Error semantics

### 87\. Comprehensive error model

```text
src/errors/
├── mod.rs
├── store_error.rs
├── error_code.rs
├── error_context.rs
├── error_classification.rs
├── retryability.rs
├── redaction.rs
│
├── categories/
│   ├── mod.rs
│   ├── invalid_request.rs
│   ├── unauthorised_scope.rs
│   ├── record_not_found.rs
│   ├── record_conflict.rs
│   ├── transaction_conflict.rs
│   ├── constraint_violation.rs
│   ├── connection_failure.rs
│   ├── storage_exhaustion.rs
│   ├── timeout.rs
│   ├── unsupported_capability.rs
│   ├── schema_incompatibility.rs
│   ├── data_corruption.rs
│   └── uncertain_commit.rs
│
└── backend_mapping/
    ├── mod.rs
    ├── sqlite.rs
    ├── postgres.rs
    ├── neo4j.rs
    └── file.rs
```

Existing `StoreError` consumers shall be preserved through compatible migration.

A missing record, inaccessible record, corrupted record and unavailable database must not be internally treated as the same condition.

Externally exposed errors must nevertheless avoid leaking the existence of protected records.

### PART LV — Diagnostics

### 88\. Database diagnostics

```text
src/diagnostics/
├── mod.rs
├── diagnostic_context.rs
├── diagnostic_report.rs
├── backend_diagnostics.rs
├── configuration_diagnostics.rs
├── schema_diagnostics.rs
├── transaction_diagnostics.rs
├── concurrency_diagnostics.rs
├── integrity_diagnostics.rs
├── resource_diagnostics.rs
├── recovery_diagnostics.rs
└── diagnostic_redaction.rs
```

Diagnostics shall provide actionable evidence without revealing database credentials or confidential financial information.

### PART LVI — Compatibility

### 89\. Existing consumer preservation

```text
src/compatibility/
├── mod.rs
├── graph_facade.rs
├── records_facade.rs
├── shared_records_facade.rs
├── book_scope_facade.rs
├── amounts_facade.rs
├── read_facade.rs
├── write_facade.rs
├── legacy_record_kind_mapping.rs
├── legacy_query_mapping.rs
├── legacy_posting_mapping.rs
├── legacy_schema_mapping.rs
├── deprecation_registry.rs
└── compatibility_verification.rs
```

The existing domain crates must continue working throughout controlled restructuring.

Compatibility facades shall delegate to the canonical implementation.

They must not preserve insecure or incorrect behaviour indefinitely merely because it previously existed.

### PART LVII — Machine-readable contracts

### 90\. Contract structure

```text
database/contracts/
├── README.md
├── ownership-registry.json
├── backend-capabilities.json
├── requirements-registry.json
├── compatibility-registry.json
│
├── records/
│   ├── record.schema.json
│   ├── record-key.schema.json
│   ├── record-kind.schema.json
│   └── record-revision.schema.json
│
├── relationships/
│   ├── relationship.schema.json
│   └── relationship-key.schema.json
│
├── transactions/
│   ├── transaction-context.schema.json
│   ├── transaction-options.schema.json
│   ├── transaction-receipt.schema.json
│   └── transaction-outcome.schema.json
│
├── scopes/
├── queries/
├── cursors/
├── snapshots/
├── migrations/
├── backups/
├── restoration/
├── portability/
├── errors/
└── conformance/
```

Published cross-component contracts must reconcile with Vimbai's authoritative root contract registry.

There shall be one normative definition of each published interface.

### PART LVIII — Physical schemas

### 91\. Backend schema organisation

```text
database/schemas/
├── README.md
│
├── semantic/
│   ├── records/
│   ├── relationships/
│   ├── operations/
│   ├── checkpoints/
│   ├── migrations/
│   └── metadata/
│
├── sqlite/
│   ├── tables/
│   ├── indexes/
│   ├── constraints/
│   └── verification/
│
├── postgres/
│   ├── tables/
│   ├── indexes/
│   ├── constraints/
│   ├── partitions/
│   └── verification/
│
└── legacy/
    ├── neo4j/
    └── file/
```

The semantic schema shall describe required storage behaviour.

Physical schemas shall implement that behaviour using backend-specific facilities.

### PART LIX — Migration assets

### 92\. Versioned migration organisation

```text
database/migrations/
├── README.md
├── migration-registry.json
│
├── sqlite/
│   ├── existing/
│   ├── forward/
│   ├── recovery/
│   └── verification/
│
├── postgres/
│   ├── existing/
│   ├── forward/
│   ├── recovery/
│   └── verification/
│
├── legacy/
│   ├── neo4j_to_postgres/
│   ├── neo4j_to_sqlite/
│   ├── file_to_sqlite/
│   └── file_to_postgres/
│
└── cross_backend/
    ├── sqlite_to_postgres/
    └── postgres_to_sqlite/
```

The existing numbered SQLite and PostgreSQL migrations must be preserved.

Moving SQL into separate files shall not change migration identities, execution order or historical meaning.

### PART LX — Technical specifications

### 93\. Normative specifications

```text
database/specifications/
├── DATABASE-SEMANTIC-STORE.md
├── DATABASE-RECORDS.md
├── DATABASE-RELATIONSHIPS.md
├── DATABASE-SCOPING.md
├── DATABASE-TRANSACTIONS.md
├── DATABASE-ISOLATION.md
├── DATABASE-CONCURRENCY.md
├── DATABASE-IDEMPOTENCY.md
├── DATABASE-DURABILITY.md
├── DATABASE-IMMUTABILITY.md
├── DATABASE-MONETARY-PERSISTENCE.md
├── DATABASE-QUANTITY-PERSISTENCE.md
├── DATABASE-LEDGER-PERSISTENCE.md
├── DATABASE-QUERY-SEMANTICS.md
├── DATABASE-PAGINATION.md
├── DATABASE-STREAMING.md
├── DATABASE-SNAPSHOTS.md
├── DATABASE-SCHEMA-EVOLUTION.md
├── DATABASE-BINARY-CONTENT.md
├── DATABASE-BACKUP.md
├── DATABASE-RESTORATION.md
├── DATABASE-RECOVERY.md
├── DATABASE-PORTABILITY.md
├── DATABASE-DISTRIBUTED-STORAGE.md
└── DATABASE-BACKEND-CONFORMANCE.md
```

Each specification shall establish normative semantics, preconditions, postconditions, invariants, failure outcomes and acceptance requirements.

### PART LXI — Engineering guarantees

### 94\. Mandatory database invariants

| ID     | Required guarantee                        |
| ------ | ----------------------------------------- |
| DB-001 | Stable record identity                    |
| DB-002 | Stable relationship identity              |
| DB-003 | Explicit storage scope                    |
| DB-004 | Tenant isolation                          |
| DB-005 | Book isolation                            |
| DB-006 | Authoritative access evidence             |
| DB-007 | Exact monetary preservation               |
| DB-008 | Exact quantity preservation               |
| DB-009 | Atomic multi-record commitments           |
| DB-010 | Atomic required relationship commitments  |
| DB-011 | No lost concurrent updates                |
| DB-012 | Correct isolation semantics               |
| DB-013 | Durable acknowledged commitments          |
| DB-014 | Explicit uncertain commitment outcomes    |
| DB-015 | Idempotent operation retries              |
| DB-016 | Scoped uniqueness enforcement             |
| DB-017 | Valid relationship endpoints              |
| DB-018 | Protected immutable records               |
| DB-019 | Authorised corrections                    |
| DB-020 | No competing financial ledger             |
| DB-021 | Authoritative Ledger Core integration     |
| DB-022 | Consistent read snapshots                 |
| DB-023 | Stable pagination                         |
| DB-024 | Safe parameter binding                    |
| DB-025 | Validated query expressions               |
| DB-026 | Explicit backend capabilities             |
| DB-027 | Cross-backend semantic conformance        |
| DB-028 | Versioned schema evolution                |
| DB-029 | Historical migration preservation         |
| DB-030 | Recoverable interrupted migrations        |
| DB-031 | Verified backup integrity                 |
| DB-032 | Verified restoration                      |
| DB-033 | No silent financial reposting             |
| DB-034 | Recoverable interrupted operations        |
| DB-035 | Corruption detection                      |
| DB-036 | Independent verification                  |
| DB-037 | Offline persistence                       |
| DB-038 | Synchronisation contract compatibility    |
| DB-039 | Configurable resource budgets             |
| DB-040 | No arbitrary business capacity ceilings   |
| DB-041 | Bounded memory consumption                |
| DB-042 | Protected credentials                     |
| DB-043 | Authorised data disclosure                |
| DB-044 | Privacy-preserving diagnostics            |
| DB-045 | Deployment database consistency           |
| DB-046 | No silent database fallback               |
| DB-047 | Self-hosting compatibility                |
| DB-048 | Authorised data portability               |
| DB-049 | Failure isolation                         |
| DB-050 | Safe Rust implementation                  |
| DB-051 | No duplicate security engine              |
| DB-052 | No duplicate replication engine           |
| DB-053 | No duplicate document engine              |
| DB-054 | No duplicate accounting engine            |
| DB-055 | No unauthorised money movement            |
| DB-056 | Full requirement-to-evidence traceability |

### PART LXII — Testing

### 95\. Preserve existing tests

The following existing tests shall remain part of the verification baseline:

```text
tests/
├── conformance/mod.rs
├── doors.rs
├── every_store_keeps_the_same_rules.rs
├── journal_append.rs
├── postgres_store.rs
├── shared_rows_on_disk.rs
├── sqlite_store.rs
└── swap.rs
```

Existing tests must be strengthened where they permit incorrect behaviour.

They must not be removed merely to make a failing implementation pass.

### 96\. Expanded verification structure

```text
database/tests/
├── support/
├── conformance/
├── contracts/
├── foundation/
├── configuration/
├── capabilities/
├── records/
├── relationships/
├── scoping/
├── encoding/
├── schema/
├── transactions/
├── isolation/
├── concurrency/
├── idempotency/
├── ledger_binding/
├── immutability/
├── queries/
├── pagination/
├── streaming/
├── indexing/
├── temporal/
├── snapshots/
├── migration/
├── content/
├── document_binding/
├── book_binding/
├── security/
├── privacy/
├── durability/
├── backup/
├── restoration/
├── recovery/
├── offline/
├── replication/
├── distributed/
├── federation/
├── event_binding/
├── portability/
├── bulk/
├── connections/
├── resources/
├── maintenance/
├── retention/
├── diagnostics/
├── compatibility/
│
├── backends/
│   ├── sqlite/
│   ├── postgres/
│   ├── neo4j/
│   ├── file/
│   └── fake/
│
├── property_based/
├── model_based/
├── fault_injection/
├── crash_recovery/
├── security_adversarial/
├── cross_backend/
└── scale/
```

### 97\. Mandatory acceptance scenarios

| Scenario                                           | Required outcome                       |
| -------------------------------------------------- | -------------------------------------- |
| Store a very large exact decimal                   | Exact value preserved                  |
| Store an invalid monetary value                    | Rejected                               |
| Read another Book's record                         | Access prevented                       |
| Create a cross-Book relationship without authority | Rejected                               |
| Commit entry and lines together                    | All or none                            |
| Two concurrent journal appends                     | Valid authoritative chain              |
| Retry a committed posting                          | No duplicate posting                   |
| Reuse operation identity with changed payload      | Conflict                               |
| Crash before commit                                | No partial commitment                  |
| Lose connection during commit                      | Explicit uncertain outcome             |
| Concurrent conditional stock update                | No lost update                         |
| Concurrent unique serial assignment                | No duplicate assignment                |
| Database becomes full                              | Existing commitments preserved         |
| Query exceeds resource budget                      | Controlled failure or cancellation     |
| Restore a valid backup                             | Verified record preservation           |
| Restore a corrupted backup                         | Rejected                               |
| Import historical ledger                           | No financial reposting                 |
| Migrate Neo4j records                              | Identities and relationships preserved |
| Migrate SQLite to PostgreSQL                       | Semantic conformance maintained        |
| Open unsupported newer schema                      | Refused                                |
| Run concurrent migrations                          | Safely coordinated                     |
| Fail during schema migration                       | Recoverable or safely restricted state |
| Unauthorised document disclosure                   | Prevented                              |
| Export a large Book                                | Bounded memory consumption             |
| Offline device loses power                         | Committed local records recoverable    |
| Database credentials appear in logs                | Verification failure                   |
| Unsafe Rust introduced into crate                  | Verification failure                   |

### PART LXIII — Cross-backend conformance

### 98\. One semantic contract

SQLite and PostgreSQL must satisfy the same required semantic contract.

Canonical database conformance suite

SQLite

Real embedded database

PostgreSQL

Real deployment database

Compare records, relationships, transaction outcomes, exact values, isolation and recovery

Physical representations and execution strategies may differ.

Authoritative semantic outcomes must agree.

Unsupported capabilities must be declared explicitly rather than silently emulated with weaker guarantees.

### PART LXIV — Fault injection

### 99\. Adversarial reliability verification

```text
database/tests/fault_injection/
├── connection_loss.rs
├── connection_pool_exhaustion.rs
├── disk_exhaustion.rs
├── interrupted_write.rs
├── interrupted_commit.rs
├── interrupted_migration.rs
├── interrupted_backup.rs
├── interrupted_restore.rs
├── corrupted_record.rs
├── corrupted_relationship.rs
├── corrupted_index.rs
├── deadlock.rs
├── serialization_failure.rs
├── duplicate_operation.rs
├── stale_revision.rs
├── replica_unavailability.rs
├── failover.rs
└── resource_exhaustion.rs
```

Financial correctness shall be tested during failure, not only during successful operations.

### PART LXV — Benchmarks

### 100\. Performance verification

```text
database/benches/
├── record_insert.rs
├── record_lookup.rs
├── record_update.rs
├── relationship_write.rs
├── relationship_traversal.rs
├── exact_money_roundtrip.rs
├── journal_append.rs
├── concurrent_journal_append.rs
├── concurrent_book_writes.rs
├── transaction_contention.rs
├── connection_pool.rs
├── query_pagination.rs
├── historical_queries.rs
├── snapshot_creation.rs
├── binary_streaming.rs
├── bulk_import.rs
├── bulk_export.rs
├── migration.rs
├── backup.rs
├── restoration.rs
├── crash_recovery.rs
├── tenant_isolation.rs
├── low_memory_operation.rs
└── large_dataset.rs
```

Benchmarks shall measure:

| Metric         | Purpose                                     |
| -------------- | ------------------------------------------- |
| Throughput     | Sustainable operations per unit of time     |
| Latency        | Time required to complete operations        |
| Tail latency   | Behaviour of slower operations under load   |
| Memory         | Suitability for constrained devices         |
| Storage growth | Long-term persistence efficiency            |
| Contention     | Concurrent workload behaviour               |
| Recovery time  | Restoration of safe operation               |
| Recovery point | Potential data loss under the failure model |
| Correctness    | Preservation of all required invariants     |

Performance shall not be improved by weakening financial durability or isolation.

### PART LXVI — Fixtures

### 101\. Verification datasets

```text
database/fixtures/
├── records/
├── relationships/
├── books/
├── organisations/
├── exact_money/
├── exact_quantities/
├── journal_entries/
├── inventory_movements/
├── catalogue_records/
├── transport_records/
├── documents/
├── encrypted_container_references/
├── legacy_neo4j/
├── legacy_files/
├── sqlite_schemas/
├── postgres_schemas/
├── migration_histories/
├── corrupted_records/
├── concurrent_operations/
├── interrupted_transactions/
├── backups/
├── recovery_scenarios/
└── large_synthetic_datasets/
```

Fixtures shall use synthetic or appropriately authorised data.

Real confidential financial records shall not be embedded in public test fixtures.

### PART LXVII — Examples

### 102\. Executable examples

```text
database/examples/
├── embedded_sqlite.rs
├── deployment_postgres.rs
├── scoped_records.rs
├── shared_book_records.rs
├── atomic_transaction.rs
├── conditional_update.rs
├── idempotent_operation.rs
├── exact_money.rs
├── journal_persistence.rs
├── inventory_reservation.rs
├── consistent_snapshot.rs
├── streaming_export.rs
├── database_backup.rs
├── database_restore.rs
├── backend_migration.rs
├── offline_persistence.rs
└── recovery.rs
```

Examples shall demonstrate approved interfaces rather than provide shortcuts around security or transactional requirements.

### PART LXVIII — Engineering documentation

### 103\. Master documents

```text
database/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── DATABASE-DESIGN.md
└── DATABASE-CONTRACT.md
```

`DATABASE-DESIGN.md` shall define the comprehensive architecture.

`DATABASE-CONTRACT.md` shall establish the normative persistence guarantees and responsibility boundaries.

### 104\. Supporting engineering documents

```text
database/docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── STATE_MACHINES.md
├── BACKEND_ARCHITECTURE.md
├── SQLITE_DESIGN.md
├── POSTGRES_DESIGN.md
├── NEO4J_COMPATIBILITY.md
├── FILE_COMPATIBILITY.md
├── FAKE_BACKEND_DESIGN.md
├── RECORD_PERSISTENCE.md
├── RELATIONSHIP_PERSISTENCE.md
├── STORAGE_SCOPING.md
├── MONETARY_INTEGRITY.md
├── QUANTITY_INTEGRITY.md
├── TRANSACTIONS.md
├── ATOMICITY.md
├── CONSISTENCY.md
├── ISOLATION.md
├── DURABILITY.md
├── IMMUTABILITY.md
├── DETERMINISM.md
├── CONCURRENCY.md
├── IDEMPOTENCY.md
├── QUERY_SEMANTICS.md
├── INDEXING.md
├── PAGINATION.md
├── STREAMING.md
├── TEMPORAL_PERSISTENCE.md
├── SNAPSHOTS.md
├── SCHEMA_EVOLUTION.md
├── MIGRATION.md
├── CONTENT_PERSISTENCE.md
├── CONFIGURATION.md
├── CONNECTION_MANAGEMENT.md
├── RESOURCE_MANAGEMENT.md
├── SCALABILITY.md
├── MAINTENANCE.md
├── RETENTION.md
├── BACKUP.md
├── RESTORATION.md
├── RECOVERY.md
├── DISASTER_RECOVERY.md
├── DISTRIBUTED_STORAGE.md
├── FEDERATION.md
├── DATA_PORTABILITY.md
├── PRIVACY.md
├── OBSERVABILITY.md
├── DIAGNOSTICS.md
├── ERROR_SEMANTICS.md
├── COMPATIBILITY.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

### 105\. Integration documentation

```text
database/docs/integration/
├── COMMON_INTEGRATION.md
├── LEDGER_CORE_INTEGRATION.md
├── LEDGER_SERVICES_INTEGRATION.md
├── ACCOUNTING_INTEGRATION.md
├── APPLICATION_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── PLATFORM_IDENTITY_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── INVENTORY_INTEGRATION.md
├── CATALOGUE_INTEGRATION.md
├── TRANSPORT_INTEGRATION.md
├── COSTING_INTEGRATION.md
├── DATA_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── OFFLINE_SYNC_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── CACHE_INTEGRATION.md
├── INTEGRATIONS_CONTRACT.md
├── WIRE_INTEGRATION.md
├── GATEWAY_INTEGRATION.md
└── DOMAIN_STORAGE_CONTRACTS.md
```

Integration documentation shall reference the authoritative component contracts rather than reproduce them.

### PART LXIX — Architecture documentation

### 106\. Detailed architectural models

```text
database/docs/architecture/
├── overview.md
├── dependency-architecture.md
├── responsibility-boundaries.md
├── semantic-store-model.md
├── backend-model.md
├── sqlite-architecture.md
├── postgres-architecture.md
├── record-model.md
├── relationship-model.md
├── scope-model.md
├── exact-data-model.md
├── schema-model.md
├── transaction-model.md
├── concurrency-model.md
├── idempotency-model.md
├── ledger-persistence-model.md
├── immutability-model.md
├── query-model.md
├── indexing-model.md
├── pagination-model.md
├── streaming-model.md
├── temporal-model.md
├── snapshot-model.md
├── migration-model.md
├── binary-content-model.md
├── document-storage-model.md
├── book-storage-model.md
├── security-model.md
├── privacy-model.md
├── durability-model.md
├── backup-model.md
├── restoration-model.md
├── recovery-model.md
├── offline-model.md
├── replication-model.md
├── distributed-model.md
├── federation-model.md
├── portability-model.md
├── resource-model.md
└── verification-model.md
```

### PART LXX — Independent subsystem documentation

### 107\. Subsystem documentation hierarchy

```text
database/docs/subsystems/
├── foundation/
├── contracts/
├── capabilities/
├── backends/
│   ├── sqlite/
│   ├── postgres/
│   ├── neo4j/
│   ├── file/
│   └── fake/
├── configuration/
├── records/
├── registry/
├── relationships/
├── scoping/
├── encoding/
├── schema/
├── transactions/
├── concurrency/
├── idempotency/
├── ledger_binding/
├── immutability/
├── queries/
├── pagination/
├── streaming/
├── indexing/
├── temporal/
├── snapshots/
├── migration/
├── content/
├── document_binding/
├── book_binding/
├── security_binding/
├── privacy_binding/
├── durability/
├── backup/
├── restoration/
├── recovery/
├── offline_binding/
├── replication_binding/
├── distributed/
├── federation_binding/
├── event_binding/
├── integration/
├── portability/
├── bulk/
├── connections/
├── resources/
├── maintenance/
├── retention/
├── verification/
├── observability/
├── errors/
├── diagnostics/
└── compatibility/
```

Each nested subsystem shall have its own design contract.

### PART LXXI — Per-file engineering documentation

### 108\. Complete source-to-document mapping

```text
database/docs/components/
├── lib.md
│
├── transactions/
│   ├── mod.md
│   ├── transaction.md
│   ├── transaction_identity.md
│   ├── transaction_context.md
│   ├── transaction_options.md
│   ├── transaction_scope.md
│   ├── transaction_state.md
│   ├── transaction_receipt.md
│   │
│   ├── lifecycle/
│   │   ├── mod.md
│   │   ├── begin.md
│   │   ├── prepare.md
│   │   ├── execute.md
│   │   ├── commit.md
│   │   ├── rollback.md
│   │   └── completion.md
│   │
│   ├── savepoints/
│   ├── isolation/
│   ├── coordination/
│   └── outcomes/
│
├── backends/
│   ├── sqlite/
│   ├── postgres/
│   ├── neo4j/
│   ├── file/
│   └── fake/
│
└── ...every remaining source component
```

Every implementation file shall have an independently traceable engineering design.

### 109\. Mandatory per-file design contract

```text
DOCUMENT_ID
COMPONENT_PATH
BASELINE_COMMIT
STATUS
PURPOSE
SCOPE
OWNERSHIP
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
CONSUMERS
PUBLIC_CONTRACT
INPUTS
OUTPUTS
PRECONDITIONS
POSTCONDITIONS
INVARIANTS
ALGORITHMS
STATE_MODEL
STATE_TRANSITIONS
VALIDATION
PERSISTENCE_MODEL
BACKEND_REQUIREMENTS
MONETARY_REQUIREMENTS
QUANTITY_REQUIREMENTS
SECURITY
PRIVACY
ATOMICITY
CONSISTENCY
ISOLATION
DURABILITY
IMMUTABILITY
DETERMINISM
CONCURRENCY
IDEMPOTENCY
TRACEABILITY
OFFLINE_BEHAVIOUR
DISTRIBUTED_BEHAVIOUR
RESOURCE_REQUIREMENTS
SCALABILITY
FAILURE_SEMANTICS
RECOVERY
OBSERVABILITY
COMPATIBILITY
MIGRATION_REQUIREMENTS
TEST_REQUIREMENTS
ACCEPTANCE_CRITERIA
FREEZE_CRITERIA
TRACEABILITY_MATRIX
```

A field that is genuinely inapplicable shall state why rather than contain meaningless placeholder text.

### PART LXXII — Operations documentation

### 110\. Deployment and maintenance manuals

```text
database/docs/operations/
├── embedded-deployment.md
├── postgres-deployment.md
├── self-hosting.md
├── configuration.md
├── credential-management.md
├── transport-security.md
├── connection-pool-management.md
├── database-maintenance.md
├── storage-capacity-management.md
├── performance-diagnostics.md
├── schema-migration.md
├── backend-migration.md
├── backup-operations.md
├── restoration-operations.md
├── disaster-recovery.md
├── failover-operations.md
├── corruption-response.md
├── incident-response-binding.md
├── low-resource-operation.md
└── troubleshooting.md
```

### PART LXXIII — Verification evidence

### 111\. Evidence documentation

```text
database/docs/verification/
├── test-strategy.md
├── conformance-matrix.md
├── backend-verification.md
├── monetary-integrity-verification.md
├── transaction-verification.md
├── concurrency-verification.md
├── isolation-verification.md
├── durability-verification.md
├── ledger-persistence-verification.md
├── security-verification.md
├── migration-verification.md
├── backup-verification.md
├── restoration-verification.md
├── recovery-verification.md
├── offline-verification.md
├── distributed-verification.md
├── scalability-verification.md
└── acceptance-matrix.md

database/docs/evidence/
├── repository-baseline.md
├── architectural-decisions.md
├── dependency-evidence.md
├── consumer-inventory.md
├── contract-reconciliation.md
├── migration-evidence/
├── test-evidence/
├── benchmark-evidence/
├── security-evidence/
├── recovery-evidence/
└── readiness-evidence/
```

The engineering traceability chain shall be:

```text
Institutional requirement
    → Architecture
    → Normative contract
    → Subsystem design
    → Per-file design
    → Implementation
    → Verification
    → Repository evidence
    → Readiness assessment
```

### PART LXXIV — Database administration interface

### 112\. Illustrative authorised administration workspace

### Database infrastructure

Illustrative self-hosted deployment

Healthy

Backend

### PostgreSQL

Deployment store

Storage used

### 24.8 GB

Of 100 GB allocated

Active connections

### 18 / 64

Transaction latency

### 4.2 ms

Illustrative median

Storage allocation

24.8 GB used

75.2 GB available

Schema compatibility

Verified

Storage integrity

Verified

Last backup

Completed

Restoration test

Verified

Pending migrations

None

Backups

Restore

Migrations

Diagnostics

Integrity

Resources

Fictional operational figures for design illustration, not measured Vimbai performance.

The actual interface shall belong to the presentation and administrative layers.

Ordinary Personal or Household Book users should not be overwhelmed with database administration functionality.

### PART LXXV — Consolidated source structure

### 113\. Complete proposed crate hierarchy

```text
rust/crates/adapters/database/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── DATABASE-DESIGN.md
├── DATABASE-CONTRACT.md
│
├── contracts/
├── specifications/
├── schemas/
├── migrations/
├── configuration/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── contracts/
│   ├── capabilities/
│   ├── backends/
│   │   ├── sqlite/
│   │   ├── postgres/
│   │   ├── neo4j/
│   │   ├── file/
│   │   └── fake/
│   ├── configuration/
│   ├── records/
│   ├── registry/
│   ├── relationships/
│   ├── scoping/
│   ├── encoding/
│   ├── schema/
│   ├── transactions/
│   ├── concurrency/
│   ├── idempotency/
│   ├── ledger_binding/
│   ├── immutability/
│   ├── queries/
│   ├── pagination/
│   ├── streaming/
│   ├── indexing/
│   ├── temporal/
│   ├── snapshots/
│   ├── migration/
│   ├── content/
│   ├── document_binding/
│   ├── book_binding/
│   ├── security_binding/
│   ├── privacy_binding/
│   ├── durability/
│   ├── backup/
│   ├── restoration/
│   ├── recovery/
│   ├── offline_binding/
│   ├── replication_binding/
│   ├── distributed/
│   ├── federation_binding/
│   ├── event_binding/
│   ├── integration/
│   ├── portability/
│   ├── bulk/
│   ├── connections/
│   ├── resources/
│   ├── maintenance/
│   ├── retention/
│   ├── verification/
│   ├── observability/
│   ├── errors/
│   ├── diagnostics/
│   └── compatibility/
│
├── fixtures/
├── tests/
├── benches/
├── examples/
└── tools/
```

These directories represent proposed logical responsibilities.

The detailed design process must consolidate overlapping contracts, eliminate unnecessary abstractions and avoid mechanically creating hundreds of empty files.

### PART LXXVI — Safe Rust

### 114\. Implementation requirements

The Database adapter shall retain:

```rust
#![forbid(unsafe_code)]
```

All Vimbai-authored database implementation code shall use safe Rust.

The existing `rusqlite` dependency uses the bundled native SQLite library. Therefore, the current dependency architecture is not entirely implemented in Rust, even though Vimbai's own crate prohibits unsafe Rust.

This distinction must remain explicit.

Dependency selection shall consider correctness, maintenance, portability, supply-chain security, licensing and long-term support.

### PART LXXVII — Implementation roadmap

### 115\. Dependency-first implementation sequence

| Phase | Required work                                  |
| ----- | ---------------------------------------------- |
| 1     | Complete repository and consumer discovery     |
| 2     | Reconcile applicable AGENTS and ADRs           |
| 3     | Audit complete existing lib.rs                 |
| 4     | Audit complete SQLite implementation           |
| 5     | Audit complete PostgreSQL implementation       |
| 6     | Audit legacy and fake backends                 |
| 7     | Trace existing Ledger Core dependencies        |
| 8     | Freeze responsibility boundaries               |
| 9     | Establish canonical storage contracts          |
| 10    | Extract record and relationship infrastructure |
| 11    | Strengthen exact monetary persistence          |
| 12    | Strengthen Book and tenant scoping             |
| 13    | Establish transaction outcome contracts        |
| 14    | Strengthen concurrency and isolation           |
| 15    | Establish durable idempotency                  |
| 16    | Reconcile ledger-specific persistence          |
| 17    | Establish immutable record protection          |
| 18    | Strengthen query and pagination semantics      |
| 19    | Establish consistent snapshots                 |
| 20    | Strengthen SQLite backend                      |
| 21    | Strengthen PostgreSQL backend                  |
| 22    | Reconcile legacy backend compatibility         |
| 23    | Strengthen migration infrastructure            |
| 24    | Establish streaming content persistence        |
| 25    | Integrate Documents and Books                  |
| 26    | Integrate authoritative Security contracts     |
| 27    | Establish backup and restoration               |
| 28    | Establish crash recovery                       |
| 29    | Integrate Offline Sync                         |
| 30    | Establish distributed deployment bindings      |
| 31    | Establish federation and portability           |
| 32    | Establish resource protection                  |
| 33    | Complete real-backend conformance              |
| 34    | Complete adversarial failure verification      |
| 35    | Complete performance verification              |
| 36    | Complete consumer migration                    |
| 37    | Remove obsolete duplicate implementations      |
| 38    | Complete engineering documentation             |
| 39    | Complete readiness assessment                  |

The existing implementation shall be strengthened incrementally.

No separate Database V2 shall be introduced merely to avoid correcting existing code.

### PART LXXVIII — D4 readiness

### 116\. Design readiness gates

### D4 design verification checklist

0/19

Complete repository discovery

Applicable AGENTS and ADRs reconciled

All existing database source files audited

All database consumers identified

Ledger Core ownership reconciled

Canonical storage contracts frozen

Exact monetary persistence specified

Book and tenant isolation specified

Transaction and concurrency contracts frozen

SQLite semantics reconciled

PostgreSQL semantics reconciled

Security integration contracts verified

Migration and recovery contracts completed

Backup and restoration contracts completed

Cross-backend conformance requirements completed

Every source file independently documented

Machine-readable contracts validated

Acceptance criteria mapped to requirements

Outstanding architectural conflicts resolved

Manual design-review checklist. Selecting a requirement does not independently establish repository readiness.

D4 readiness shall require complete and reconciled design contracts.

Production readiness shall additionally require implemented, compiled, tested and independently verified behaviour.

### PART LXXIX — Repository assessment

### 117\. Verified and outstanding work

| Requirement                                           | Status                         |
| ----------------------------------------------------- | ------------------------------ |
| Repository accessed                                   | Verified                       |
| Inspection commit identified                          | Verified                       |
| Existing Database directory                           | Verified                       |
| Existing source file inventory                        | Verified                       |
| Existing test file inventory                          | Verified                       |
| Complete Cargo manifest                               | Inspected                      |
| lib.rs                                                | Partially inspected            |
| SQLite implementation                                 | Partially inspected            |
| PostgreSQL implementation                             | Partially inspected            |
| Monetary conversion implementation                    | Partially inspected            |
| Database selection implementation                     | Partially inspected            |
| Shared record implementation                          | Partially inspected            |
| Migration implementation                              | Partially inspected            |
| Existing read/write helpers                           | Inspected in relevant portions |
| Complete consumer audit                               | Outstanding                    |
| Complete repository-wide architectural reconciliation | Outstanding                    |
| Existing test execution                               | Not performed                  |
| Unpublished Security contracts                        | Not independently verified     |
| Proposed expanded architecture                        | Specified                      |
| Comprehensive document integration                    | Specified                      |
| Per-file documentation framework                      | Specified                      |
| Individual supporting documents                       | Not separately authored        |
| Implementation changes                                | Not performed                  |
| D4 certification                                      | Outstanding                    |

The repository inspection was pinned to commit:

```text
1b6e3ffeec15e9a4417b86227861241b64267dac
```

The proposed subsystem structure, stronger persistence contracts, distributed bindings and migration strategy are architectural proposals. They must be reconciled with the complete existing implementation before being frozen.

### PART LXXX — Ultimate architectural objective

### 118\. Universal Vimbai persistence infrastructure

Mobile

Desktop

Self-hosted

Enterprise

Government

Federated

Vimbai domains and platform components

Financial, commercial, operational and institutional records

### VIMBAI DATABASE

Universal semantic persistence

Atomic

Consistent

Isolated

Durable

Concurrent

Deterministic

Idempotent

Recoverable

Verifiable

Secure

Portable

Scalable

SQLiteLocal sovereignty

PostgreSQLDeployment scalability

### 119\. Final architectural recommendation

Vimbai Database should become a powerful, database-neutral, secure and independently verifiable persistence infrastructure.

It should allow the same Vimbai domain code to operate on an offline smartphone, a household computer, a self-hosted business server or a distributed enterprise deployment.

The most important architectural distinction is:

| Component    | Authoritative purpose                                    |
| ------------ | -------------------------------------------------------- |
| Ledger Core  | Determines whether a financial commitment is valid       |
| Accounting   | Determines the correct financial treatment               |
| Database     | Ensures the authorised commitment is persisted correctly |
| Security     | Determines whether the operation is permitted            |
| Runtime      | Coordinates execution                                    |
| Offline Sync | Coordinates replication                                  |
| Books        | Coordinates portable ownership of data                   |
| Documents    | Determines document meaning and lifecycle                |

Database shall preserve authoritative truth without attempting to become the authority for every domain's truth.

This approach strengthens the existing `vimbai_store` crate while supporting the comprehensive Inventory, Catalogue, Transport, Documents, Books, Security, Accounting, Ledger and other Vimbai architectures previously discussed.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 089 implementation handoff reconciliation.** Use native atomic layer and receipt persistence; competitor and unknown outcomes preserve original identities. See [operation contracts](../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 087 implementation handoff reconciliation.** Keep migration expansion explicit, compatibility evidenced, and managed application Verify-only. See [operation contracts](../../../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Guard unique inert admission and compatible rollback without conflating storage ACK with owner posting. See [operation contracts](../../../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** Verify atomic capture and outbox custody and crash recovery without conflating schema migration with a successful journal. See [operation contracts](../../../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Preserve exact original-event and predecessor identities for later corrections. Allocate expected and observed capacities atomically at the matching owner without restoring invalid source lots. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Exact matching stages reserve independently evidenced source/target scope under one owner, with stable operation ID, expected revision and immutable original receipt. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Atomically consume exact source/target capacities with expected revisions, stable scoped operation ID and independent readback. Restore consumed history without reapplying. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Use owner-verified availability and compare-and-swap for disjoint slices. Recover timeouts by exact original owner identity, not repeated stock changes. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Each custody transition conserves source/transit/destination in an authorized atomic mutation with stable identity; otherwise block or use only independently qualified staging with no partial stock visibility. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Enforce durable expected versions and operation identities for scope-specific movements; retain original as-known cuts and distinguish late-effective facts. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Protect remaining quantity and source consumption with authoritative atomic writes; preserve separate per-owner outcome IDs across retries. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** The pinned graph dump faithfully carries stored records and edges, not regenerated relationships. Preserve the legacy JSON Lines interface. A portable envelope and independently evidenced restore are separate qualification layers. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Reconstruct coverage from independent owner watermarks, preserve immutable original outcomes and stage read-only until verified ownership transition. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Day closure needs immutable admitted state by exact source cut; check independent readback of every required extent and preserve terminal original outcomes across restart. Late or corrected facts do not rewrite earlier history or silently reactivate previous writer. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Verify old and new provider-specific reader/writer contracts independently. Adopt original intent or exact owner receipt, fence any competing writer and retain history; do not substitute metadata or same-value projection for independent database proof. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Switch providers only after old and new identity maps, journal grouping, ordered cursors, archived receipt resolution and final caught-up frontier are witnessed. A database that supports reads is not by that fact a qualified writer; provider-specific skipped tests stay NotRun. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 102 reconciliation.** Use explicit verify-only mode and scope-qualified migration/rollback proof; never undo committed business effects through deployment actions. See [depth review](../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md).

**Batch 104 reconciliation.** Adapters must prove cut fencing, atomic scoped receipts and immutable publication effects, or declare unsupported for the protected profile. See [depth review](../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md).

**Batch 105 reconciliation.** Keep legacy capabilities but distinguish bounded dump parity from proof of one complete cut, durable route activation and safe restore. See [depth review](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md).

**Batch 108 reconciliation.** Readiness and compatible rollback require actual exercised backend and independently observed durable effects; isolated restore needs proven archive bytes and matching scope. See [depth review](../../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md).

**Batch 110 reconciliation.** Verify exact backend and destination, private publication, durability prerequisites and matching restored semantics before activation. See [depth review](../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md).

**Batch 111 reconciliation.** Check lease and current membership at the authoritative effect boundary; advance durable replica state only on matching owner receipt. See [depth review](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md).


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns backend qualification and durability.

# Does not own

This file does not own business authorization or accounting meaning.

# Invariants

Observed pinned source `rust/crates/adapters/database/src/lib.rs:46` (`pub mod migrations;`): The adapter facade declares migrations independently from backend-specific modules and data representation helpers.

Revision 66 source evidence: Pinned source rust/crates/adapters/database/DATABASE-DESIGN.md (blob fbfa6955562e10e7360695e12d4a8d5a383c5401): The master distinguishes app termination, power loss and regional failure and requires independently reconciled restoration.

Required behavior: Qualify each declared backend/failure model separately and connect archive verification to isolated restore and separate writer activation.

Revision 44 source observation at 2187ba166dcc (blob fbfa6955562e10e7360695e12d4a8d5a383c5401): File, SQLite and Postgres expose distinct store behavior despite common Graph boundary.
Proposed protected behavior: Advertise capability only for the tested backend, build and durability profile.


Revision 91: staged persistence rollout. Register backend capabilities with effective settings and independent test evidence. Bind supported isolation and durability requirements before mutation. A negotiated adapter result is not a new financial authority.
Proposed durable write port: apply(scope, operation_key, canonical_fingerprint, expected_revision, owner_epoch, effects) -> Committed(receipt), Rejected(reason), Conflicted(current_revision), or Unknown(lookup_ref). Require compare-and-set and current owner epoch at mutation. Business commit and identity receipt share one transaction where supported. Otherwise use owner lookup and recoverable intent, never an unqualified cross-store atomicity claim.
Migration stages: baseline exact stable IDs, scopes, relationships and values; expand; backfill with stable cursors; verify at a pinned cut; switch routing with a generation guard; retire old shape only after explicit compatibility and rollback qualification. Rollback never erases new authoritative writes. Restore is isolated, checks actual archive coverage and current authority, then atomically activates a checked generation.
Conformance is specific to backend, file system, configured guarantees and failure model. Legacy status fields remain compatible. A process-level unit test, selected backend name or equal row totals cannot certify hosted persistence, complete restoration or financial correctness.

Revision 92 adds separately negotiated exact-value and qualified-read contracts without replacing compatible routes. Bind CanonicalValue(type, revision, unit, coefficient, scale) to the Common owner. Reject unsupported representations at protected ingress and never coerce absent or null to zero unless that specific owner contract explicitly supplies that default.
Qualified read takes authorized scope, typed predicates, explicit order, requested snapshot and resource budgets. Return rows plus an evidence cut, completeness grade, and scope-bound continuation. Keep scope, plan digest, stable ordering tuple and snapshot generation together; reject mismatches. An empty page, projection count or index cardinality does not prove completeness.
Backfill or import uses a pinned manifest of original item identities and scopes. Group by actual transaction boundary, persist per-item results, reconcile unknown outcomes by original key, and never claim whole-batch atomicity across independent commit units. Stage binary content before activating references; verify actual bytes and current authorization.
Roll out by shadow comparing exact round trips and stable IDs against the same pinned cut, using no extra effect. Promote only after scoped qualification and failure tests; rollback changes reader routing, not recorded effects or durable evidence.

Revision 93: qualify backend guarantees per adapter configuration, entry point and failure model. Preserve current explicit selection and existing compatibility behavior. Opening a connection, naming a backend, and a passing test double are not production evidence.
Ledger Services coordinates owner-validated operations and Ledger Core owns journal integrity. The storage adapter enforces the scoped conditional transaction and persists the exact accepted records and original-key outcome. Proposed append passes Book, operation ID, expected predecessor and owner proof; response is committed receipt, typed refusal/conflict, or unknown outcome with lookup. Do not mint financial meaning from a store response.
Separate original business effect, durable outbox intent, subscriber receipt, replica coverage and external receipt. Do not claim shared atomicity across independent stores. Transfer and restore use a verified source cut and staged target, compare exact stable identities and edges, recheck present authority, then activate; matching row counts alone cannot qualify.
Migration: retain legacy read/receipt shapes, classify their evidence separately, and test protected append, recovery, and current scope before enrolling each backend. Use shadow comparisons without a second write. Rollback changes routing while preserving existing operation outcomes, fencing generations and retained evidence.
Reconciliation rule: Keep backend selection metadata, detected schema edition and independently observed record-population evidence distinct across adapter results.

# Integration

```text
authorized storage operation or qualification input
   ↓
backend qualification and durability
   ↓
scoped evidence consumers
```

# Scalability

No semantic limit is imposed on eligible records or revisions; apply explicit bounded work and storage budgets.

# Determinism

Pin snapshot, schema and evidence revision and canonical ordering.

# Resource safety

Use bounded Safe Rust; drop locks before external I/O.

# Errors

Distinguish refused, incomplete, unsupported, stale and unknown committed outcome.

# Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

# Testing

File-specific proposed acceptance (NotRun): Mock backend B declares schema edition two but no observed record inventory; display backend and schema metadata with data coverage unknown.

Proposed acceptance IDs SR01, SR02, SR03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

DBX07 (NotRun): Replace one edge endpoint with a different valid record while retaining identical counts. Expected: Verification detects changed identity/relationship graph, blocks activation and preserves rejected staging evidence. DBX09 (NotRun): In isolated verification inject capacity failure during capture and disable a required durability setting. Expected: Old active copy remains intact. No stronger durability receipt, qualified backup, or publication is emitted. DBX11 (NotRun): Publish a verified isolated PostgreSQL schema when another schema is already active. Expected: Isolated receipt is recorded, active routing stays unchanged, old schema is not replaced and no external events are emitted. DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains.

Revision 91 proposed acceptance register. Cases did not run as baseline Rust tests.
DB91-01 (NotRun). Given Backend commits the intended write but connection closes before reply. Expected: Original-key lookup returns a matching receipt; the write is not performed twice.
DB91-02 (NotRun). Given Two writers use the same expected revision and stale lease holder retries. Expected: At most one conditional update succeeds; stale fencing epoch cannot write.
DB91-03 (NotRun). Given Repeat an original operation first with matching content and then with different content. Expected: Matching repeat returns original proof; different content conflicts without mutation.
DB91-04 (NotRun). Given A paginated snapshot races a concurrent commit in the same Book. Expected: Both pages share one verified cut; a new record is not silently inserted into the scan.
DB91-05 (NotRun). Given Migration has equal record counts but links a payment to a different stable customer ID. Expected: Block activation, preserve original view and report relationship mismatch.
DB91-06 (NotRun). Given Persistence barrier fails after a backend accepts the write. Expected: Do not assert durable success; reconcile original ID before retry.
DB91-07 (NotRun). Given A verified archive is restored and current write authority has since been revoked. Expected: Staging may validate, but live promotion does not inherit old rights.
DB91-08 (NotRun). Given Rebuild a damaged projection after missing one source interval. Expected: Do not emit effects or mark complete; preserve gap and old pointer.
DB91-09 (NotRun). Given Hosted deployment has no PostgreSQL configuration. Expected: Return configuration failure, not implicit fallback to Neo4j, fake, or file.
DB91-10 (NotRun). Given Power fails during file replacement and directory persistence evidence is unavailable. Expected: Do not qualify the stronger durability grade; verify actual recovered generation.
DB91-11 (NotRun). Given Export and restore equal row counts with wrong endpoints. Expected: Reject qualification after stable scoped endpoint comparison.

Revision 92 proposed acceptance register; implementation cases are not baseline Rust tests.
DB92-01 (NotRun). Given Write 123456789012345678901.550001 as an exact decimal, then compare missing, null, and zero. Expected: Qualified read returns the exact value in its currency and scale; absent, null and zero remain distinct.
DB92-02 (NotRun). Given Sort typed decimal values 2 and 10 and try a query against a different Book. Expected: Return 2 before 10 and no cross-Book values. Unsupported collation is a typed refusal.
DB92-03 (NotRun). Given Page through three equal-time records while a fourth commits, then change the cursor scope. Expected: Original pages cover exactly the three pinned records once; changed scope is rejected.
DB92-04 (NotRun). Given Grant 64 decoded bytes when next chunk requires 80. Expected: Pause before retaining the chunk, preserve verified cursor, and resume only with valid capacity and unchanged cut.
DB92-05 (NotRun). Given Build an index with matching row count but incorrect stable IDs. Expected: Do not qualify the index or retire the prior valid generation; report mismatch.
DB92-06 (NotRun). Given Record a correction on February 5 effective January 1. Expected: January 31 recorded-cut view retains prior value; February 5 cut can show correction at its effective date.
DB92-07 (NotRun). Given Crash after first batch chunk commits before its response. Expected: Resolve first chunk by original IDs and continue without duplicate writes; other chunks are not inferred complete.
DB92-08 (NotRun). Given Content metadata survives but the final byte chunk is missing. Expected: Keep content pending or unavailable, never a committed object or synthesized zero-length result.
DB92-09 (NotRun). Given Numeric JSON is presented to the new exact protected amount path. Expected: Use negotiated exact representation or refuse; do not silently round. Legacy compatibility remains isolated.
DB92-10 (NotRun). Given Legacy request uses an out-of-range or malformed limit. Expected: Legacy compatibility remains; protected path reports its effective budget and an explicit continuation or typed refusal.

Revision 93 proposed acceptance register; implementation cases are not baseline Rust tests.
DB93-01 (NotRun). Given Hosted backend presents an unqualified profile or connection fails. Expected: Protected work is refused; no implicit adapter substitution or unsupported durability claim.
DB93-02 (NotRun). Given Two journal appends race on the same predecessor, and one committed response is lost. Expected: One qualified predecessor transition wins. Original-key lookup recovers the winner; no duplicated lines or receipt.
DB93-03 (NotRun). Given A valid Book key is reused under another tenant during scoped read, write or export. Expected: Refuse foreign scope and disclose no foreign record or relationship.
DB93-04 (NotRun). Given Generic update attempts to overwrite a committed journal, then a proper correction is authorized. Expected: Refuse overwrite, preserve original bytes and append independently committed linked correction.
DB93-05 (NotRun). Given Transfer resumes against a different generation while one issued operation awaits receipt. Expected: Reject cursor and retain pending original ID; do not skip coverage or claim applied.
DB93-06 (NotRun). Given Source commits and worker stops before publishing outbox intent externally. Expected: Recover original event exactly once logically under supported contract; consumer processing remains unproven.
DB93-07 (NotRun). Given Imported data matches record counts but assigns one journal line to the wrong stable account. Expected: Reject activation and keep current store untouched; report exact linkage discrepancy.
DB93-08 (NotRun). Given Run checks only against fake and embedded store while hosted cases are disabled. Expected: Report hosted suite NotRun and keep hosted guarantees unqualified.
DB93-09 (NotRun). Given A committed journal write response is lost after a backend returns from transaction commit. Expected: Original-key recovery determines outcome using matching Book and evidence; no new operation ID.
DB93-10 (NotRun). Given Backend implementation cannot establish protected atomicity under the requested profile. Expected: Reject before beginning effects or exposing an accepted receipt.


---

[Original pinned companion retained verbatim above.]

---

## Revision 44: durability, migration and promotion gate

**Capability proof.** Bind an evidence record to source commit, built artifact digest, backend and configuration fingerprint (no credentials), schema generation, filesystem/durability profile, Book scope, last tested commit origin, actor and authorization. One backend cannot inherit another's evidence. Record Pass only when the test executed and its stated owner postcondition was observed. Disabled prerequisites are NotRun, unavailable prerequisites Blocked, violated postconditions Failed. Treat plain request echo and successful node/pod health as neither effect nor qualification.

**Write and readback.** A protected write requires qualified atomic compare-and-write of current scope/version/fence, canonical request digest, operation identity, complete effect and durable receipt. Same key/digest replay under current read permissions returns prior receipt; changed digest conflicts; ambiguous responses remain Unknown until original owner reference is resolved. No retry with new identity. Read-side pagination binds actor, cursor, coverage and snapshot cut. Under resource exhaustion return explicit incomplete state and a resumable checkpoint rather than claiming end of dataset.

**Cutover.** Verify source manifest and original exact Money/units by stable ID, including posting lines, tombstones, authority events, pending sequences and receipts. Hash actual stored archive sections and manifest; prove isolated restore, elapsed recovery and committed-cut coverage. Start restored copy read-only and deny activation until operator approves independently and predecessor writer fences are proven. Migration states: Expand → ValidateBoth → FenceOld → Promote → Contract. Validate old and new writers against expanded receipts before promotion; if unsupported, disallow mixed writing and use read-only/forward repair. Do not drop old-readable fields until rollback window and reconciliation gates close. Failed prerequisites leave active ownership unchanged. Deploy immutable digest with the tested schema/capability proof rather than mutable tag. Qualification is exact for the declared failure model; process-restart results alone do not establish host or media loss tolerance. SR01–SR12 remain proposed cases.


### Revision 66: Recovery evidence

Pinned source rust/crates/adapters/database/DATABASE-DESIGN.md (blob fbfa6955562e10e7360695e12d4a8d5a383c5401): The master distinguishes app termination, power loss and regional failure and requires independently reconciled restoration.

Proposed: Qualify each declared backend/failure model separately and connect archive verification to isolated restore and separate writer activation.

Acceptance: DBX07 (NotRun): Replace one edge endpoint with a different valid record while retaining identical counts. Expected: Verification detects changed identity/relationship graph, blocks activation and preserves rejected staging evidence. DBX09 (NotRun): In isolated verification inject capacity failure during capture and disable a required durability setting. Expected: Old active copy remains intact. No stronger durability receipt, qualified backup, or publication is emitted. DBX11 (NotRun): Publish a verified isolated PostgreSQL schema when another schema is already active. Expected: Isolated receipt is recorded, active routing stays unchanged, old schema is not replaced and no external events are emitted. DBX12 (NotRun): Restore generation A after its authority was revoked, while B is live; attempt activation of recovered generation C. Expected: A never resumes writes. C needs fresh authority and atomic generation change; exactly one active writer remains.

### Revision 66: Backend recovery protocol

These additions specify behavior to implement; they neither replace current APIs nor claim Storage capability qualification.

**Data contract.** A recovery request binds `(tenant, book, operation_id, archive_id, archive_digest, source_checkpoint, target_slot, mode, schema_version)`. An attempt ID identifies transport or worker activity only. An isolated restore receipt adds target instance/generation, expected archive digest, verified-record/edge coverage and the target commit reference. A separate activation record adds the observed prior active generation, new generation, current authority/policy revision, and fence. Do not include credentials or raw protected payloads in receipts.

**Ordering and crash recovery.** Select and freeze one authorised cut → verify archived bytes and ancestor closure → stage into a unique inactive target → verify exact typed records, edges, owner evidence and schema → publish an isolated receipt with the staged transaction → reauthorize → atomically switch writer generation if requested. Transport loss after commit enters OutcomeUnknown. Look up the original operation and receipt on an authoritative connection. If lookup is unavailable, return Unknown and keep the target inactive; do not create a fresh schema or treat the backup as activated. After activation has committed, a lost response resolves the active generation record before competing work can proceed.

**Migration and compatibility.** Keep legacy dump codecs and PostgreSQL isolated recovery entry points. Add typed evidence alongside them until old callers have been inventoried and validated. A limited export remains usable for its original purpose, but cannot qualify as a full backup unless it independently proves scope completeness. Stage using a supported schema, compare owner references as well as counts, and prove old readers/writers can coexist before activating an online migration.

**Evidence and rollback.** Test at every publication boundary. A checksum verifies bytes, not completeness, authorization or durability. A successful restore only qualifies the exact backend/configuration, archive, schema and failure model exercised. Keep old routing until cutover. After new writes start, rollback is permitted only with verified lossless representation and fencing; otherwise retain read-only evidence and use forward repair. A manual reset on a live Book is not an acceptable test.


## Revision 107: Scoped persistence, backup and restore

Added 167 missing companions for verified planned adapter paths. Keep existing Graph and store adapters intact until supported behaviors pass parity. [dump.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/dump.rs) captures capped per-kind rows and then separately reads edges. Restore reinstates records before edges, makes stored sessions inactive, and requalifies designated restored records. Neither the resulting count nor the logical dump alone proves an isolated, complete recovery. [choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) uses PostgreSQL for live deployment when explicitly configured; its health label is not a connection check, and it deliberately refuses to fall back to Neo4j.

Implement in dependency order: canonical scoped IDs and schema; atomic record and relationship outcomes; exact Book, Document, Ledger and Event binding; coherent snapshot and backup; isolated recovery and verification; then governed publication. A verified checksum is not a coherent data cut or permission to serve restored data. See [Rev107 acceptance](DATABASE-CUTOVER-ACCEPTANCE-107.md) before any production rollout.


## Revision 108: Provider readiness, connection admission and operations

Added 161 implementation companions for capability negotiation, configuration, connections, diagnostics, errors, maintenance, observability, registries and resources. [postgres.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/postgres.rs) opens a replacement client when it has no usable warm client, and keeps successful returned clients below the configured idle vector capacity. That comparison is not an admission bound on concurrently checked-out connections. [choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) names PostgreSQL only when VIMBAI_POSTGRES_URL is present. The kind helper reports the nominated provider without opening it. Preserve the existing lack of an implicit hosted fallback.

Implement accepted configuration and capability epochs before lease admission and typed failure outcomes. Separate health evidence from identity and availability; run isolated maintenance with staged verification. Keep current compatibility paths, native execution and existing API/error distinctions until [Rev108 acceptance](DATABASE-OPERATIONS-ACCEPTANCE-108.md) and required provider parity pass.


## Revision 109: Provider implementation boundaries

Added 201 companion designs for named storage providers. Existing implementations remain unchanged and planned paths are not live capabilities. [choose.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/choose.rs) selects PostgreSQL as the configured deployment provider without implicit fallback to another backend. [file.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/file.rs) writes a .writing candidate, synchronizes the candidate file and then renames it after a deadline check; that path does not show synchronization of the containing directory after rename or a cross-process lock. [sqlite.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/sqlite.rs) requests WAL on normal on-disk open; its isolated recovery path checks integrity and checkpoint state and verifies DELETE mode before publishing a standalone database.

Keep deployment routing and Graph compatibility, then implement provider-specific admission, scoped record and transaction parity, and isolated recovery before expanding capability declarations. Separate local/native operating guarantees from simulated conformance and from verified live PostgreSQL behavior. Use [Rev109 acceptance](DATABASE-PROVIDER-ACCEPTANCE-109.md).


## Revision 110: Cross-component storage qualification

Added 222 remaining companions in the checked directory trees. All 1240 enumerated adapter module paths now have either a source file or a co-located companion in the cumulative handoff. This does not mean their runtime behavior exists or has been qualified. [lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/lib.rs) gives BookScope a subject, Book and optional seek ID and defaults Graph atomic posting receipts to unsupported. An optional legacy seek value is not by itself a validated snapshot cursor. [query.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/query.rs) accepts numeric and string page sizes, falls back for unreadable values, and clamps to a caller-supplied upper bound. That compatibility behavior does not qualify complete scoped results.

First adopt stable scoped identity and compatibility boundaries. Then verify transaction and cut semantics on each provider, before enabling component bindings, isolated migration and qualified distributed behavior. Security, Privacy, Tenancy and Ledger retain their existing authorities and Storage must not weaken them. Require the [Rev110 acceptance evidence](DATABASE-INTEGRATION-ACCEPTANCE-110.md) for the relevant cutover; live PostgreSQL recovery remains NotRun.

---

## Reconciled contract: Database adapter — consolidated architecture

> Merged unchanged from the former design overlay. It describes a design scope rather than one source file. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Database adapter — consolidated architecture

Status: D2 candidate, local unclaimed design; not frozen. Source baseline: 0801fdb6807c99f985a6a8ace878cf9de42345c6. Evidence: src/lib.rs blob b580d226d0d5bc4027d13eba17136b2f475035cc, characters 24001–48000 inspected in batch 380; earlier inspections and individual backend specifications remain authoritative for their respective details. Full source and consumer reconciliation remain required.

### Authority and integration
The adapter owns durable scoped record persistence, transaction execution, schema migration, snapshot export and receipt resolution. It does not own accounting policy, authentication, role evaluation, currency definitions or external transfers. Common owns exact amounts; ledger kernel owns posting semantics; identity and access control own verified principals and authorization decisions. See src/lib.rs.md, src/migrations.rs.md, src/shared.rs.md, src/sqlite.rs.md, src/postgres.rs.md, src/dump.rs.md and src/fake.rs.md. No new competing monetary or authorization authority is introduced.

### Record-kind authority
Observed JOURNAL_DRAFT and JOURNAL_DRAFT_LINE are distinct from JOURNAL_ENTRY and JOURNAL_LINE. CLOSED_PERIOD is separate. CASH_FLOW_ENTRY and CASH_FLOW_SUMMARY share an edge label; FUND_TRANSACTION and INTERCOMPANY_TRANSACTION also share an edge label. Labels therefore cannot be used as globally unique kind identifiers. Preserve existing labels as migration aliases, not authority. Proposed registry entry: KindId(namespace, stable_name), schema_revision, scope_class, owner_component, allowed_operations, parent_kind, edge_schema, retention_class, legacy_aliases. Validate uniqueness of KindId and unambiguous legacy mapping per schema version. Reject unknown or ambiguous mappings; quarantine rather than guess. Registry revisions are immutable and locally available offline.

### Transaction protocol
Proposed interface (subject to consumer reconciliation): execute(plan: ValidatedMutationPlan, permit: BoundPermit) -> Result<CommitReceipt, StoreFailure>; resolve(operation: ScopedOperationId) -> Result<ReceiptState, StoreFailure>. Plan binds deployment, Book, actor, operation digest, kind registry revision, expected record revisions and ledger policy revision. Begin transaction; check scope and authorization epoch; check idempotency key and digest; lock or compare-and-swap relevant revisions; check period state; validate parent/child kinds and exact financial invariants supplied by ledger authority; write records, edges, audit outbox and receipt; commit. Return only durable receipt. On ambiguous commit resolve before retry. Same key with different digest is conflict. Generic mutation rejects posted journals and lines. Corrections use ledger-authorized compensating postings. Draft edits use revision checks; posting consumes draft revision exactly once. Period reopen requires separate authorization and audit. Concurrent closure and posting must serialize or conflict.

### Backend capability and failure domains
Observed Capabilities contains name, edges and transactions booleans; lacking returns first missing feature. Statement constructor is crate-only but Graph implementations can inspect parameters. Neither fact proves tenant isolation or transaction semantics. Proposed VerifiedCapabilities binds backend identity, schema digest, isolation mode, durable receipt support, scoped snapshot support and conformance evidence. Reject deployment requiring unavailable guarantees; never silently downgrade to file or memory storage. SQLite and PostgreSQL must implement equivalent logical contracts; legacy Neo4j is migration-only pending verification. MemoryGraph is simulation, not durability evidence. Each Book receives independently enforced resource budgets, bounded queues and cancellation; shared database outage remains an explicit shared failure domain. No arbitrary business-record ceilings. Scoped export, restore staging and generation fencing follow dump contract. Offline operation uses locally authoritative policy revisions and explicitly bounded delegation; remote revocation cannot be guaranteed while disconnected.

### Security and diagnostics
Only verified scope and bound permits reach mutation execution. Raw headers and caller JSON cannot mint authority. Parameterized queries, registry-controlled identifiers, scoped indexes and foreign keys are required. Statement Debug currently includes parameters; replace with redacted diagnostics. Existing StoreError variants carry strings and Display exposes them; public errors must contain stable code, retry classification and correlation ID, with protected diagnostic detail separately retained. NotFound remains indistinguishable from unauthorized cross-scope lookup where appropriate. Encryption and key lifecycle are deployment security responsibilities; authorized processing plaintext boundaries must be documented. Backups preserve exact decimal and registry revisions; restore cannot resurrect revoked authority.

### Acceptance criteria
1. Every legacy kind resolves uniquely or is quarantined; repeated edge labels do not merge records.
2. Cross-Book parent, child and edge mutations are refused without side effects.
3. Generic update/delete of posted entries and lines is refused.
4. Draft posting is atomic and idempotent under concurrent requests.
5. Concurrent period closure/posting produces a valid serial outcome.
6. Inject failure after each mutation step; no partial posting or orphan line survives.
7. Lost commit response resolves to the original durable receipt; changed digest conflicts.
8. Backend missing required verified capability fails readiness without fallback.
9. SQLite and PostgreSQL pass identical scoped mutation and restore vectors.
10. Public errors and debug logs contain no secret parameters or cross-Book identifiers.
11. Resource exhaustion in one Book is contained within configured budgets; shared risks are measured.
12. Restore preserves exact amounts and kind revisions, and rejects stale authorization generations.

### Freeze blockers
Remaining lib.rs ranges, complete backend and wire review, registry consumer inventory, nested instructions, migration SQL and runtime conformance. D4 requires exact agreed interfaces and integration evidence; D5 requires explicit freeze approval. No implementation or runtime tests performed.

---

## Reconciled contract: Database source directory integration contract

> Merged unchanged from the former design overlay. It describes a design scope rather than one source file. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Database source directory integration contract

Status: D2 candidate, unclaimed local design; not frozen. Source baseline 0801fdb6807c99f985a6a8ace878cf9de42345c6. Evidence: lib.rs blob b580d226d0d5bc4027d13eba17136b2f475035cc, characters 60001–72000 inspected in this batch. Remaining source and consumers require review.

### Authority and dependency order
Parent DESIGN.md owns storage architecture. lib.rs owns public storage boundary; columns.rs owns validated projections; amounts.rs and read.rs delegate exact values to common; query.rs owns typed filters and pagination; migrations.rs owns schema transitions; shared.rs owns Book-shared access; write.rs owns receipt projection. sqlite.rs and postgres.rs implement the same transactional contract; neo4j_client.rs and file.rs remain legacy migration adapters until capability evidence supports more. fake.rs supplies deterministic test behavior, dump.rs owns snapshot interchange, choose.rs selects a verified backend. No adapter owns accounting policy or identity issuance.

### Proposed integration interfaces
Use opaque AuthorizedBookScope and AuthorizedPlatformOperation from the authorization boundary, never construct from request strings. Bind deployment, Book, principal, action, kind, policy revision, membership revision and expiry. Backend receives a validated operation with immutable record key, expected revision, schema revision and idempotency digest. Return committed receipt or typed failure including UnknownCommit; resolve unknown outcomes by receipt lookup before retry. Cross-Book membership discovery accepts only verified subject and returns authorized membership projections, not arbitrary property queries. Platform operations require deployment-scoped grants, separate from Book grants. No generic escape hatch for domain callers.

### Read and mutation algorithms
Resolve kind and scope; validate schema and allowlisted fields; select a coherent snapshot; execute indexed predicates on every endpoint of a relationship; verify cardinality; project only permitted fields. For unique reads, zero means NotFound, one means success, more means IntegrityViolation; do not select first. For list reads use stable composite ordering and snapshot-bound continuation, never silently truncate. Account line reads verify parent, line and account share deployment and Book, and line belongs to the requested parent kind. Deduplicate by scoped line identity, not amount. Reject inconsistent edges and record evidence without leaking foreign data.

For mutations begin transaction; recheck authorization and record revision; reject ownership, kind and ID changes; apply validated patch; check affected cardinality and referential invariants; append audit and receipt; commit. Zero affected rows is NotFound or revision conflict, not success. A delete with dependencies follows explicit domain policy, never generic detach for posted records. Restore uses a distinct scoped staging capability and cannot reuse unrestricted platform creation. Identity lookup uses a dedicated unique normalized index, with secrets excluded from ordinary projections.

### Security, resilience and resources
Treat payload, filters, stored rows and backend errors as untrusted. Bind values; resolve identifiers only from registry. Return stable redacted errors and correlation IDs; privileged evidence is separately protected. Scope quotas, pagination, cancellation and transaction deadlines are deployment policies; no fixed business ceilings. On partition or uncertain commit fail closed for mutations; allow explicitly marked authorized snapshot reads only. Offline grants require local revocation policy and pinned revisions. Recovery validates receipt, schema, scope and audit chain before activation. Safe Rust application code; external driver trust boundaries separately audited.

### Acceptance and freeze gates
1. Foreign parent with local account edge cannot expose a line.
2. Foreign line with local parent is rejected.
3. Duplicate unique lookup returns integrity error.
4. Missing delete never returns committed success.
5. Ownership and ID patch rejected before mutation.
6. Stale revision leaves all records unchanged.
7. Arbitrary cross-Book property lookup denied.
8. Book grant cannot invoke platform lookup or restore.
9. Pagination ties return every row once at pinned snapshot.
10. Lost commit acknowledgement resolves same receipt without duplicate write.
11. Audit failure rolls back mutation.
12. Backend error containing credentials is redacted.
13. SQLite and PostgreSQL pass same fault-injection corpus.
14. Unsupported legacy capability fails before writes.
Freeze only after actual consumers, nested instructions, backend SQL, public types and migration compatibility are reconciled; runtime conformance is separate.

No more use of neo4j any more.

### VIMBAI SCRIPTS

### Comprehensive operational automation, deployment, verification, maintenance, release engineering, backup, recovery and offline distribution design

| Property                     | Specification                                                                                                  |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                                                                         |
| Target directory             | scripts/                                                                                                       |
| Master design document       | SCRIPTS-DESIGN.md                                                                                              |
| Normative contract           | SCRIPTS-CONTRACT.md                                                                                            |
| Architectural classification | Operational automation and engineering orchestration                                                           |
| Verified repository commit   | 99a04887c5d16bd90253a57c2c37637e79cfc61b                                                                       |
| Development strategy         | Expand and strengthen existing scripts                                                                         |
| Target design readiness      | D4                                                                                                             |
| Deployment models            | Local, hosted, self-hosted, distributed, federated and air-gapped                                              |
| Fundamental requirements     | Correctness, security, resilience, portability, repeatability, scalability, recoverability and non-duplication |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory

I accessed the repository through the Repository Manager, retrieved the complete recursive inventory of `scripts/` and read all five existing scripts in full.

The [verified repository directory](https://github.com/Benwellonedge28/Vimbai/tree/99a04887c5d16bd90253a57c2c37637e79cfc61b/scripts?utm_source=chatgpt.com) currently contains:

```text
scripts/
├── backup_neo4j.sh
├── deploy.sh
├── make_offline_bundle.sh
├── preflight.sh
└── restore_neo4j.sh
```

| Existing file          | Size         | Executable |
| ---------------------- | ------------ | ---------- |
| backup_neo4j.sh        | 1,219 bytes  | Yes        |
| deploy.sh              | 2,227 bytes  | Yes        |
| make_offline_bundle.sh | 1,577 bytes  | Yes        |
| preflight.sh           | 5,807 bytes  | Yes        |
| restore_neo4j.sh       | 1,153 bytes  | Yes        |
| Total                  | 11,983 bytes | 5 files    |

There are currently no subdirectories, script-specific governance documents, tests or dedicated operational contracts within `scripts/`.

The directory is not a Rust crate. It is a repository-level automation component and should remain distinct from the Rust workspace.

### 2\. Existing script responsibilities

### 2.1 `backup_neo4j.sh`

The existing script:

* Creates timestamped backup directories.

* Defaults to `/tmp/vimbai-backups`.

* Attempts an offline database dump using `neo4j-admin`.

* Falls back to a Cypher export using `cypher-shell` and APOC.

* Compresses the backup into a `.tar.gz` archive.

* Uses configurable connection environment variables.

* Defaults to the database name `vimbai`.

* Enables Bash strict error handling.

Identified deficiencies include a default development password, credentials passed through command arguments, missing backup integrity verification, missing encryption, insufficient consistency guarantees and no explicit backup manifest.

The fallback export also requires verification of server-side export configuration and the relationship between server and local filesystem paths.

### 2.2 `restore_neo4j.sh`

The existing script:

* Accepts a compressed backup archive.

* Creates a temporary extraction directory.

* Extracts the archive.

* Attempts restoration through `neo4j-admin`.

* Falls back to executing a Cypher export.

* Prints restoration completion messages.

Critical deficiencies include:

* No archive authenticity verification.

* No explicit validation of archive contents before extraction.

* No reliable manifest-based backup format identification.

* No confirmation of the intended restoration target.

* No explicit isolation from production databases.

* No guaranteed temporary directory cleanup.

* No post-restoration integrity verification.

* A success message can be printed even when neither restoration tool is available.

This script must not be considered production-safe in its current form.

### 2.3 `deploy.sh`

The existing deployment script:

* Accepts a Kubernetes overlay name.

* Resolves the overlay under `infrastructure/kubernetes/overlays/`.

* Applies the overlay through `kubectl apply -k`.

* Discovers Deployments dynamically from the configured namespace.

* Restarts discovered Deployments.

* Waits for every discovered Deployment to become ready.

* Collects pod diagnostics when readiness fails.

* Returns a non-zero exit status when rollout verification fails.

An important existing strength is that the script does not maintain a fixed list of application Deployments.

However, the current implementation restarts every Deployment in the namespace, not only those belonging to the intended release. It also uses a fixed 300-second rollout timeout and does not explicitly verify the Kubernetes context, cluster identity, release image digests or database migration compatibility.

The script was designed to compensate for mutable `:latest` image references. The long-term design should deploy immutable release artifacts rather than rely on unconditional restarts.

### 2.4 `make_offline_bundle.sh`

The existing script:

* Resolves the repository root.

* Builds the `vimbai_local` Rust package in release mode.

* Copies the resulting `vimbai-local` executable.

* Generates a README describing local operation.

* Produces a directory intended for transfer to an offline machine.

The existing documentation describes local storage through `store.json`, local JWT secret generation and default loopback operation.

These are claims embedded in the script and must be reconciled with the current local runtime implementation.

The script does not currently establish:

* Target operating-system and architecture compatibility.

* Locked dependency resolution.

* Fully offline build operation.

* Artifact integrity manifests.

* Release signatures.

* Software bill of materials.

* Native runtime dependency verification.

* Safe publication of completed bundles.

* Independent offline installation tests.

An offline-capable runtime bundle and an offline-capable build environment are separate deliverables.

### 2.5 `preflight.sh`

The existing preflight script is the largest automation component.

It currently orchestrates:

* Rust formatting verification.

* Clippy with warnings treated as errors.

* Building the local and synchronisation executables.

* Workspace tests.

* Temporary PostgreSQL provisioning where tools are available.

* Go gateway verification.

* Flutter dependency resolution, formatting, analysis and tests.

* Explicit reporting of some unavailable toolchains.

* Aggregation of command failures.

The existing script recognises that tests which silently skip must not be mistaken for successful verification.

However, several deficiencies remain:

* The `rust` argument does not actually restrict execution to Rust checks.

* PostgreSQL uses a fixed test port, `55499`.

* PostgreSQL provisioning failure can leave required tests skipped without changing the final exit status.

* Cleanup is not protected by a comprehensive signal and exit trap.

* Temporary PostgreSQL startup failures can leave temporary directories behind.

* An externally supplied test database connection is not explicitly verified as isolated from production.

* Dependency resolution may require internet access.

* Missing Go or Flutter toolchains can still produce a successful process exit.

* Results are primarily human-readable rather than machine-verifiable.

* The script assumes particular Cargo output paths.

### 3\. Initial findings register

| ID       | Finding                                                         | Priority |
| -------- | --------------------------------------------------------------- | -------- |
| SCR-F001 | Flat directory with mixed operational responsibilities          | Medium   |
| SCR-F002 | Default database password in backup and restoration scripts     | Critical |
| SCR-F003 | Restoration can falsely report success                          | Critical |
| SCR-F004 | Backup archive extraction lacks explicit safety validation      | Critical |
| SCR-F005 | No backup authenticity or integrity manifest                    | High     |
| SCR-F006 | Restoration target identity not explicitly verified             | Critical |
| SCR-F007 | Neo4j backup consistency requirements not established           | High     |
| SCR-F008 | Database backup coverage limited to Neo4j scripts               | High     |
| SCR-F009 | Deployment restarts unrelated namespace workloads               | High     |
| SCR-F010 | Mutable image deployment workaround                             | High     |
| SCR-F011 | No explicit cluster identity verification                       | Critical |
| SCR-F012 | Fixed deployment timeout                                        | Medium   |
| SCR-F013 | No deployment concurrency protection                            | High     |
| SCR-F014 | No explicit migration compatibility gate                        | High     |
| SCR-F015 | Offline bundle lacks artifact integrity manifest                | High     |
| SCR-F016 | Offline bundle lacks target compatibility metadata              | High     |
| SCR-F017 | Offline build and offline execution not distinguished           | High     |
| SCR-F018 | Embedded runtime documentation requires reconciliation          | High     |
| SCR-F019 | Preflight target selection is ineffective                       | Medium   |
| SCR-F020 | Fixed PostgreSQL test port                                      | High     |
| SCR-F021 | Incomplete temporary resource cleanup                           | High     |
| SCR-F022 | Required verification can be skipped with successful exit       | Critical |
| SCR-F023 | No explicit production database exclusion for test provisioning | Critical |
| SCR-F024 | No structured execution evidence                                | High     |
| SCR-F025 | No common operational error contract                            | High     |
| SCR-F026 | No consistent cancellation and interruption contract            | High     |
| SCR-F027 | No script-specific automated tests                              | High     |
| SCR-F028 | No common secret-handling contract                              | Critical |
| SCR-F029 | No formal destructive-operation approval contract               | Critical |
| SCR-F030 | No operational capability and compatibility registry            | High     |

These findings are based on the five inspected scripts. Cross-component verification is necessary before finalising implementation decisions.

### 4\. Verified cross-component relationships

I also inspected the directory inventories of `rust/xtask/`, `infrastructure/` and `.github/workflows/`, together with relevant source files and workflow definitions at the same pinned commit.

These inspections reveal several important architectural constraints.

### 4.1 Existing XTASK component

The repository already contains a substantial Rust-based repository tooling component:

```text
rust/xtask/
├── Cargo.toml
├── XTASK-DESIGN.md
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── deploy.rs
│   ├── preflight.rs
│   ├── safety.rs
│   ├── boundaries.rs
│   ├── documentation.rs
│   ├── manifests.rs
│   ├── images.rs
│   ├── workflows.rs
│   ├── workspace.rs
│   ├── settings.rs
│   ├── repository.rs
│   └── ...
└── tests/
    ├── deploy_rollout.rs
    ├── preflight_coverage.rs
    ├── dependency_rules.rs
    ├── repository_rules.rs
    ├── standing_rules.rs
    ├── workflow_references.rs
    └── ...
```

The complete inventory contains 58 entries, including directories.

The existing XTASK implementation already owns repository validation, generated documentation, architectural dependency verification, workflow verification, deployment verification and preflight coverage checks.

The expanded `scripts/` directory must not become a second XTASK implementation.

Scripts shall orchestrate existing commands. XTASK shall remain responsible for repository-specific analysis, generation and validation logic.

### 4.2 Existing deployment verification

The inspected `rust/xtask/src/deploy.rs` explicitly references:

```text
scripts/deploy.sh
```

It checks that deployments are discovered dynamically and that workflows do not revert to restarting a fixed Deployment name.

Consequently, relocating `deploy.sh` without preserving its entry point or updating the associated XTASK checks would introduce a repository regression.

### 4.3 Existing preflight verification

The inspected `rust/xtask/src/preflight.rs` compares commands found in CI workflows with commands found directly in:

```text
scripts/preflight.sh
```

Splitting preflight into modular scripts will therefore require coordinated changes to the existing verification mechanism.

A thin compatibility wrapper alone may not satisfy the current source-scanning implementation.

### 4.4 Existing database architecture

The inspected database adapter at:

```text
rust/crates/adapters/database/src/choose.rs
```

explicitly establishes that:

* PostgreSQL is the deployment store under ADR-007.

* `VIMBAI_POSTGRES_URL` identifies the configured deployment database.

* No automatic database fallback is permitted.

* Neo4j is no longer a deployment store.

* The existing `vimbai-store-move` utility supports migration from Neo4j.

This means the existing Neo4j backup and restoration scripts should be classified as legacy migration and recovery utilities, rather than the primary backup mechanism for current Vimbai deployments.

### 4.5 Existing infrastructure inconsistency

The inspected Compose configuration still contains a Neo4j service and supplies Neo4j connection settings to application containers.

This conflicts with the inspected deployment database selector.

The scripts component must not conceal this inconsistency by independently selecting a database backend. It must require the authoritative database and infrastructure configurations to be reconciled.

### 4.6 Existing CI/CD workflows

The repository contains workflows including:

```text
.github/workflows/
├── ci-main.yml
├── cd-production.yml
├── cd-staging.yml
├── cd-rollback.yml
├── docker-publish.yml
├── iac-validate.yml
├── security-scan.yml
├── observability.yml
├── registry-cleanup.yml
├── release-automation.yml
├── documentation-import.yml
├── library-ci.yml
├── repo-management.yml
└── README.md
```

The production and staging workflows invoke `scripts/deploy.sh`.

The rollback workflow, however, implements its own image replacement and rollout logic and defaults to rolling back only the gateway.

The inspected production workflow also checks a `KUBE_CONFIG` variable without visibly binding that variable to the production secret in the workflow.

These require reconciliation with the proposed unified operational entry points.

### 4.7 Existing Makefile

The root Makefile already provides a thin command interface for:

* Preflight.

* Workspace tests.

* Formatting.

* Clippy.

* Repository rules.

* Documentation verification.

* Deployment verification.

* Workflow verification.

* Image verification.

* Release builds.

The Makefile shall remain a thin developer-facing command interface, not an independent implementation of operational procedures.

### 5\. Additional cross-component findings

| ID       | Finding                                                                             | Priority |
| -------- | ----------------------------------------------------------------------------------- | -------- |
| SCR-F031 | Neo4j scripts no longer align with the primary deployment database                  | Critical |
| SCR-F032 | Compose database configuration conflicts with the deployment database selector      | Critical |
| SCR-F033 | XTASK deployment checks depend on the existing root script path                     | High     |
| SCR-F034 | XTASK preflight checks depend on commands appearing directly in the existing script | High     |
| SCR-F035 | Rollback workflow duplicates deployment orchestration                               | High     |
| SCR-F036 | Default rollback covers only the gateway                                            | Critical |
| SCR-F037 | Production workflow kubeconfig check lacks a visible variable binding               | High     |
| SCR-F038 | Production and staging image-build inventories require reconciliation               | High     |
| SCR-F039 | Workflow rollback inputs are interpolated directly into shell source                | Critical |
| SCR-F040 | Deployment and rollback lack a unified release identity contract                    | High     |

### PART II — PURPOSE AND ARCHITECTURAL RESPONSIBILITIES

### 6\. Fundamental purpose

The `scripts/` component shall become Vimbai's central operational automation and engineering orchestration layer.

It shall coordinate existing application binaries, repository tooling, infrastructure tools, database utilities, build systems and verification mechanisms through consistent, secure and independently verifiable operational procedures.

It shall support:

* Repository preparation.

* Development environment preparation.

* Dependency management.

* Build orchestration.

* Test orchestration.

* Preflight verification.

* Continuous integration.

* Release preparation.

* Artifact packaging.

* Artifact verification.

* Deployment.

* Upgrades.

* Rollback.

* Database administration.

* Backup and restoration.

* Disaster recovery.

* Offline distribution.

* Air-gapped installation.

* Independent self-hosting.

* Distributed deployment.

* Operational maintenance.

* Diagnostics.

* Security verification.

* Resource-aware execution.

* Incident response.

* Operational evidence generation.

Scripts shall coordinate these activities without implementing the underlying financial, application, security or persistence algorithms.

### 7\. Architectural position

Developer

CI/CD

Independent operator

### Scripts

Operational orchestration and execution control

Preflight and verification

Build and packaging

Deployment and upgrades

Backup and recovery

Offline distribution

Operational maintenance

XTASK

Application CLI

Cargo

Infrastructure

Database tools

Platform tools

Authoritative application and financial components

Financial invariants remain independently enforced

### 8\. Non-duplication boundaries

| Component               | Authoritative responsibility              | Scripts responsibility                                 |
| ----------------------- | ----------------------------------------- | ------------------------------------------------------ |
| Ledger Core             | Financial recording and invariants        | Invoke authorised verification and recovery interfaces |
| Ledger Services         | Ledger operations                         | Coordinate approved operational commands               |
| Accounting              | Accounting principles and calculations    | Run accounting verification suites                     |
| Database adapters       | Persistence and transaction semantics     | Invoke supported database administration tools         |
| XTASK                   | Repository analysis and verification      | Orchestrate XTASK commands                             |
| Runtime                 | Application execution and concurrency     | Start, stop and supervise operational commands         |
| Security                | Application security enforcement          | Invoke security checks                                 |
| Identity                | Authentication and identity               | Use authorised operational identities                  |
| RBAC and ABAC           | Authorisation decisions                   | Respect established permissions                        |
| Audit                   | Authoritative operational audit records   | Produce execution evidence for ingestion               |
| Events                  | Event processing                          | Invoke supported operational interfaces                |
| Offline Sync            | Synchronisation correctness               | Coordinate offline and synchronisation verification    |
| Cache                   | Cache semantics                           | Invoke supported cache maintenance                     |
| Monitoring              | Metrics, alerts and observation           | Collect operational health evidence                    |
| Docker                  | Container build definitions               | Invoke container builds                                |
| Compose                 | Container deployment configuration        | Orchestrate Compose operations                         |
| Kubernetes              | Cluster deployment manifests              | Apply and verify approved manifests                    |
| Infrastructure Security | Infrastructure protection                 | Invoke infrastructure security verification            |
| Legal and Policies      | Legal obligations                         | Respect applicable operational requirements            |
| CI/CD workflows         | Hosted execution triggers and permissions | Provide reusable operational entry points              |
| Makefile                | Developer command shortcuts               | Provide underlying executable procedures               |

### 9\. Fundamental automation principle

A script shall never become an alternative implementation of an authoritative Vimbai capability.

For example:

* A restoration script shall not reconstruct ledger balances.

* A migration script shall not reinterpret accounting entries.

* A security script shall not implement its own cryptographic algorithm.

* A deployment script shall not maintain a competing service catalogue.

* A verification script shall not duplicate repository analysis already owned by XTASK.

* A synchronisation script shall not independently resolve financial conflicts.

Complex repository-specific automation logic should be implemented in the existing safe-Rust XTASK component or another appropriate authoritative tool. Shell scripts should remain thin, inspectable orchestration entry points.

### PART III — COMPREHENSIVE DIRECTORY STRUCTURE

### 10\. Proposed expanded root structure

```text
scripts/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── SCRIPTS-DESIGN.md
├── SCRIPTS-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── SCRIPT-REGISTER.md
├── EXECUTION-MODEL.md
├── COMPATIBILITY.md
│
├── backup_neo4j.sh
├── deploy.sh
├── make_offline_bundle.sh
├── preflight.sh
├── restore_neo4j.sh
│
├── bin/
├── lib/
├── configuration/
├── governance/
├── capabilities/
├── compatibility/
├── prerequisites/
├── bootstrap/
├── environment/
├── development/
├── dependencies/
├── build/
├── testing/
├── preflight/
├── verification/
├── ci/
├── artifacts/
├── packaging/
├── release/
├── deployment/
├── upgrades/
├── rollback/
├── database/
├── migration/
├── backup/
├── restoration/
├── recovery/
├── disaster_recovery/
├── continuity/
├── offline/
├── air_gapped/
├── self_hosting/
├── distributed/
├── federation/
├── security/
├── secrets/
├── identity/
├── concurrency/
├── resilience/
├── resources/
├── maintenance/
├── monitoring/
├── diagnostics/
├── incidents/
├── performance/
├── cleanup/
├── integrations/
├── legacy/
├── specifications/
├── contracts/
├── evidence/
├── tests/
├── fixtures/
├── benchmarks/
├── examples/
├── runbooks/
└── docs/
```

The five existing root scripts shall remain available during migration to preserve existing repository consumers.

They shall eventually delegate to their canonical implementations, subject to coordinated XTASK and workflow verification.

The directory shall not contain an independent `Cargo.toml`, financial service implementation or competing application runtime.

### PART IV — EXECUTION FOUNDATION

### 11\. Operational command entry points

```text
bin/
├── README.md
├── vimbai-ops
├── vimbai-bootstrap
├── vimbai-preflight
├── vimbai-build
├── vimbai-test
├── vimbai-package
├── vimbai-release
├── vimbai-deploy
├── vimbai-upgrade
├── vimbai-rollback
├── vimbai-backup
├── vimbai-restore
├── vimbai-recover
├── vimbai-offline
├── vimbai-diagnostics
└── vimbai-verify
```

These are proposed entry points, not currently existing executables.

Each shall delegate to an authoritative operational procedure.

A unified command interface could expose:

```bash
scripts/bin/vimbai-ops preflight --profile full

scripts/bin/vimbai-ops deploy \
  --environment staging \
  --release-manifest release.json \
  --dry-run

scripts/bin/vimbai-ops backup \
  --installation-ref installation-a \
  --profile deployment

scripts/bin/vimbai-ops offline \
  --target aarch64-unknown-linux-gnu
```

The interface shall be versioned and documented before implementation.

### 12\. Shared shell orchestration library

```text
lib/
├── README.md
├── foundation/
│   ├── bootstrap.sh
│   ├── repository_root.sh
│   ├── execution_context.sh
│   ├── arguments.sh
│   └── exit_status.sh
├── execution/
│   ├── command.sh
│   ├── subprocess.sh
│   ├── timeout.sh
│   ├── cancellation.sh
│   └── signals.sh
├── filesystem/
│   ├── temporary_directory.sh
│   ├── safe_path.sh
│   ├── atomic_publication.sh
│   └── cleanup.sh
├── configuration/
│   ├── load_configuration.sh
│   ├── validate_configuration.sh
│   └── configuration_reference.sh
├── logging/
│   ├── log.sh
│   ├── progress.sh
│   ├── redact.sh
│   └── summary.sh
├── tools/
│   ├── detect.sh
│   ├── require.sh
│   └── version.sh
├── safety/
│   ├── dry_run.sh
│   ├── confirmation.sh
│   ├── target_guard.sh
│   └── destructive_guard.sh
└── evidence/
    ├── execution_receipt.sh
    ├── result_reference.sh
    └── artifact_reference.sh
```

The shared library shall contain only small, reusable orchestration functions.

Complex structured parsing, policy evaluation, cryptographic verification, distributed coordination and repository analysis shall be delegated to suitable authoritative tools.

### 13\. Execution lifecycle

* Resolve — Identify the requested operation and its execution context.

* Validate — Validate configuration, tools, permissions and target identity.

* Plan — Determine required actions and expected effects.

* Authorise — Establish applicable approval and operational authority.

* Prepare — Acquire resources, locks and recovery prerequisites.

* Execute — Invoke authoritative tools and record their outcomes.

* Verify — Confirm actual postconditions.

* Finalise — Publish completed artifacts and execution evidence.

* Clean up — Release temporary resources without destroying required recovery evidence.

An operation shall not report success merely because its final command returned successfully.

Success requires verification of the operation's defined postconditions.

### PART V — CONFIGURATION AND GOVERNANCE

### 14\. Configuration structure

```text
configuration/
├── README.md
├── profiles/
│   ├── development.toml
│   ├── testing.toml
│   ├── staging.toml
│   ├── production.toml
│   ├── constrained.toml
│   ├── offline.toml
│   └── air-gapped.toml
├── execution/
│   ├── timeouts.toml
│   ├── retry-policy.toml
│   └── cancellation-policy.toml
├── resources/
│   ├── resource-budgets.toml
│   ├── concurrency-budgets.toml
│   └── storage-budgets.toml
├── tools/
│   ├── tool-requirements.toml
│   └── compatibility-references.toml
├── safety/
│   ├── operation-classification.toml
│   ├── approval-requirements.toml
│   └── target-restrictions.toml
└── examples/
    ├── local-operator.example.toml
    └── independent-installation.example.toml
```

The proposed configuration files shall contain operational orchestration settings only.

They shall not duplicate application configuration, deployment manifests, supported Book definitions, financial rules or database backend selection.

Production credentials shall never be committed to these files.

### 15\. Configuration precedence

The operational configuration model shall distinguish:

* Mandatory repository and safety constraints.

* Authoritative deployment and application configuration.

* Approved operational profiles.

* Installation-specific configuration.

* Explicitly permitted environment overrides.

* Validated command arguments.

An override shall not weaken mandatory safety constraints.

Every effective configuration shall have traceable provenance.

### 16\. Governance structure

```text
governance/
├── ownership/
│   ├── script-ownership.md
│   ├── operation-ownership.md
│   └── integration-ownership.md
├── standards/
│   ├── shell-standards.md
│   ├── safe-rust-boundary.md
│   ├── documentation-standards.md
│   └── naming-standards.md
├── approvals/
│   ├── operational-approval.md
│   ├── production-approval.md
│   ├── destructive-operation-approval.md
│   └── emergency-approval.md
├── changes/
│   ├── script-change-review.md
│   ├── compatibility-review.md
│   └── operational-risk-review.md
└── lifecycle/
    ├── script-registration.md
    ├── script-deprecation.md
    └── script-retirement.md
```

### 17\. Script registry

Every executable operational entry point shall be registered with:

| Metadata                   | Purpose                             |
| -------------------------- | ----------------------------------- |
| Operation identity         | Stable identifier                   |
| Canonical entry point      | Authoritative execution path        |
| Owner                      | Responsible component or maintainer |
| Version                    | Compatibility identity              |
| Supported environments     | Valid execution scope               |
| Required tools             | Explicit prerequisites              |
| Required authority         | Operational permissions             |
| Side effects               | Expected modifications              |
| Destructive classification | Applicable approval requirements    |
| Dry-run support            | Planning capability                 |
| Retry classification       | Safe retry conditions               |
| Recovery procedure         | Failure handling                    |
| Evidence requirements      | Verification obligations            |

The registry should reference existing authoritative repository metadata where available rather than introduce a competing repository catalogue.

### PART VI — CAPABILITIES, COMPATIBILITY AND PREREQUISITES

### 18\. Capability structure

```text
capabilities/
├── discovery/
│   ├── discover_host.sh
│   ├── discover_toolchains.sh
│   ├── discover_container_tools.sh
│   └── discover_available_resources.sh
├── profiles/
│   ├── developer-capabilities.md
│   ├── build-capabilities.md
│   ├── deployment-capabilities.md
│   ├── recovery-capabilities.md
│   └── offline-capabilities.md
└── verification/
    ├── verify_required_capabilities.sh
    └── report_missing_capabilities.sh
```

### 19\. Compatibility structure

```text
compatibility/
├── operating_systems/
│   ├── linux.md
│   ├── macos.md
│   ├── windows.md
│   └── wsl.md
├── architectures/
│   ├── x86_64.md
│   ├── aarch64.md
│   ├── arm.md
│   └── extension-contract.md
├── shells/
│   ├── bash.md
│   └── portability-contract.md
├── toolchains/
│   ├── rust.md
│   ├── go.md
│   ├── flutter.md
│   └── dart.md
├── infrastructure/
│   ├── docker.md
│   ├── compose.md
│   └── kubernetes.md
└── databases/
    ├── postgresql.md
    ├── sqlite.md
    └── legacy-neo4j.md
```

The listed environments are compatibility targets requiring verification, not a declaration that every environment is already supported.

Windows support, for example, may initially require a verified Bash environment or an existing native operational interface.

### 20\. Prerequisites structure

```text
prerequisites/
├── check.sh
├── host/
│   ├── operating_system.sh
│   ├── architecture.sh
│   ├── permissions.sh
│   └── filesystem.sh
├── tools/
│   ├── rust.sh
│   ├── go.sh
│   ├── flutter.sh
│   ├── docker.sh
│   ├── kubectl.sh
│   └── postgresql.sh
├── connectivity/
│   ├── network_requirements.sh
│   ├── registry_access.sh
│   └── offline_requirements.sh
└── resources/
    ├── available_memory.sh
    ├── available_storage.sh
    └── execution_budget.sh
```

Prerequisite checks shall not silently install packages, elevate privileges or modify the host.

Any installation operation must be explicitly requested and separately authorised.

### PART VII — BOOTSTRAP AND DEVELOPMENT ENVIRONMENT

### 21\. Bootstrap structure

```text
bootstrap/
├── bootstrap.sh
├── repository/
│   ├── verify_repository.sh
│   ├── verify_revision.sh
│   ├── prepare_workspace.sh
│   └── verify_repository_state.sh
├── toolchains/
│   ├── prepare_rust.sh
│   ├── prepare_go.sh
│   ├── prepare_flutter.sh
│   └── verify_toolchains.sh
├── configuration/
│   ├── prepare_local_configuration.sh
│   ├── validate_configuration.sh
│   └── prepare_environment.sh
├── installations/
│   ├── developer.sh
│   ├── build_host.sh
│   ├── deployment_host.sh
│   └── offline_host.sh
└── verification/
    ├── verify_bootstrap.sh
    └── bootstrap_receipt.sh
```

Bootstrap shall be repeatable and shall not overwrite existing user configuration without explicit authority.

### 22\. Environment structure

```text
environment/
├── discovery/
│   ├── discover_environment.sh
│   └── report_environment.sh
├── preparation/
│   ├── prepare_development.sh
│   ├── prepare_testing.sh
│   └── prepare_build.sh
├── isolation/
│   ├── isolated_workspace.sh
│   ├── isolated_configuration.sh
│   └── isolated_test_environment.sh
├── validation/
│   ├── validate_environment.sh
│   ├── validate_paths.sh
│   └── validate_permissions.sh
└── cleanup/
    ├── cleanup_environment.sh
    └── verify_cleanup.sh
```

### 23\. Development structure

```text
development/
├── setup.sh
├── start.sh
├── stop.sh
├── restart.sh
├── status.sh
├── local/
│   ├── build_runtime.sh
│   ├── start_runtime.sh
│   └── verify_runtime.sh
├── containers/
│   ├── start_compose.sh
│   ├── stop_compose.sh
│   └── inspect_compose.sh
├── gateway/
│   ├── build_gateway.sh
│   └── test_gateway.sh
├── applications/
│   ├── prepare_flutter.sh
│   ├── run_flutter.sh
│   └── test_flutter.sh
└── repository/
    ├── format.sh
    ├── lint.sh
    ├── check.sh
    └── regenerate.sh
```

Development scripts shall invoke existing runtime binaries, Compose configurations and XTASK commands.

They shall not implement alternative development servers or application handlers.

### PART VIII — DEPENDENCY MANAGEMENT

### 24\. Dependencies structure

```text
dependencies/
├── inspect.sh
├── verify.sh
├── fetch.sh
├── rust/
│   ├── verify_lockfile.sh
│   ├── fetch_locked.sh
│   ├── vendor.sh
│   └── verify_vendor.sh
├── go/
│   ├── verify_modules.sh
│   ├── download_modules.sh
│   └── verify_module_checksums.sh
├── flutter/
│   ├── resolve_dependencies.sh
│   ├── verify_lockfile.sh
│   └── prepare_offline_cache.sh
├── system/
│   ├── inspect_native_dependencies.sh
│   └── verify_native_dependencies.sh
├── security/
│   ├── dependency_audit.sh
│   ├── vulnerability_scan.sh
│   └── licence_verification.sh
└── offline/
    ├── prepare_dependency_bundle.sh
    └── verify_dependency_bundle.sh
```

Dependency versions shall remain authoritative in their respective package manifests and lockfiles.

Scripts shall not maintain an independent dependency version catalogue.

Release verification shall reject unapproved lockfile modifications and unresolved dependency inconsistencies.

### PART IX — BUILD ORCHESTRATION

### 25\. Build structure

```text
build/
├── build.sh
├── plan.sh
├── rust/
│   ├── workspace.sh
│   ├── local_runtime.sh
│   ├── api_server.sh
│   ├── sync_server.sh
│   ├── worker.sh
│   └── repository_tools.sh
├── gateway/
│   ├── build.sh
│   └── verify_binary.sh
├── applications/
│   └── flutter/
│       ├── android.sh
│       ├── ios.sh
│       ├── web.sh
│       └── desktop.sh
├── containers/
│   ├── build_images.sh
│   ├── verify_images.sh
│   └── export_images.sh
├── targets/
│   ├── resolve_target.sh
│   ├── native.sh
│   └── cross_compile.sh
├── profiles/
│   ├── development.sh
│   ├── release.sh
│   ├── constrained.sh
│   └── offline.sh
├── reproducibility/
│   ├── verify_build_inputs.sh
│   ├── record_build_provenance.sh
│   └── compare_build_outputs.sh
└── verification/
    ├── verify_build.sh
    ├── verify_binary_identity.sh
    └── verify_target_compatibility.sh
```

The individual build entry points shall correspond to verified application packages.

Platform-specific builds shall be marked unsupported or blocked where their required toolchains are unavailable.

### 26\. Build requirements

| Requirement     | Required behaviour                                    |
| --------------- | ----------------------------------------------------- |
| Source identity | Pin the repository revision                           |
| Dependencies    | Respect authoritative lockfiles                       |
| Toolchains      | Record actual toolchain versions                      |
| Target          | Explicitly identify architecture and operating system |
| Features        | Use approved application feature profiles             |
| Resources       | Respect execution budgets                             |
| Outputs         | Discover actual build artifact paths                  |
| Integrity       | Generate artifact digests                             |
| Reproducibility | Verify reproducibility where supported                |
| Failure         | Never publish incomplete builds                       |

Cargo shall remain responsible for Rust dependency resolution and compilation.

Dockerfiles shall remain responsible for container build definitions.

### PART X — TESTING AND PREFLIGHT

### 27\. Testing structure

```text
testing/
├── test.sh
├── plan.sh
├── rust/
│   ├── workspace.sh
│   ├── unit.sh
│   ├── integration.sh
│   ├── documentation.sh
│   └── binary_processes.sh
├── gateway/
│   ├── vet.sh
│   └── test.sh
├── flutter/
│   ├── format_check.sh
│   ├── analyze.sh
│   ├── unit.sh
│   ├── widget.sh
│   └── integration.sh
├── database/
│   ├── postgresql/
│   │   ├── provision.sh
│   │   ├── verify_isolation.sh
│   │   ├── run_tests.sh
│   │   └── cleanup.sh
│   ├── sqlite/
│   │   ├── prepare.sh
│   │   └── run_tests.sh
│   └── conformance/
│       └── run_authoritative_suite.sh
├── application/
│   ├── end_to_end.sh
│   ├── local_runtime.sh
│   └── sync_runtime.sh
├── financial/
│   ├── ledger_verification.sh
│   ├── accounting_verification.sh
│   └── financial_conformance.sh
├── resilience/
│   ├── interruption.sh
│   ├── restart.sh
│   ├── recovery.sh
│   └── concurrency.sh
└── results/
    ├── collect.sh
    ├── classify.sh
    └── summarize.sh
```

The financial verification scripts shall invoke existing authoritative test suites.

They shall not implement their own financial correctness assertions independently of the owning components.

### 28\. Preflight structure

```text
preflight/
├── run.sh
├── plan.sh
├── profiles/
│   ├── full.sh
│   ├── rust.sh
│   ├── gateway.sh
│   ├── flutter.sh
│   ├── infrastructure.sh
│   ├── documentation.sh
│   ├── constrained.sh
│   └── release.sh
├── checks/
│   ├── formatting.sh
│   ├── linting.sh
│   ├── compilation.sh
│   ├── workspace.sh
│   ├── repository_rules.sh
│   ├── dependencies.sh
│   ├── infrastructure.sh
│   └── security.sh
├── provisioning/
│   ├── test_database.sh
│   ├── test_binaries.sh
│   └── test_environment.sh
├── coverage/
│   ├── verify_ci_parity.sh
│   ├── verify_required_checks.sh
│   └── report_unchecked.sh
└── results/
    ├── collect.sh
    ├── classify.sh
    └── publish.sh
```

### 29\. Preflight result semantics

The existing distinction between failed and skipped checks shall be strengthened.

| Result         | Meaning                                                 |
| -------------- | ------------------------------------------------------- |
| Passed         | Check executed and satisfied its requirements           |
| Failed         | Check executed and detected a failure                   |
| Blocked        | Required prerequisite unavailable                       |
| Skipped        | Check intentionally omitted under an applicable profile |
| Not applicable | Check does not apply to the selected operation          |
| Indeterminate  | Available evidence cannot establish the result          |
| Cancelled      | Execution was interrupted                               |

A required check that did not execute shall not be classified as passed.

### 30\. Preflight execution profiles

### Proposed preflight coverage

Illustrative profile comparison, not current implementation status.

| Check                 | Rust | Full | Release |
| --------------------- | ---- | ---- | ------- |
| Formatting            |      |      |         |
| Clippy                |      |      |         |
| Rust workspace tests  |      |      |         |
| PostgreSQL tests      |      |      |         |
| Gateway checks        |      |      |         |
| Flutter checks        |      |      |         |
| Infrastructure checks |      |      |         |
| Repository rules      |      |      |         |
| Artifact integrity    |      |      |         |
| Release provenance    |      |      |         |
| Offline installation  |      |      |         |
| Recovery verification |      |      |         |

The final check matrix shall be derived from actual repository requirements and reconciled with CI.

### 31\. Temporary PostgreSQL provisioning

The existing temporary PostgreSQL mechanism shall be expanded to support:

* Unique execution-owned data directories.

* Collision-resistant port or socket allocation.

* Isolated database credentials.

* Explicit database identity verification.

* Concurrent preflight executions.

* Guaranteed cleanup on ordinary termination.

* Recovery of abandoned test resources.

* Configurable resource budgets.

* Structured provisioning evidence.

* Explicit blocked status when required tests cannot execute.

Production databases shall never be used as temporary test databases.

### PART XI — REPOSITORY VERIFICATION AND CI

### 32\. Verification structure

```text
verification/
├── verify.sh
├── repository/
│   ├── workspace.sh
│   ├── boundaries.sh
│   ├── safety.sh
│   ├── documentation.sh
│   ├── workflows.sh
│   ├── images.sh
│   ├── manifests.sh
│   ├── settings.sh
│   └── reachability.sh
├── application/
│   ├── routes.sh
│   ├── contracts.sh
│   ├── ownership.sh
│   └── compatibility.sh
├── infrastructure/
│   ├── compose.sh
│   ├── kubernetes.sh
│   ├── deployment.sh
│   └── monitoring.sh
├── operational/
│   ├── backup.sh
│   ├── restoration.sh
│   ├── offline_bundle.sh
│   └── release.sh
└── evidence/
    ├── collect.sh
    └── verify.sh
```

Each repository verification script shall invoke the corresponding existing XTASK capability where available.

### 33\. CI structure

```text
ci/
├── run.sh
├── jobs/
│   ├── rust.sh
│   ├── gateway.sh
│   ├── flutter.sh
│   ├── infrastructure.sh
│   ├── documentation.sh
│   └── security.sh
├── preparation/
│   ├── prepare_runner.sh
│   ├── prepare_dependencies.sh
│   └── prepare_test_services.sh
├── execution/
│   ├── execute_job.sh
│   ├── collect_results.sh
│   └── classify_failure.sh
├── artifacts/
│   ├── prepare_artifacts.sh
│   └── verify_artifacts.sh
└── compatibility/
    ├── local_ci_parity.sh
    └── workflow_contract.sh
```

CI workflows shall own their execution triggers, runner selection, hosted permissions and environment protection.

Scripts shall provide reusable procedures that can also execute outside GitHub infrastructure.

Vimbai's engineering operations shall not depend exclusively on a single CI provider.

### PART XII — ARTIFACTS AND PACKAGING

### 34\. Artifacts structure

```text
artifacts/
├── inventory.sh
├── verify.sh
├── provenance/
│   ├── source_revision.sh
│   ├── toolchain_identity.sh
│   └── build_identity.sh
├── integrity/
│   ├── generate_checksums.sh
│   ├── verify_checksums.sh
│   └── verify_manifest.sh
├── signatures/
│   ├── sign_artifacts.sh
│   └── verify_signatures.sh
├── sbom/
│   ├── generate.sh
│   └── verify.sh
├── publication/
│   ├── stage.sh
│   ├── publish.sh
│   └── verify_publication.sh
└── retention/
    ├── inspect.sh
    ├── plan_cleanup.sh
    └── cleanup.sh
```

### 35\. Packaging structure

```text
packaging/
├── package.sh
├── binaries/
│   ├── local_runtime.sh
│   ├── server_runtime.sh
│   └── operator_tools.sh
├── containers/
│   ├── image_bundle.sh
│   └── registry_bundle.sh
├── applications/
│   ├── mobile.sh
│   ├── desktop.sh
│   └── web.sh
├── source/
│   ├── source_archive.sh
│   └── dependency_archive.sh
├── documentation/
│   ├── operator_documentation.sh
│   ├── legal_documents.sh
│   └── installation_documentation.sh
├── archives/
│   ├── zip.sh
│   ├── tar.sh
│   └── verify_archive.sh
└── verification/
    ├── verify_contents.sh
    ├── verify_manifest.sh
    └── verify_installability.sh
```

### 36\. Unified artifact bundle

Where a complete deliverable is distributed as an archive, the preferred model shall be one coherent bundle with a SHA-256 manifest.

```text
vimbai-release-<version>-<target>.zip
└── vimbai/
    ├── RELEASE.json
    ├── MANIFEST.json
    ├── SHA256SUMS
    ├── README.md
    ├── bin/
    ├── configuration/
    ├── documentation/
    ├── legal/
    ├── licences/
    ├── sbom/
    ├── signatures/
    └── provenance/
```

The exact contents shall depend on the release type.

Archive creation shall not include private keys, production credentials, customer databases or unrelated workspace files.

Checksums establish content integrity against a trusted reference. Authenticity requires an appropriate signature or independently trusted distribution mechanism.

### PART XIII — RELEASE ENGINEERING

### 37\. Release structure

```text
release/
├── prepare.sh
├── verify.sh
├── publish.sh
├── identity/
│   ├── resolve_version.sh
│   ├── verify_source_revision.sh
│   └── generate_release_manifest.sh
├── preparation/
│   ├── verify_readiness.sh
│   ├── prepare_changelog.sh
│   └── prepare_artifacts.sh
├── compatibility/
│   ├── application_compatibility.sh
│   ├── database_compatibility.sh
│   ├── protocol_compatibility.sh
│   └── configuration_compatibility.sh
├── channels/
│   ├── development.sh
│   ├── staging.sh
│   ├── stable.sh
│   └── operator_defined.sh
├── publication/
│   ├── publish_binaries.sh
│   ├── publish_images.sh
│   ├── publish_bundles.sh
│   └── verify_publication.sh
└── promotion/
    ├── plan_promotion.sh
    ├── verify_approval.sh
    └── promote_release.sh
```

### 38\. Release lifecycle

* Pin the source revision.

* Resolve and verify build inputs.

* Execute required preflight checks.

* Build release artifacts.

* Verify compatibility and integrity.

* Generate manifests, SBOM and provenance.

* Sign applicable artifacts.

* Deploy the candidate to an authorised test environment.

* Verify application and recovery behaviour.

* Obtain required release approval.

* Promote the same verified artifacts.

* Verify publication and preserve release evidence.

Production promotion should use the same immutable artifacts that passed the required verification gates, rather than rebuilding potentially different artifacts after approval.

### PART XIV — DEPLOYMENT

### 39\. Deployment structure

```text
deployment/
├── deploy.sh
├── plan.sh
├── verify.sh
├── targets/
│   ├── resolve_target.sh
│   ├── verify_installation.sh
│   ├── verify_environment.sh
│   └── verify_authority.sh
├── local/
│   ├── install.sh
│   ├── start.sh
│   ├── stop.sh
│   └── verify.sh
├── compose/
│   ├── plan.sh
│   ├── validate.sh
│   ├── apply.sh
│   ├── rollout.sh
│   └── verify.sh
├── kubernetes/
│   ├── context/
│   │   ├── resolve_context.sh
│   │   ├── verify_cluster_identity.sh
│   │   └── verify_namespace.sh
│   ├── manifests/
│   │   ├── render.sh
│   │   ├── validate.sh
│   │   └── inspect_changes.sh
│   ├── workloads/
│   │   ├── discover_release_workloads.sh
│   │   ├── verify_workload_ownership.sh
│   │   └── verify_image_digests.sh
│   ├── execution/
│   │   ├── apply.sh
│   │   ├── rollout.sh
│   │   └── wait_for_readiness.sh
│   └── verification/
│       ├── verify_rollout.sh
│       ├── verify_release_identity.sh
│       └── collect_diagnostics.sh
├── gates/
│   ├── pre_deployment.sh
│   ├── migration_compatibility.sh
│   ├── resource_capacity.sh
│   └── post_deployment.sh
└── evidence/
    ├── deployment_plan.sh
    ├── deployment_receipt.sh
    └── deployment_summary.sh
```

### 40\. Existing deployment script reconciliation

The existing `scripts/deploy.sh` shall be preserved as a compatibility entry point.

Its implementation shall progressively transition from:

```text
Apply overlay
    ↓
Discover every Deployment in namespace
    ↓
Restart every Deployment
    ↓
Wait for readiness
```

To:

```text
Verify intended cluster and installation
    ↓
Resolve approved release manifest
    ↓
Render authoritative infrastructure configuration
    ↓
Discover release-owned workloads
    ↓
Verify immutable image identities
    ↓
Validate migration and resource prerequisites
    ↓
Apply authorised deployment plan
    ↓
Verify every affected workload
    ↓
Verify application health and release identity
    ↓
Publish deployment evidence
```

### 41\. Deployment invariants

Deployment automation shall:

* Never select production implicitly.

* Never trust an unverified current Kubernetes context.

* Never restart unrelated workloads.

* Never use a fixed service inventory that becomes stale.

* Never report readiness solely from a successful apply command.

* Never bypass migration compatibility checks.

* Never automatically replace financial data.

* Never expose production credentials through diagnostics.

* Never assume that every installation uses Kubernetes.

Deployment configuration remains authoritative under `infrastructure/`.

### PART XV — UPGRADES AND ROLLBACK

### 42\. Upgrades structure

```text
upgrades/
├── plan.sh
├── execute.sh
├── verify.sh
├── compatibility/
│   ├── version_compatibility.sh
│   ├── schema_compatibility.sh
│   ├── configuration_compatibility.sh
│   └── protocol_compatibility.sh
├── preparation/
│   ├── verify_backup.sh
│   ├── verify_capacity.sh
│   ├── verify_recovery_plan.sh
│   └── verify_approval.sh
├── strategies/
│   ├── local_upgrade.sh
│   ├── rolling_upgrade.sh
│   ├── staged_upgrade.sh
│   └── maintenance_upgrade.sh
└── verification/
    ├── verify_upgrade.sh
    ├── verify_data_access.sh
    └── verify_application_health.sh
```

### 43\. Rollback structure

```text
rollback/
├── plan.sh
├── execute.sh
├── verify.sh
├── release/
│   ├── resolve_previous_release.sh
│   ├── verify_release_artifacts.sh
│   └── verify_release_compatibility.sh
├── application/
│   ├── rollback_binary.sh
│   ├── rollback_configuration.sh
│   └── verify_application.sh
├── infrastructure/
│   ├── rollback_compose.sh
│   ├── rollback_kubernetes.sh
│   └── verify_workloads.sh
├── database/
│   ├── assess_schema_compatibility.sh
│   ├── assess_recovery_requirements.sh
│   └── block_unsafe_rollback.sh
└── evidence/
    ├── rollback_plan.sh
    └── rollback_receipt.sh
```

### 44\. Rollback classification

| Operation               | Meaning                                                    |
| ----------------------- | ---------------------------------------------------------- |
| Application rollback    | Restore a compatible earlier application release           |
| Configuration rollback  | Restore an approved configuration                          |
| Infrastructure rollback | Restore compatible infrastructure state                    |
| Database recovery       | Restore or recover authorised persisted state              |
| Financial correction    | Authoritative financial correction under application rules |

These operations must not be conflated.

An application rollback must not automatically restore an older database snapshot, because doing so could remove legitimately committed financial transactions.

The existing rollback workflow shall be reconciled with the unified release and deployment contracts.

### PART XVI — DATABASE OPERATIONS

### 45\. Database structure

```text
database/
├── inspect.sh
├── verify.sh
├── discovery/
│   ├── resolve_database_reference.sh
│   ├── verify_database_identity.sh
│   └── verify_database_role.sh
├── postgresql/
│   ├── prerequisites.sh
│   ├── connection_check.sh
│   ├── inspect_version.sh
│   ├── inspect_capacity.sh
│   ├── verify_configuration.sh
│   └── maintenance/
│       ├── inspect_health.sh
│       └── invoke_approved_maintenance.sh
├── sqlite/
│   ├── inspect_database.sh
│   ├── verify_integrity.sh
│   ├── inspect_storage.sh
│   └── invoke_approved_maintenance.sh
├── compatibility/
│   ├── verify_schema.sh
│   ├── verify_application_version.sh
│   └── verify_backend_support.sh
└── safety/
    ├── verify_test_database.sh
    ├── verify_production_target.sh
    └── verify_destructive_authority.sh
```

### 46\. Database authority

The database adapter remains responsible for selecting the appropriate application persistence backend.

Scripts shall consume authoritative backend information rather than infer the active database from installed tools.

The existence of `neo4j-admin`, `psql` or an SQLite executable does not establish that the corresponding database is Vimbai's authoritative store.

### PART XVII — MIGRATION

### 47\. Migration structure

```text
migration/
├── plan.sh
├── execute.sh
├── verify.sh
├── database/
│   ├── preconditions.sh
│   ├── schema_migration.sh
│   ├── verify_migration.sh
│   └── migration_receipt.sh
├── store/
│   ├── discover_source.sh
│   ├── verify_destination.sh
│   ├── invoke_store_move.sh
│   ├── verify_migration_results.sh
│   └── approve_cutover.sh
├── legacy/
│   ├── neo4j_to_postgresql.sh
│   ├── neo4j_to_sqlite.sh
│   └── legacy_migration_verification.sh
├── installations/
│   ├── local_to_hosted.sh
│   ├── hosted_to_self_hosted.sh
│   └── installation_relocation.sh
├── safety/
│   ├── verify_source_preservation.sh
│   ├── verify_destination_isolation.sh
│   └── verify_recovery_plan.sh
└── evidence/
    ├── migration_plan.sh
    ├── migration_progress.sh
    └── migration_receipt.sh
```

The existing `vimbai-store-move` utility shall remain authoritative for supported store migrations.

Scripts shall not independently translate ledger records, account identities, financial amounts or transaction histories.

Migration success shall require verification through the authoritative database and financial verification interfaces.

### PART XVIII — BACKUP

### 48\. Backup structure

```text
backup/
├── backup.sh
├── plan.sh
├── verify.sh
├── discovery/
│   ├── resolve_backup_scope.sh
│   ├── resolve_backend.sh
│   └── verify_source_identity.sh
├── postgresql/
│   ├── logical/
│   │   ├── create.sh
│   │   └── verify.sh
│   ├── physical/
│   │   ├── create.sh
│   │   └── verify.sh
│   └── point_in_time/
│       ├── verify_prerequisites.sh
│       └── verify_recovery_coverage.sh
├── sqlite/
│   ├── consistent_backup.sh
│   └── verify_backup.sh
├── local_runtime/
│   ├── resolve_storage.sh
│   ├── invoke_supported_backup.sh
│   └── verify_backup.sh
├── application/
│   ├── configuration_backup.sh
│   ├── metadata_backup.sh
│   └── recovery_material_reference.sh
├── infrastructure/
│   ├── deployment_configuration.sh
│   └── installation_metadata.sh
├── protection/
│   ├── encrypt.sh
│   ├── sign.sh
│   └── verify_integrity.sh
├── storage/
│   ├── local.sh
│   ├── remote.sh
│   └── offline.sh
├── retention/
│   ├── evaluate_policy.sh
│   ├── plan_expiration.sh
│   └── execute_approved_expiration.sh
└── evidence/
    ├── backup_manifest.sh
    └── backup_receipt.sh
```

### 49\. Backup manifest

Every backup shall have a manifest identifying:

```text
BackupManifest
├── backup_identity
├── installation_reference
├── source_database_reference
├── backend_reference
├── application_release_reference
├── schema_version_reference
├── backup_method
├── consistency_evidence
├── backup_started_at
├── backup_completed_at
├── recovery_position_reference
├── artifact_inventory
├── integrity_digests
├── encryption_reference
├── signature_reference
├── retention_policy_reference
└── verification_status
```

The manifest shall not contain plaintext credentials or decryption keys.

### 50\. Backup consistency

| Backend or environment            | Required approach                                  |
| --------------------------------- | -------------------------------------------------- |
| PostgreSQL logical                | Supported consistent logical backup                |
| PostgreSQL physical               | Supported physical backup procedure                |
| PostgreSQL point-in-time recovery | Verified base backup and required recovery logs    |
| SQLite                            | Supported consistent database backup mechanism     |
| Local runtime                     | Authoritative runtime storage and backup interface |
| Independent installation          | Installation-specific backup scope                 |
| Legacy Neo4j                      | Explicitly classified legacy backup procedure      |

Copying a live database file without establishing consistency shall not be accepted as a verified backup.

A backup shall not be considered recoverable until appropriate restoration verification has been performed.

### PART XIX — RESTORATION

### 51\. Restoration structure

```text
restoration/
├── plan.sh
├── restore.sh
├── verify.sh
├── validation/
│   ├── verify_backup_manifest.sh
│   ├── verify_integrity.sh
│   ├── verify_authenticity.sh
│   ├── verify_compatibility.sh
│   └── verify_archive_safety.sh
├── preparation/
│   ├── verify_target_identity.sh
│   ├── prepare_isolated_target.sh
│   ├── verify_available_storage.sh
│   └── verify_authority.sh
├── postgresql/
│   ├── logical_restore.sh
│   ├── physical_restore.sh
│   └── point_in_time_restore.sh
├── sqlite/
│   ├── restore_database.sh
│   └── verify_database.sh
├── local_runtime/
│   ├── invoke_supported_restore.sh
│   └── verify_runtime_storage.sh
├── cutover/
│   ├── prepare_cutover.sh
│   ├── verify_cutover_authority.sh
│   └── activate_restored_target.sh
├── verification/
│   ├── verify_database_integrity.sh
│   ├── verify_application_access.sh
│   ├── invoke_financial_verification.sh
│   └── verify_recovery_position.sh
└── evidence/
    ├── restoration_plan.sh
    ├── restoration_receipt.sh
    └── restoration_verification.sh
```

### 52\. Restoration safety model

Backup artifact

Verify identity, integrity and authenticity

Isolated restoration target

No automatic production replacement

Database verification

Check consistency and compatibility

Application verification

Verify supported application access

Financial verification

Invoke authoritative ledger and accounting checks

Approved cutover

Activate only after required verification

The restoration procedure shall explicitly reject:

* Corrupted or incomplete backup artifacts.

* Unsupported backup formats.

* Unverified restoration targets.

* Unsafe archive entries.

* Missing required recovery material.

* Unauthorised production replacement.

* Incompatible database or application versions.

* Missing mandatory verification evidence.

### PART XX — RECOVERY AND DISASTER RECOVERY

### 53\. Recovery structure

```text
recovery/
├── assess.sh
├── plan.sh
├── execute.sh
├── verify.sh
├── application/
│   ├── recover_runtime.sh
│   ├── recover_configuration.sh
│   └── verify_runtime.sh
├── database/
│   ├── assess_database.sh
│   ├── invoke_supported_recovery.sh
│   └── verify_database.sh
├── infrastructure/
│   ├── recover_local_host.sh
│   ├── recover_compose.sh
│   └── recover_kubernetes.sh
├── interrupted_operations/
│   ├── discover_incomplete_operations.sh
│   ├── assess_operation_state.sh
│   ├── resume_supported_operation.sh
│   └── require_manual_reconciliation.sh
└── evidence/
    ├── recovery_plan.sh
    └── recovery_receipt.sh
```

### 54\. Disaster recovery structure

```text
disaster_recovery/
├── assess.sh
├── plan.sh
├── execute.sh
├── scenarios/
│   ├── device_loss.sh
│   ├── host_loss.sh
│   ├── database_loss.sh
│   ├── storage_loss.sh
│   ├── cluster_loss.sh
│   └── regional_outage.sh
├── preparation/
│   ├── verify_recovery_artifacts.sh
│   ├── verify_recovery_environment.sh
│   └── verify_recovery_authority.sh
├── restoration/
│   ├── restore_infrastructure.sh
│   ├── restore_application.sh
│   └── restore_database.sh
├── exercises/
│   ├── plan_exercise.sh
│   ├── execute_exercise.sh
│   └── evaluate_exercise.sh
└── evidence/
    ├── recovery_objectives.sh
    ├── recovery_measurements.sh
    └── disaster_recovery_receipt.sh
```

### 55\. Continuity structure

```text
continuity/
├── offline/
│   ├── verify_local_operation.sh
│   └── verify_reconnection.sh
├── infrastructure/
│   ├── verify_independent_installation.sh
│   └── verify_failure_isolation.sh
├── releases/
│   ├── verify_previous_release_availability.sh
│   └── verify_recovery_artifacts.sh
└── exercises/
    ├── service_interruption.sh
    ├── network_interruption.sh
    └── independent_recovery.sh
```

Recovery time and recovery point objectives shall come from approved operational requirements, rather than arbitrary universal constants.

### PART XXI — OFFLINE DISTRIBUTION

### 56\. Offline structure

```text
offline/
├── make_bundle.sh
├── verify_bundle.sh
├── install.sh
├── runtime/
│   ├── build.sh
│   ├── resolve_artifacts.sh
│   ├── package.sh
│   └── verify.sh
├── dependencies/
│   ├── rust_vendor.sh
│   ├── go_modules.sh
│   ├── flutter_cache.sh
│   └── native_dependencies.sh
├── documentation/
│   ├── installation_guide.sh
│   ├── runtime_documentation.sh
│   └── legal_documents.sh
├── bundles/
│   ├── runtime_bundle.sh
│   ├── development_bundle.sh
│   ├── source_bundle.sh
│   └── recovery_bundle.sh
├── targets/
│   ├── resolve_target.sh
│   ├── verify_target.sh
│   └── verify_native_dependencies.sh
├── integrity/
│   ├── generate_manifest.sh
│   ├── generate_checksums.sh
│   └── verify_signatures.sh
└── verification/
    ├── verify_no_network_install.sh
    ├── verify_no_network_runtime.sh
    ├── verify_local_data_access.sh
    └── verify_offline_recovery.sh
```

### 57\. Offline bundle categories

| Bundle               | Purpose                                                  |
| -------------------- | -------------------------------------------------------- |
| Runtime bundle       | Run Vimbai without internet connectivity                 |
| Development bundle   | Develop Vimbai with locally available dependencies       |
| Build bundle         | Compile approved source without downloading dependencies |
| Recovery bundle      | Recover an authorised installation offline               |
| Container bundle     | Import verified images into an isolated environment      |
| Documentation bundle | Access operational and legal documentation offline       |

The existing `make_offline_bundle.sh` shall be expanded without introducing another local runtime.

### 58\. Resource-constrained operation

Offline bundles shall support environments with:

* Intermittent electricity.

* Limited internet connectivity.

* Limited memory.

* Limited storage.

* Low-powered processors.

* Short available execution windows.

* Expensive network access.

Where technically supported, interrupted build and packaging operations should reuse verified completed artifacts rather than restart all work.

This is particularly important for Vimbai's intended accessibility in environments where reliable electricity and internet access cannot be assumed.

### PART XXII — AIR-GAPPED OPERATION

### 59\. Air-gapped structure

```text
air_gapped/
├── prepare.sh
├── export.sh
├── import.sh
├── verify.sh
├── dependencies/
│   ├── prepare_toolchains.sh
│   ├── prepare_dependency_cache.sh
│   └── verify_dependency_completeness.sh
├── images/
│   ├── export_images.sh
│   ├── verify_images.sh
│   └── import_images.sh
├── registry/
│   ├── prepare_registry_bundle.sh
│   └── import_registry_bundle.sh
├── trust/
│   ├── export_trust_material.sh
│   ├── verify_trust_material.sh
│   └── verify_release_signatures.sh
├── installation/
│   ├── prepare_installation.sh
│   ├── install_release.sh
│   └── verify_installation.sh
└── verification/
    ├── verify_no_external_dependency.sh
    ├── verify_no_unexpected_egress.sh
    └── verify_air_gapped_recovery.sh
```

An air-gapped operation shall not silently contact an external package repository, registry, telemetry service or licensing endpoint.

Any external dependency shall be explicitly identified before transferring the installation bundle.

### PART XXIII — SELF-HOSTING, DISTRIBUTED AND FEDERATED OPERATIONS

### 60\. Self-hosting structure

```text
self_hosting/
├── install.sh
├── upgrade.sh
├── verify.sh
├── preparation/
│   ├── verify_host.sh
│   ├── verify_configuration.sh
│   └── verify_operator_authority.sh
├── profiles/
│   ├── local.sh
│   ├── single_host.sh
│   ├── compose.sh
│   └── kubernetes.sh
├── lifecycle/
│   ├── start.sh
│   ├── stop.sh
│   ├── restart.sh
│   └── retire.sh
├── maintenance/
│   ├── backup.sh
│   ├── restore.sh
│   └── diagnostics.sh
└── evidence/
    ├── installation_receipt.sh
    └── operational_readiness.sh
```

### 61\. Distributed operations structure

```text
distributed/
├── discovery/
│   ├── discover_installations.sh
│   └── verify_installation_references.sh
├── planning/
│   ├── plan_distributed_operation.sh
│   └── verify_operation_scope.sh
├── execution/
│   ├── execute_per_installation.sh
│   ├── coordinate_staged_operation.sh
│   └── isolate_failed_installation.sh
├── verification/
│   ├── verify_installation_results.sh
│   ├── verify_failure_isolation.sh
│   └── verify_partial_completion.sh
└── evidence/
    ├── distributed_operation_receipt.sh
    └── installation_result_summary.sh
```

### 62\. Federation structure

```text
federation/
├── preparation/
│   ├── verify_peer_configuration.sh
│   └── verify_peer_authority.sh
├── lifecycle/
│   ├── invoke_peer_registration.sh
│   ├── invoke_peer_verification.sh
│   └── invoke_peer_retirement.sh
├── compatibility/
│   ├── verify_protocol_compatibility.sh
│   └── verify_release_compatibility.sh
└── diagnostics/
    ├── inspect_peer_health.sh
    └── collect_peer_diagnostics.sh
```

The scripts component shall not implement federation protocols, peer trust algorithms, distributed consensus or synchronisation conflict resolution.

A failure in one independent installation shall not automatically terminate operations in every other installation.

### PART XXIV — SECURITY, SECRETS AND OPERATIONAL IDENTITY

### 63\. Security structure

```text
security/
├── verify.sh
├── source/
│   ├── invoke_source_scan.sh
│   ├── invoke_dependency_scan.sh
│   └── invoke_secret_scan.sh
├── artifacts/
│   ├── verify_signatures.sh
│   ├── verify_provenance.sh
│   └── invoke_artifact_scan.sh
├── infrastructure/
│   ├── invoke_configuration_scan.sh
│   ├── verify_deployment_permissions.sh
│   └── verify_security_prerequisites.sh
├── execution/
│   ├── verify_command_inputs.sh
│   ├── verify_execution_environment.sh
│   └── verify_privilege_boundary.sh
└── evidence/
    ├── collect_security_results.sh
    └── security_verification_receipt.sh
```

### 64\. Secrets structure

```text
secrets/
├── references/
│   ├── resolve_secret_reference.sh
│   └── verify_secret_availability.sh
├── execution/
│   ├── prepare_secret_environment.sh
│   ├── restrict_secret_access.sh
│   └── cleanup_secret_environment.sh
├── protection/
│   ├── redact_output.sh
│   ├── verify_no_secret_leakage.sh
│   └── verify_file_permissions.sh
└── lifecycle/
    ├── invoke_secret_rotation.sh
    └── verify_secret_rotation.sh
```

Scripts shall consume secrets through supported secret-management interfaces.

They shall not become a secret manager or independently implement encryption and key custody.

### 65\. Identity structure

```text
identity/
├── operator/
│   ├── verify_operator_identity.sh
│   └── verify_operator_authority.sh
├── service/
│   ├── verify_service_identity.sh
│   └── verify_service_permissions.sh
├── installation/
│   ├── verify_installation_identity.sh
│   └── verify_target_binding.sh
└── evidence/
    ├── authority_reference.sh
    └── identity_verification_receipt.sh
```

### 66\. Mandatory security controls

| Risk                              | Required control                                   |
| --------------------------------- | -------------------------------------------------- |
| Shell command injection           | Validated arguments and safe argument passing      |
| Path traversal                    | Canonical path and scope verification              |
| Archive extraction abuse          | Validated archive contents and isolated extraction |
| Secret leakage                    | Protected secret transport and redaction           |
| Wrong deployment target           | Explicit installation and cluster verification     |
| Excessive privileges              | Least-privilege execution                          |
| Unauthorised destruction          | Scoped approval and precondition verification      |
| Dependency substitution           | Trusted and pinned dependency resolution           |
| Artifact tampering                | Integrity and authenticity verification            |
| Concurrent destructive operations | Authoritative coordination and locking             |
| Untrusted configuration           | Schema validation and provenance                   |
| False success                     | Verified postconditions                            |

Shell scripts shall not construct executable commands from untrusted strings or use unrestricted `eval` for operational input processing.

### PART XXV — CONCURRENCY AND RESILIENCE

### 67\. Concurrency structure

```text
concurrency/
├── planning/
│   ├── resolve_concurrency_budget.sh
│   └── classify_operation_conflicts.sh
├── local/
│   ├── acquire_operation_lock.sh
│   ├── verify_lock_ownership.sh
│   └── release_operation_lock.sh
├── distributed/
│   ├── acquire_authoritative_lease.sh
│   ├── verify_lease_authority.sh
│   └── release_authoritative_lease.sh
├── execution/
│   ├── run_independent_tasks.sh
│   ├── coordinate_dependent_tasks.sh
│   └── collect_task_results.sh
└── recovery/
    ├── inspect_abandoned_operations.sh
    └── reconcile_operation_ownership.sh
```

### 68\. Operation conflict model

| Concurrent operations                        | Proposed treatment                                      |
| -------------------------------------------- | ------------------------------------------------------- |
| Independent read-only diagnostics            | Permit within resource budgets                          |
| Independent builds                           | Permit with isolated output directories                 |
| Independent test databases                   | Permit with isolated resources                          |
| Two deployments to the same installation     | Serialise or reject                                     |
| Two restorations to the same target          | Reject overlapping execution                            |
| Schema migration and incompatible deployment | Coordinate through authoritative migration requirements |
| Backup and restoration                       | Backend-specific coordination                           |
| Cleanup and active artifact publication      | Protect active artifacts                                |
| Operations on separate installations         | Independently execute where safe                        |

Local filesystem locks shall not be mistaken for distributed coordination.

Distributed operations require an appropriate authoritative lease or coordination mechanism with verified ownership and, where required, fencing.

### 69\. Resilience structure

```text
resilience/
├── retry/
│   ├── classify_retry.sh
│   ├── execute_safe_retry.sh
│   └── verify_retry_budget.sh
├── interruption/
│   ├── handle_signal.sh
│   ├── preserve_execution_state.sh
│   └── classify_interruption.sh
├── checkpointing/
│   ├── record_completed_step.sh
│   ├── verify_checkpoint.sh
│   └── resume_operation.sh
├── compensation/
│   ├── assess_compensation.sh
│   └── invoke_supported_compensation.sh
└── verification/
    ├── verify_partial_completion.sh
    ├── verify_recovery_state.sh
    └── verify_final_postconditions.sh
```

### 70\. Operational state model

Proposed execution state model. Interrupted operations may resume only after their actual state has been reconciled.

Retries shall be permitted only when the operation is known to be safely retryable.

A script shall not blindly retry a partially completed financial, migration or restoration operation.

### PART XXVI — RESOURCE AWARENESS

### 71\. Resources structure

```text
resources/
├── discovery/
│   ├── inspect_cpu.sh
│   ├── inspect_memory.sh
│   ├── inspect_storage.sh
│   └── inspect_network.sh
├── budgets/
│   ├── resolve_cpu_budget.sh
│   ├── resolve_memory_budget.sh
│   ├── resolve_storage_budget.sh
│   ├── resolve_time_budget.sh
│   └── resolve_network_budget.sh
├── profiles/
│   ├── constrained.sh
│   ├── standard.sh
│   ├── high_capacity.sh
│   └── operator_defined.sh
├── execution/
│   ├── apply_build_budget.sh
│   ├── apply_test_budget.sh
│   └── apply_concurrency_budget.sh
└── verification/
    ├── verify_resource_requirements.sh
    └── report_resource_exhaustion.sh
```

### 72\. Resource-aware execution planner

### Illustrative build concurrency planner

Available logical CPU cores

4

Available memory

4 GB

Reserved memory

1 GB

Estimated memory per build job

1.5 GB

Illustrative maximum concurrent jobs

### 2

cargo build --jobs 2

Actual memory requirements vary by package, compiler and build profile. This is a planning illustration, not a measured Vimbai resource requirement.

The scripts component shall not impose universal worker counts, memory limits, timeouts or batch sizes.

Operational budgets shall be configurable and constrained by actual host capabilities and authoritative safety requirements.

### PART XXVII — MAINTENANCE AND CLEANUP

### 73\. Maintenance structure

```text
maintenance/
├── plan.sh
├── execute.sh
├── verify.sh
├── repository/
│   ├── inspect_generated_artifacts.sh
│   ├── verify_repository_health.sh
│   └── invoke_repository_maintenance.sh
├── application/
│   ├── inspect_installation.sh
│   ├── verify_runtime_health.sh
│   └── invoke_supported_maintenance.sh
├── database/
│   ├── inspect_database_health.sh
│   └── invoke_supported_maintenance.sh
├── infrastructure/
│   ├── inspect_resources.sh
│   ├── inspect_capacity.sh
│   └── invoke_approved_maintenance.sh
└── scheduling/
    ├── maintenance_operation_contract.md
    └── scheduler_integration.md
```

Maintenance scripts shall not implement a separate persistent scheduler. They shall expose operations that an authorised scheduler or operator can invoke.

### 74\. Cleanup structure

```text
cleanup/
├── plan.sh
├── execute.sh
├── verify.sh
├── temporary/
│   ├── discover_temporary_resources.sh
│   ├── verify_resource_ownership.sh
│   └── cleanup_owned_resources.sh
├── builds/
│   ├── inspect_build_cache.sh
│   └── cleanup_approved_cache.sh
├── artifacts/
│   ├── inspect_expired_artifacts.sh
│   └── cleanup_approved_artifacts.sh
├── containers/
│   ├── inspect_unused_resources.sh
│   └── cleanup_approved_resources.sh
└── protection/
    ├── verify_retention_requirements.sh
    ├── protect_active_resources.sh
    └── block_unsafe_deletion.sh
```

Cleanup shall never remove authoritative financial records, active recovery artifacts or protected legal evidence simply to reclaim storage.

### PART XXVIII — MONITORING AND DIAGNOSTICS

### 75\. Monitoring structure

```text
monitoring/
├── health/
│   ├── verify_application_health.sh
│   ├── verify_database_health.sh
│   └── verify_infrastructure_health.sh
├── observability/
│   ├── verify_monitoring_configuration.sh
│   ├── verify_metrics_availability.sh
│   ├── verify_tracing_availability.sh
│   └── verify_alerting_configuration.sh
├── operations/
│   ├── report_operation_status.sh
│   ├── report_deployment_status.sh
│   └── report_backup_status.sh
└── evidence/
    ├── collect_health_evidence.sh
    └── collect_operational_measurements.sh
```

The existing `infrastructure/monitoring/` component shall remain authoritative for monitoring configuration, alert rules, dashboards and telemetry infrastructure.

### 76\. Diagnostics structure

```text
diagnostics/
├── collect.sh
├── report.sh
├── host/
│   ├── inspect_environment.sh
│   ├── inspect_resources.sh
│   └── inspect_toolchains.sh
├── application/
│   ├── inspect_runtime.sh
│   ├── inspect_gateway.sh
│   ├── inspect_worker.sh
│   └── inspect_sync.sh
├── database/
│   ├── inspect_connection.sh
│   ├── inspect_health.sh
│   └── inspect_compatibility.sh
├── infrastructure/
│   ├── inspect_compose.sh
│   ├── inspect_kubernetes.sh
│   └── inspect_deployment.sh
├── protection/
│   ├── redact_secrets.sh
│   ├── redact_personal_information.sh
│   └── verify_diagnostic_scope.sh
└── bundles/
    ├── create_diagnostic_bundle.sh
    └── verify_diagnostic_bundle.sh
```

Diagnostic bundles shall be local by default.

Uploading a diagnostic bundle to an external service shall require appropriate authority and disclosure.

### PART XXIX — INCIDENT RESPONSE

### 77\. Incidents structure

```text
incidents/
├── assess.sh
├── collect_evidence.sh
├── verify_resolution.sh
├── categories/
│   ├── deployment_failure.sh
│   ├── database_failure.sh
│   ├── storage_failure.sh
│   ├── resource_exhaustion.sh
│   ├── security_incident.sh
│   └── synchronisation_failure.sh
├── containment/
│   ├── invoke_authorised_containment.sh
│   ├── isolate_affected_installation.sh
│   └── preserve_evidence.sh
├── recovery/
│   ├── resolve_recovery_procedure.sh
│   └── invoke_approved_recovery.sh
└── evidence/
    ├── incident_receipt.sh
    └── resolution_receipt.sh
```

Scripts shall not independently decide whether a security incident requires account suspension, quarantine or access revocation.

Those decisions remain with the authoritative security, identity and incident-management mechanisms.

### PART XXX — PERFORMANCE AND BENCHMARKING

### 78\. Performance structure

```text
performance/
├── measure.sh
├── compare.sh
├── application/
│   ├── invoke_runtime_benchmarks.sh
│   ├── invoke_api_benchmarks.sh
│   └── invoke_sync_benchmarks.sh
├── financial/
│   ├── invoke_ledger_benchmarks.sh
│   └── invoke_accounting_benchmarks.sh
├── infrastructure/
│   ├── invoke_deployment_benchmarks.sh
│   └── invoke_storage_benchmarks.sh
├── operations/
│   ├── measure_build.sh
│   ├── measure_backup.sh
│   ├── measure_restoration.sh
│   └── measure_deployment.sh
└── evidence/
    ├── record_environment.sh
    ├── collect_measurements.sh
    └── publish_results.sh
```

### 79\. Benchmarks structure

```text
benchmarks/
├── execution/
│   ├── command_overhead.md
│   ├── orchestration_overhead.md
│   └── concurrent_operations.md
├── packaging/
│   ├── archive_creation.md
│   └── artifact_verification.md
├── recovery/
│   ├── backup_orchestration.md
│   └── restoration_orchestration.md
└── constrained/
    ├── low_memory_execution.md
    ├── limited_storage_execution.md
    └── interrupted_execution.md
```

Scripts-specific benchmarks shall measure operational orchestration rather than duplicate financial benchmarks belonging to Ledger Core or Accounting.

### PART XXXI — INTEGRATION ARCHITECTURE

### 80\. Integrations structure

```text
integrations/
├── repository/
│   ├── XTASK-INTEGRATION.md
│   ├── MAKEFILE-INTEGRATION.md
│   ├── WORKFLOW-INTEGRATION.md
│   └── GOVERNANCE-INTEGRATION.md
├── applications/
│   ├── LOCAL-RUNTIME-INTEGRATION.md
│   ├── API-SERVER-INTEGRATION.md
│   ├── GATEWAY-INTEGRATION.md
│   ├── WORKER-INTEGRATION.md
│   └── SYNC-INTEGRATION.md
├── infrastructure/
│   ├── DOCKER-INTEGRATION.md
│   ├── COMPOSE-INTEGRATION.md
│   ├── KUBERNETES-INTEGRATION.md
│   ├── MONITORING-INTEGRATION.md
│   └── SECURITY-INTEGRATION.md
├── database/
│   ├── DATABASE-ADAPTER-INTEGRATION.md
│   ├── POSTGRESQL-INTEGRATION.md
│   ├── SQLITE-INTEGRATION.md
│   └── STORE-MOVE-INTEGRATION.md
├── financial/
│   ├── LEDGER-VERIFICATION-INTEGRATION.md
│   └── ACCOUNTING-VERIFICATION-INTEGRATION.md
└── platform/
    ├── AUDIT-INTEGRATION.md
    ├── EVENTS-INTEGRATION.md
    ├── NOTIFICATIONS-INTEGRATION.md
    └── OFFLINE-INTEGRATION.md
```

Each integration document shall identify the authoritative interface, supported operations, prerequisites, side effects, failure behaviour and verification requirements.

Proposed integrations must remain provisional until the corresponding interfaces have been inspected.

### PART XXXII — LEGACY OPERATIONS

### 81\. Legacy structure

```text
legacy/
├── README.md
├── neo4j/
│   ├── README.md
│   ├── backup_neo4j.sh
│   ├── restore_neo4j.sh
│   ├── verification/
│   │   ├── verify_legacy_source.sh
│   │   ├── verify_legacy_backup.sh
│   │   └── verify_legacy_restoration.sh
│   └── migration/
│       ├── invoke_store_move.sh
│       └── verify_migration.sh
├── compatibility/
│   ├── existing-entry-points.md
│   └── deprecated-operations.md
└── retirement/
    ├── retirement-criteria.md
    └── migration-completion.md
```

### 82\. Neo4j reconciliation

The existing Neo4j scripts shall not simply be deleted.

They shall be:

* Classified as legacy utilities.

* Hardened against their identified security and restoration deficiencies.

* Restricted to explicitly identified legacy databases.

* Integrated with the existing store migration utility.

* Preserved for applicable migration and recovery requirements.

* Retired only after their legitimate operational dependencies have been resolved.

No new deployment shall select Neo4j merely because these scripts remain present.

### PART XXXIII — OPERATIONAL SPECIFICATIONS

### 83\. Specifications structure

```text
specifications/
├── execution/
│   ├── operation-request.schema.json
│   ├── operation-plan.schema.json
│   ├── execution-context.schema.json
│   └── execution-result.schema.json
├── configuration/
│   ├── operational-profile.schema.json
│   ├── resource-budget.schema.json
│   └── execution-policy.schema.json
├── artifacts/
│   ├── artifact-manifest.schema.json
│   ├── artifact-provenance.schema.json
│   └── artifact-reference.schema.json
├── release/
│   ├── release-manifest.schema.json
│   └── release-compatibility.schema.json
├── deployment/
│   ├── deployment-plan.schema.json
│   └── deployment-receipt.schema.json
├── recovery/
│   ├── backup-manifest.schema.json
│   ├── restoration-plan.schema.json
│   └── recovery-receipt.schema.json
├── verification/
│   ├── check-result.schema.json
│   ├── verification-summary.schema.json
│   └── preflight-result.schema.json
└── evidence/
    ├── execution-receipt.schema.json
    └── operation-evidence.schema.json
```

These schemas shall describe operational interchange contracts.

Existing authoritative schemas and identifiers shall be reused wherever possible.

### 84\. Proposed operation request

```yaml
operation:
  identity: deployment
  contract_version: "1.0"
  execution_mode: dry_run

source:
  repository_revision: null
  release_manifest_ref: null

target:
  installation_ref: null
  environment_ref: staging
  infrastructure_ref: null

authority:
  operator_ref: null
  approval_ref: null

execution:
  resource_profile_ref: standard
  timeout_policy_ref: null
  retry_policy_ref: null
  concurrency_policy_ref: null

verification:
  required_profile_ref: deployment
  evidence_destination_ref: null
```

This is a proposed logical contract, not an existing implemented configuration format.

### 85\. Proposed execution receipt

```text
ExecutionReceipt
├── execution_identity
├── operation_identity
├── operation_contract_version
├── source_revision
├── release_reference
├── target_installation_reference
├── operator_authority_reference
├── effective_configuration_digest
├── execution_started_at
├── execution_completed_at
├── completed_steps
├── failed_steps
├── blocked_steps
├── skipped_steps
├── artifact_references
├── verification_references
├── recovery_state
├── final_status
└── evidence_integrity_reference
```

Execution receipts shall not contain confidential financial records or plaintext credentials.

### 86\. Proposed process exit contract

| Exit code | Meaning                                       |
| --------- | --------------------------------------------- |
| 0         | Requested operation succeeded                 |
| 1         | Execution or verification failed              |
| 2         | Invalid arguments or configuration            |
| 3         | Required prerequisite unavailable             |
| 4         | Authority or approval missing                 |
| 5         | Target identity verification failed           |
| 6         | Conflicting operation detected                |
| 7         | Integrity or authenticity verification failed |
| 8         | Operation partially completed                 |
| 9         | Required recovery or reconciliation           |
| 10        | Result indeterminate                          |
| 130       | Interrupted by SIGINT, where applicable       |
| 143       | Terminated by SIGTERM, where applicable       |

This is a proposed exit-code convention. Existing caller expectations must be reconciled before adoption.

Detailed outcomes shall remain available through structured execution receipts.

### PART XXXIV — NORMATIVE CONTRACTS

### 87\. Contracts structure

```text
contracts/
├── SCRIPT-OWNERSHIP-CONTRACT.md
├── EXECUTION-CONTRACT.md
├── COMMAND-INTERFACE-CONTRACT.md
├── CONFIGURATION-CONTRACT.md
├── CAPABILITY-CONTRACT.md
├── COMPATIBILITY-CONTRACT.md
├── PREREQUISITES-CONTRACT.md
├── BOOTSTRAP-CONTRACT.md
├── ENVIRONMENT-CONTRACT.md
├── DEPENDENCY-CONTRACT.md
├── BUILD-CONTRACT.md
├── TEST-ORCHESTRATION-CONTRACT.md
├── PREFLIGHT-CONTRACT.md
├── CI-PARITY-CONTRACT.md
├── XTASK-INTEGRATION-CONTRACT.md
├── ARTIFACT-CONTRACT.md
├── ARTIFACT-INTEGRITY-CONTRACT.md
├── PACKAGING-CONTRACT.md
├── RELEASE-CONTRACT.md
├── RELEASE-PROMOTION-CONTRACT.md
├── DEPLOYMENT-CONTRACT.md
├── TARGET-IDENTITY-CONTRACT.md
├── UPGRADE-CONTRACT.md
├── ROLLBACK-CONTRACT.md
├── DATABASE-OPERATIONS-CONTRACT.md
├── MIGRATION-CONTRACT.md
├── BACKUP-CONTRACT.md
├── RESTORATION-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── DISASTER-RECOVERY-CONTRACT.md
├── CONTINUITY-CONTRACT.md
├── OFFLINE-BUNDLE-CONTRACT.md
├── AIR-GAPPED-CONTRACT.md
├── SELF-HOSTING-CONTRACT.md
├── DISTRIBUTED-OPERATIONS-CONTRACT.md
├── FEDERATION-BOUNDARY-CONTRACT.md
├── SECURITY-CONTRACT.md
├── SECRET-HANDLING-CONTRACT.md
├── OPERATIONAL-IDENTITY-CONTRACT.md
├── APPROVAL-CONTRACT.md
├── DESTRUCTIVE-OPERATION-CONTRACT.md
├── CONCURRENCY-CONTRACT.md
├── LOCKING-CONTRACT.md
├── RETRY-CONTRACT.md
├── INTERRUPTION-CONTRACT.md
├── CHECKPOINT-CONTRACT.md
├── RESOURCE-BUDGET-CONTRACT.md
├── MAINTENANCE-CONTRACT.md
├── CLEANUP-CONTRACT.md
├── MONITORING-INTEGRATION-CONTRACT.md
├── DIAGNOSTICS-CONTRACT.md
├── INCIDENT-CONTRACT.md
├── PERFORMANCE-CONTRACT.md
├── LEGACY-COMPATIBILITY-CONTRACT.md
├── EVIDENCE-CONTRACT.md
├── ERROR-CONTRACT.md
├── NON-DUPLICATION-CONTRACT.md
└── READINESS-CONTRACT.md
```

Each normative requirement shall have one authoritative location.

The master design, contracts and supporting documentation shall reference one another rather than repeatedly redefine identical requirements.

### PART XXXV — EVIDENCE AND VERIFICATION

### 88\. Evidence structure

```text
evidence/
├── repository/
│   ├── REPOSITORY-BASELINE.md
│   ├── FINDINGS-REGISTER.md
│   └── CONSUMER-INVENTORY.md
├── execution/
│   ├── execution-evidence.md
│   ├── failure-evidence.md
│   └── cancellation-evidence.md
├── builds/
│   ├── build-provenance.md
│   └── reproducibility-evidence.md
├── verification/
│   ├── preflight-evidence.md
│   ├── ci-parity-evidence.md
│   └── test-coverage-evidence.md
├── deployment/
│   ├── deployment-evidence.md
│   └── rollback-evidence.md
├── recovery/
│   ├── backup-evidence.md
│   ├── restoration-evidence.md
│   └── disaster-recovery-evidence.md
├── security/
│   ├── security-verification-evidence.md
│   └── secret-handling-evidence.md
└── readiness/
    ├── verification-results.md
    └── readiness-assessment.md
```

These files shall describe evidence requirements and appropriate non-sensitive verification records.

Actual production execution receipts shall be stored in an authorised operational evidence system, not automatically committed to Git.

### 89\. Evidence traceability

Repository requirement

Governance and accepted architecture

Operational contract

Defined prerequisites and postconditions

Script entry point

Controlled orchestration

Authoritative tool

Actual operation implementation

Verification result

Observed operation outcome

Execution receipt

Traceable and independently reviewable evidence

### PART XXXVI — SCRIPT-SPECIFIC TESTING

### 90\. Tests structure

```text
tests/
├── run.sh
├── unit/
│   ├── arguments/
│   ├── configuration/
│   ├── exit_status/
│   ├── path_validation/
│   ├── redaction/
│   └── cleanup/
├── integration/
│   ├── preflight/
│   ├── build/
│   ├── deployment/
│   ├── backup/
│   ├── restoration/
│   └── offline/
├── security/
│   ├── command_injection/
│   ├── unsafe_archive/
│   ├── secret_leakage/
│   ├── wrong_target/
│   └── unauthorised_destruction/
├── concurrency/
│   ├── concurrent_builds/
│   ├── concurrent_test_databases/
│   ├── deployment_conflicts/
│   └── restoration_conflicts/
├── resilience/
│   ├── interrupted_execution/
│   ├── partial_completion/
│   ├── failed_cleanup/
│   ├── resource_exhaustion/
│   └── unavailable_tools/
├── compatibility/
│   ├── existing_entry_points/
│   ├── xtask_consumers/
│   ├── workflow_consumers/
│   └── makefile_consumers/
└── end_to_end/
    ├── verified_release/
    ├── offline_installation/
    ├── deployment_and_rollback/
    └── backup_and_recovery/
```

Tests shall verify script orchestration behaviour using controlled fixtures and isolated environments.

Authoritative financial tests shall remain within their owning components.

### 91\. Fixtures structure

```text
fixtures/
├── configuration/
│   ├── valid/
│   ├── invalid/
│   └── conflicting/
├── releases/
│   ├── valid/
│   ├── incomplete/
│   └── incompatible/
├── artifacts/
│   ├── valid/
│   ├── corrupted/
│   └── unsigned/
├── deployment/
│   ├── valid_targets/
│   ├── incorrect_targets/
│   └── unrelated_workloads/
├── backups/
│   ├── valid/
│   ├── corrupted/
│   ├── incompatible/
│   └── unsafe_archives/
├── execution/
│   ├── successful/
│   ├── failed/
│   ├── blocked/
│   └── interrupted/
└── tools/
    ├── available/
    ├── unavailable/
    └── simulated_failures/
```

Fixtures shall use synthetic information and shall never include production secrets or customer financial records.

### PART XXXVII — RUNBOOKS AND EXAMPLES

### 92\. Runbooks structure

```text
runbooks/
├── development/
│   ├── PREPARE_DEVELOPMENT_ENVIRONMENT.md
│   ├── RUN_PREFLIGHT.md
│   └── RESOLVE_FAILED_CHECKS.md
├── releases/
│   ├── PREPARE_RELEASE.md
│   ├── VERIFY_RELEASE.md
│   └── PROMOTE_RELEASE.md
├── deployment/
│   ├── DEPLOY_LOCAL.md
│   ├── DEPLOY_COMPOSE.md
│   ├── DEPLOY_KUBERNETES.md
│   ├── UPGRADE_INSTALLATION.md
│   └── ROLLBACK_RELEASE.md
├── database/
│   ├── MIGRATE_DATABASE.md
│   ├── BACKUP_DATABASE.md
│   └── RESTORE_DATABASE.md
├── recovery/
│   ├── RECOVER_INSTALLATION.md
│   ├── RECOVER_AFTER_HOST_LOSS.md
│   ├── RECOVER_AFTER_CLUSTER_LOSS.md
│   └── TEST_DISASTER_RECOVERY.md
├── offline/
│   ├── CREATE_OFFLINE_BUNDLE.md
│   ├── INSTALL_OFFLINE.md
│   ├── PREPARE_AIR_GAPPED_INSTALLATION.md
│   └── VERIFY_OFFLINE_RECOVERY.md
├── incidents/
│   ├── FAILED_DEPLOYMENT.md
│   ├── INTERRUPTED_OPERATION.md
│   ├── CORRUPTED_BACKUP.md
│   ├── WRONG_TARGET_DETECTED.md
│   └── SECRET_EXPOSURE.md
└── maintenance/
    ├── CLEANUP_TEMPORARY_RESOURCES.md
    ├── COLLECT_DIAGNOSTICS.md
    └── VERIFY_OPERATIONAL_HEALTH.md
```

### 93\. Examples structure

```text
examples/
├── development/
├── constrained_host/
├── local_installation/
├── compose_installation/
├── kubernetes_installation/
├── self_hosted_installation/
├── offline_installation/
├── air_gapped_installation/
├── distributed_installations/
├── backup_and_restoration/
└── release_promotion/
```

Examples shall contain verified sample configurations and non-production execution instructions.

### PART XXXVIII — DOCUMENTATION ARCHITECTURE

### 94\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY-BOUNDARIES.md
├── EXECUTION-MODEL.md
├── DEPENDENCY-CONTRACT.md
├── INVARIANTS.md
├── SECURITY-MODEL.md
├── CONCURRENCY-MODEL.md
├── RESILIENCE-MODEL.md
├── RESOURCE-MODEL.md
├── OFFLINE-MODEL.md
├── RECOVERY-MODEL.md
├── IMPLEMENTATION-PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
├── architecture/
│   ├── ORCHESTRATION-BOUNDARIES.md
│   ├── XTASK-BOUNDARY.md
│   ├── APPLICATION-BOUNDARY.md
│   └── INFRASTRUCTURE-BOUNDARY.md
├── execution/
│   ├── OPERATION-LIFECYCLE.md
│   ├── CONFIGURATION.md
│   ├── APPROVAL.md
│   ├── ERROR-HANDLING.md
│   ├── CANCELLATION.md
│   └── RECOVERY.md
├── integration/
│   ├── CI-CD.md
│   ├── MAKEFILE.md
│   ├── XTASK.md
│   ├── DATABASE.md
│   └── INFRASTRUCTURE.md
└── components/
    └── [Per-script design documentation]
```

### 95\. Per-file design documentation standard

Every substantive executable script shall have traceable documentation covering:

| Documentation field | Requirement                                   |
| ------------------- | --------------------------------------------- |
| Purpose             | Why the script exists                         |
| Ownership           | Responsible component                         |
| Scope               | Supported operations                          |
| Exclusions          | Responsibilities owned elsewhere              |
| Inputs              | Arguments and configuration                   |
| Outputs             | Artifacts and results                         |
| Dependencies        | Authoritative tools and interfaces            |
| Preconditions       | Requirements before execution                 |
| Postconditions      | Requirements for success                      |
| Side effects        | Expected changes                              |
| Permissions         | Required operational authority                |
| Security            | Threats and protections                       |
| Concurrency         | Conflict and isolation requirements           |
| Idempotency         | Safe repetition semantics                     |
| Interruption        | Cancellation behaviour                        |
| Recovery            | Partial failure handling                      |
| Resources           | CPU, memory, storage and network requirements |
| Portability         | Supported execution environments              |
| Verification        | Required tests                                |
| Evidence            | Execution traceability                        |
| Compatibility       | Existing consumers                            |
| Readiness           | Actual design and implementation status       |

Documentation shall be substantive rather than generated placeholders.

### PART XXXIX — FUNDAMENTAL NORMATIVE INVARIANTS

### 96\. Scripts invariants

| ID      | Mandatory requirement                                                        |
| ------- | ---------------------------------------------------------------------------- |
| SCR-001 | Scripts shall remain an operational orchestration component                  |
| SCR-002 | Scripts shall not implement financial business logic                         |
| SCR-003 | Ledger Core shall remain authoritative                                       |
| SCR-004 | Accounting shall remain authoritative for accounting calculations            |
| SCR-005 | Database adapters shall remain authoritative for persistence                 |
| SCR-006 | XTASK shall remain authoritative for repository analysis                     |
| SCR-007 | Infrastructure shall remain authoritative for deployment configuration       |
| SCR-008 | Existing entry points shall remain compatible during migration               |
| SCR-009 | Every operation shall have explicit ownership                                |
| SCR-010 | Every executable entry point shall be documented                             |
| SCR-011 | Every operation shall validate its inputs                                    |
| SCR-012 | Untrusted inputs shall not become executable shell source                    |
| SCR-013 | Every modifying operation shall identify its target                          |
| SCR-014 | Production shall never be selected implicitly                                |
| SCR-015 | Destructive operations shall require applicable authority                    |
| SCR-016 | Dry-run operations shall not perform destructive changes                     |
| SCR-017 | Mandatory safety checks shall not be bypassed by ordinary overrides          |
| SCR-018 | Secrets shall not be committed to source control                             |
| SCR-019 | Production credentials shall not have insecure defaults                      |
| SCR-020 | Secrets shall not appear in ordinary logs                                    |
| SCR-021 | Diagnostic evidence shall be appropriately redacted                          |
| SCR-022 | Operations shall use least privilege                                         |
| SCR-023 | Privilege escalation shall not occur silently                                |
| SCR-024 | Dependencies shall be resolved through authoritative manifests               |
| SCR-025 | Release builds shall use verified source revisions                           |
| SCR-026 | Build artifacts shall have integrity evidence                                |
| SCR-027 | Release artifacts shall have traceable provenance                            |
| SCR-028 | Incomplete artifacts shall not be published                                  |
| SCR-029 | Immutable release artifacts shall be preferred                               |
| SCR-030 | Artifact authenticity shall be independently verifiable where required       |
| SCR-031 | CI and local verification shall share applicable requirements                |
| SCR-032 | Required skipped checks shall not be reported as passed                      |
| SCR-033 | Missing prerequisites shall be reported explicitly                           |
| SCR-034 | Test databases shall remain isolated from production                         |
| SCR-035 | Concurrent tests shall use isolated resources                                |
| SCR-036 | Temporary resources shall have execution ownership                           |
| SCR-037 | Cleanup shall respect resource ownership                                     |
| SCR-038 | Cleanup shall respect retention requirements                                 |
| SCR-039 | Deployment shall verify cluster and installation identity                    |
| SCR-040 | Deployment shall use authoritative workload discovery                        |
| SCR-041 | Unrelated workloads shall not be restarted                                   |
| SCR-042 | Deployment success shall require verified postconditions                     |
| SCR-043 | Rollback shall verify release compatibility                                  |
| SCR-044 | Application rollback shall not imply financial rollback                      |
| SCR-045 | Database migration shall use authoritative migration mechanisms              |
| SCR-046 | Database selection shall not be inferred from installed tools                |
| SCR-047 | Backup consistency shall be explicitly established                           |
| SCR-048 | Backup artifacts shall have integrity manifests                              |
| SCR-049 | Backup confidentiality shall be protected                                    |
| SCR-050 | Restoration shall verify backup authenticity where required                  |
| SCR-051 | Restoration targets shall be explicitly verified                             |
| SCR-052 | Unsafe archive extraction shall be prohibited                                |
| SCR-053 | Restoration shall prefer isolated verification before cutover                |
| SCR-054 | Recovery shall preserve authoritative financial guarantees                   |
| SCR-055 | Recovery success shall require actual verification                           |
| SCR-056 | Legacy database utilities shall remain explicitly classified                 |
| SCR-057 | Offline execution shall not require internet access                          |
| SCR-058 | Offline builds shall use prepared verified dependencies                      |
| SCR-059 | Air-gapped operations shall prohibit unexpected external access              |
| SCR-060 | Independent installations shall remain independently operable                |
| SCR-061 | Distributed failures shall remain appropriately isolated                     |
| SCR-062 | Scripts shall not implement federation protocols                             |
| SCR-063 | Scripts shall not implement synchronisation conflict resolution              |
| SCR-064 | Concurrency shall respect operation compatibility                            |
| SCR-065 | Local locks shall not be mistaken for distributed leases                     |
| SCR-066 | Retries shall respect operation idempotency                                  |
| SCR-067 | Interrupted operations shall preserve reconciliation evidence                |
| SCR-068 | Partial completion shall not be classified as success                        |
| SCR-069 | Resource budgets shall be configurable                                       |
| SCR-070 | Universal fixed operational limits shall be avoided                          |
| SCR-071 | Operational timeouts shall be configurable and bounded                       |
| SCR-072 | Monitoring configuration shall not be duplicated                             |
| SCR-073 | Security algorithms shall not be duplicated                                  |
| SCR-074 | Operational evidence shall remain traceable                                  |
| SCR-075 | Production customer information shall not enter repository fixtures          |
| SCR-076 | Script errors shall have consistent classification                           |
| SCR-077 | Every operation shall establish verifiable postconditions                    |
| SCR-078 | Existing consumers shall be reconciled before entry-point changes            |
| SCR-079 | Unsupported capabilities shall not be represented as implemented             |
| SCR-080 | Repository changes shall not be promoted with known failing mandatory checks |

### PART XL — EXISTING FILE MIGRATION

### 97\. Existing script destination mapping

| Existing file                  | Proposed canonical implementation     |
| ------------------------------ | ------------------------------------- |
| scripts/backup_neo4j.sh        | scripts/legacy/neo4j/backup_neo4j.sh  |
| scripts/restore_neo4j.sh       | scripts/legacy/neo4j/restore_neo4j.sh |
| scripts/deploy.sh              | scripts/deployment/deploy.sh          |
| scripts/preflight.sh           | scripts/preflight/run.sh              |
| scripts/make_offline_bundle.sh | scripts/offline/make_bundle.sh        |

### 98\. Compatibility preservation

The original five paths shall remain as compatibility entry points until their consumers have been fully reconciled.

```text
Existing entry point
        │
        ▼
Canonical operational procedure
        │
        ▼
Authoritative application or tool
        │
        ▼
Verified operational result
```

A compatibility entry point shall not contain a second independent implementation.

The current XTASK checks that scan the original script contents must be updated to verify the canonical execution structure before those scripts become thin wrappers.

### PART XLI — IMPLEMENTATION ROADMAP

### 99\. Dependency-first implementation sequence

| Phase | Required work                                         |
| ----- | ----------------------------------------------------- |
| 1     | Complete repository-wide script consumer discovery    |
| 2     | Read and reconcile complete repository governance     |
| 3     | Reconcile applicable ADRs and architecture decisions  |
| 4     | Complete XTASK interface inspection                   |
| 5     | Complete workflow and Makefile consumer inspection    |
| 6     | Establish scripts responsibility boundaries           |
| 7     | Establish script registry                             |
| 8     | Establish execution and error contracts               |
| 9     | Establish configuration precedence                    |
| 10    | Establish target identity verification                |
| 11    | Establish secret-handling requirements                |
| 12    | Establish destructive-operation approval requirements |
| 13    | Establish safe shared orchestration functions         |
| 14    | Establish temporary resource ownership                |
| 15    | Establish cancellation and cleanup handling           |
| 16    | Harden existing Neo4j backup script                   |
| 17    | Correct false-success restoration behaviour           |
| 18    | Harden legacy archive extraction                      |
| 19    | Classify Neo4j utilities as legacy                    |
| 20    | Reconcile Compose database configuration with ADR-007 |
| 21    | Establish PostgreSQL backup orchestration             |
| 22    | Establish PostgreSQL restoration orchestration        |
| 23    | Establish SQLite backup orchestration                 |
| 24    | Establish SQLite restoration orchestration            |
| 25    | Integrate existing store migration utility            |
| 26    | Establish backup manifests                            |
| 27    | Establish isolated restoration verification           |
| 28    | Correct preflight profile selection                   |
| 29    | Correct temporary PostgreSQL resource allocation      |
| 30    | Establish test database isolation                     |
| 31    | Correct required-test skip handling                   |
| 32    | Establish structured preflight results                |
| 33    | Reconcile XTASK preflight verification                |
| 34    | Establish reusable CI execution procedures            |
| 35    | Reconcile CI and local verification requirements      |
| 36    | Establish dependency verification                     |
| 37    | Establish resource-aware build orchestration          |
| 38    | Establish build provenance                            |
| 39    | Establish artifact manifests                          |
| 40    | Establish artifact integrity verification             |
| 41    | Establish release manifests                           |
| 42    | Establish release promotion contracts                 |
| 43    | Reconcile image-build workflow inventories            |
| 44    | Correct production deployment prerequisites           |
| 45    | Establish release-owned workload discovery            |
| 46    | Establish immutable deployment image verification     |
| 47    | Establish deployment target verification              |
| 48    | Establish deployment concurrency protection           |
| 49    | Reconcile XTASK deployment verification               |
| 50    | Establish unified rollback orchestration              |
| 51    | Reconcile existing rollback workflow                  |
| 52    | Establish upgrade compatibility gates                 |
| 53    | Reconcile local runtime offline documentation         |
| 54    | Establish verified runtime bundles                    |
| 55    | Establish offline build bundles                       |
| 56    | Establish air-gapped distribution                     |
| 57    | Establish self-hosting procedures                     |
| 58    | Establish distributed operation isolation             |
| 59    | Establish federation integration boundaries           |
| 60    | Establish recovery orchestration                      |
| 61    | Establish disaster recovery exercises                 |
| 62    | Establish maintenance and cleanup contracts           |
| 63    | Establish monitoring and diagnostics integration      |
| 64    | Establish security verification                       |
| 65    | Establish incident orchestration                      |
| 66    | Establish operational performance verification        |
| 67    | Establish execution receipts                          |
| 68    | Complete script-specific tests                        |
| 69    | Complete compatibility verification                   |
| 70    | Complete substantive per-file documentation           |
| 71    | Complete independent D4 design review                 |
| 72    | Begin controlled implementation promotion             |

The sequence shall prioritise existing critical safety deficiencies before expanding the directory with optional operational capabilities.

### PART XLII — D4 DESIGN READINESS

### 100\. Readiness review gates

Scripts D4 review checklist

### 0/28

### 0%

Complete repository and consumer inventory

Repository governance reconciled

Applicable ADRs reconciled

Responsibility boundaries established

Script registry established

Execution and error contracts

Configuration and capability contracts

Operational security contracts

Target identity and approval contracts

Existing scripts reconciled

XTASK compatibility established

CI and preflight parity established

Build and dependency contracts

Artifact and release contracts

Deployment and rollback contracts

Database and migration contracts

Backup and restoration contracts

Recovery and disaster recovery contracts

Offline and air-gapped contracts

Self-hosting and distributed contracts

Concurrency and interruption contracts

Resource-awareness contracts

Maintenance and cleanup contracts

Diagnostics and monitoring integration

Operational evidence contracts

Script-specific verification design

Per-file documentation

Independent D4 design approval

Copy readiness checklistManual design review checklist. Checking a requirement does not independently establish that it has been implemented or verified.

### 101\. Production acceptance scenarios

| Scenario                                  | Required outcome                                    |
| ----------------------------------------- | --------------------------------------------------- |
| Required tool unavailable                 | Operation explicitly blocked                        |
| Rust-only preflight requested             | Unrelated checks excluded                           |
| Mandatory PostgreSQL tests unavailable    | Full verification not reported as passed            |
| Two preflight processes run concurrently  | Independent test resources                          |
| Test database points to production        | Execution blocked                                   |
| Build interrupted                         | Recoverable artifacts preserved where safe          |
| Build output incomplete                   | Publication blocked                                 |
| Artifact checksum incorrect               | Verification fails                                  |
| Release signature invalid                 | Applicable publication or deployment blocked        |
| Kubernetes context incorrect              | Deployment blocked                                  |
| Unrelated Deployment exists               | Remains unaffected                                  |
| New application workload added            | Discovered through authoritative configuration      |
| Rollout partially fails                   | Operation reports failure or partial completion     |
| Database schema incompatible              | Upgrade or rollback blocked                         |
| Two conflicting deployments requested     | Operations coordinated or rejected                  |
| Backup creation interrupted               | Incomplete backup not published as valid            |
| Backup archive corrupted                  | Restoration blocked                                 |
| Backup archive contains unsafe paths      | Extraction blocked                                  |
| Restoration tools unavailable             | Explicit blocked or failed status                   |
| Wrong restoration target selected         | Restoration blocked                                 |
| Restoration completed                     | Authoritative integrity verification performed      |
| Application rollback requested            | Financial history not automatically reverted        |
| Offline bundle installed without network  | Installation succeeds where supported               |
| Air-gapped installation requests internet | Unexpected dependency detected                      |
| Host has limited memory                   | Execution adapts to approved resource budget        |
| Independent installation fails            | Unrelated installations remain unaffected           |
| Diagnostic bundle generated               | Confidential information protected                  |
| Cleanup encounters protected backup       | Backup preserved                                    |
| Operation interrupted during migration    | Actual migration state reconciled                   |
| Existing root script invoked              | Compatible behaviour preserved                      |
| XTASK verification runs                   | Canonical orchestration structure correctly checked |
| Mandatory CI check fails                  | Release promotion blocked                           |
| Script attempts financial record mutation | Authoritative financial safeguards remain enforced  |

### PART XLIII — EXPECTED CAPABILITIES

### 102\. What the expanded scripts architecture will enable

Unified operations

Consistent entry points for development, deployment and maintenance.

Secure execution

Verified targets, authority, secrets and operational inputs.

CI/CD consistency

Reusable operational procedures shared by local and hosted execution.

Verified releases

Immutable artifacts, manifests, integrity and provenance.

Reliable backups

Backend-aware backup orchestration and verified restoration.

Controlled recovery

Recoverable operations without weakening financial integrity.

Offline distribution

Verified runtime, build and recovery bundles.

Independent hosting

Reusable installation and maintenance procedures.

Distributed operation

Installation-specific execution and failure isolation.

Resource awareness

Adapt execution to available hardware and operational budgets.

Operational resilience

Controlled retries, cancellation and recovery.

Independent verification

Traceable execution receipts and verifiable outcomes.

### PART XLIV — REPOSITORY EVIDENCE AND COMPLETION STATUS

### 103\. Repository sources

All inspections in this turn were pinned to commit:

```text
99a04887c5d16bd90253a57c2c37637e79cfc61b
```

Relevant repository sources:

| Source                         | Inspection status                          |
| ------------------------------ | ------------------------------------------ |
| scripts/                       | Complete inventory and all five files read |
| rust/xtask/                    | Complete directory inventory               |
| XTASK deployment verification  | First 3,500 characters inspected           |
| XTASK preflight verification   | First 3,500 characters inspected           |
| XTASK main entry point         | First 3,500 characters inspected           |
| Database selector              | First 3,500 characters inspected           |
| Infrastructure directory       | Complete directory inventory               |
| Compose base configuration     | First 3,500 characters inspected           |
| GitHub workflows               | Complete directory inventory               |
| Production deployment workflow | Completely read                            |
| Staging deployment workflow    | Completely read                            |
| Rollback workflow              | Completely read                            |
| Root Makefile                  | First 3,500 characters inspected           |
| Root AGENTS.md                 | Opening 3,500 characters inspected         |

### 104\. Design completion status

Existing scripts inspected

### 5/5

Identified findings

### 40

Normative invariants

### 80

Proposed normative contracts

### 58

Implementation phases

### 72

D4 review gates

### 28

D4 design approval

Pending

### 105\. Outstanding work and limitations

The existing five scripts were read completely before establishing this design.

However, the complete 66,436-character root `AGENTS.md`, all applicable ADRs, remaining XTASK implementations, all CI workflows, local runtime storage implementation, database backup interfaces, migration utility implementation and repository-wide script consumers have not been fully audited in this turn.

Consequently:

* The proposed hierarchy is a target architecture, not an inventory of existing files.

* The proposed command interfaces, configuration formats and exit codes require reconciliation.

* Platform compatibility has not been independently demonstrated.

* The supporting design documents have been specified but not individually authored.

* No executable verification tests have been performed.

* No repository files have been modified.

* D4 readiness has not yet been independently established.

The architectural decision to retain the five original script entry points, introduce modular operational procedures and delegate complex repository-specific logic to XTASK is a recommendation based on the verified existing architecture.

### PART XLV — FINAL ARCHITECTURAL PRINCIPLE

### 106\. Vimbai operational separation

| Component         | Fundamental responsibility                    |
| ----------------- | --------------------------------------------- |
| Ledger Core       | Financial recording integrity                 |
| Ledger Services   | Authoritative ledger operations               |
| Accounting        | Accounting principles and financial treatment |
| Database adapters | Persistence and transactional guarantees      |
| Runtime           | Application execution                         |
| Security          | Security enforcement                          |
| Identity          | Authentication and operational identity       |
| Audit             | Authoritative evidence                        |
| XTASK             | Repository tooling and verification           |
| Infrastructure    | Deployment and operational configuration      |
| CI/CD             | Execution triggers and hosted orchestration   |
| Scripts           | Reusable operational procedures               |

The `scripts/` directory shall become Vimbai's comprehensive, secure, resource-aware, resilient and portable operational automation foundation.

It shall support Vimbai from a single offline device to independently operated distributed infrastructure without requiring a complete rewrite whenever another crate, Book, deployment environment, operating system or infrastructure provider is introduced.

Adding another financial domain should not require another deployment script. Adding another installation should not require duplicating the operational architecture. Adding another supported database backend should require only the necessary operational adapter procedures and authoritative compatibility contracts.

Scripts shall orchestrate. XTASK shall analyse and verify the repository. Infrastructure shall define deployment. Application components shall execute business capabilities. Ledger Core shall preserve financial truth.

No operational convenience, deployment failure, restoration procedure, automation error or infrastructure change shall be permitted to weaken Vimbai's authoritative financial guarantees.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns qualifying maintenance and release scripts.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `scripts/preflight.sh:2` (`# Everything CI will check, run before you push.`): The preflight script documents a local checking purpose, independently of observed hosted CI results.

Revision 50 source observation at 2187ba166dcc (blob e04ee1b74b08662691cfccab22fc091444a539ce): Repository ships deploy, preflight, offline bundle and legacy Neo4j commands.
Proposed readiness behavior: Do not treat old maintenance scripts as authoritative Postgres recovery; validate target and writer fencing before effect.

Reconciliation rule: Keep script inventory, documented check scope and locally observed invocation result independent from hosted CI outcomes; a script name alone establishes no execution.

# Integration

```text
qualified release inputs and intended environment
   ↓
qualifying maintenance and release scripts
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

File-specific proposed acceptance (NotRun): Mock script metadata checked statically, no invoking logs and no hosted result; show documented check scope and both execution states NotRun.

Proposed acceptance IDs DR01, DR06, DR10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
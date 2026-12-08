Worked for 1m 31s

### VIMBAI XTASK

### Comprehensive engineering, repository governance, verification and release tooling design

| Property                     | Specification                              |
| ---------------------------- | ------------------------------------------ |
| Repository                   | Benwellonedge28/Vimbai                     |
| Target directory             | rust/xtask/                                |
| Master design document       | XTASK-DESIGN.md                            |
| Normative contract           | XTASK-CONTRACT.md                          |
| Architectural classification | Development and engineering infrastructure |
| Implementation language      | Safe Rust                                  |
| Development strategy         | Expand the existing crate                  |
| Target design readiness      | D4                                         |
| Verified repository commit   | 4f70d7e35450ebdde7d20d6932d47ce7acde62ed   |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory structure

I accessed the actual Vimbai repository through the Repository Manager and obtained the recursive directory listing for `rust/xtask/`.

Unlike several of the proposed Vimbai components, XTASK is already a substantial engineering tool with numerous source modules, repository verification mechanisms and integration tests.

The existing directory contains 57 entries, comprising 53 files and four directories beneath the crate root.

```text
rust/xtask/
├── Cargo.toml
│
├── src/
│   ├── app_calls.rs
│   ├── book_policy.rs
│   ├── boundaries.rs
│   ├── business_words.rs
│   ├── catalog.rs
│   ├── crates.rs
│   ├── deploy.rs
│   ├── documentation.rs
│   ├── domains.rs
│   ├── flutter.rs
│   ├── gateway.rs
│   ├── images.rs
│   ├── lib.rs
│   ├── main.rs
│   ├── makefile.rs
│   ├── manifests.rs
│   ├── offline_schema.rs
│   ├── openapi.rs
│   ├── owners.rs
│   ├── preflight.rs
│   ├── published.rs
│   ├── reachability.rs
│   ├── readme.rs
│   ├── repository.rs
│   ├── runbook.rs
│   ├── safety.rs
│   ├── servers.rs
│   ├── settings.rs
│   ├── single_source.rs
│   ├── vocabulary.rs
│   ├── wiring.rs
│   ├── workflows.rs
│   └── workspace.rs
│
└── tests/
    ├── app_addresses.rs
    ├── catalog_is_current.rs
    ├── contracts_cover_every_address.rs
    ├── dependency_rules.rs
    ├── deploy_rollout.rs
    ├── domain_docs.rs
    ├── env_settings.rs
    ├── flutter_migration.rs
    ├── gateway_addresses.rs
    ├── image_claims.rs
    ├── offline_schema.rs
    ├── openapi_owners.rs
    ├── preflight_coverage.rs
    ├── repository_rules.rs
    ├── standing_rules.rs
    ├── store_config.rs
    ├── workflow_references.rs
    ├── workspace_membership.rs
    │
    └── fixtures/
        └── book-policy/
            └── rules.json
```

### 2\. Existing implementation scale

Several existing modules are already substantial.

| Existing source file      | Verified size |
| ------------------------- | ------------- |
| manifests.rs              | 29,461 bytes  |
| owners.rs                 | 29,193 bytes  |
| workflows.rs              | 26,071 bytes  |
| boundaries.rs             | 23,684 bytes  |
| gateway.rs                | 22,315 bytes  |
| main.rs                   | 21,804 bytes  |
| reachability.rs           | 19,530 bytes  |
| app_calls.rs              | 19,168 bytes  |
| openapi.rs                | 18,788 bytes  |
| flutter.rs                | 18,233 bytes  |
| documentation.rs          | 17,688 bytes  |
| catalog.rs                | 17,203 bytes  |
| tests/repository_rules.rs | 51,506 bytes  |

The appropriate approach is therefore to preserve existing engineering checks, strengthen their correctness and reorganise their responsibilities where necessary.

XTASK should become Vimbai's authoritative engineering verification and development-task interface, without becoming part of Vimbai's production business runtime.

### 3\. Verified package identity

The actual `Cargo.toml` contains:

```toml
[package]
name = "xtask"
version = "0.1.0"
edition = "2021"
publish = false
description = "Repository tooling: the generators and gates that outlived the Python scripts"

[dependencies]
proc-macro2 = { version = "1", features = ["span-locations"] }
serde.workspace = true
serde_json.workspace = true
syn = { version = "2", features = ["full", "visit"] }

[dev-dependencies]
```

The following characteristics shall be preserved.

| Characteristic          | Requirement                                  |
| ----------------------- | -------------------------------------------- |
| Package identity        | xtask                                        |
| Publication             | Private workspace tooling                    |
| Rust edition            | Preserve until coordinated workspace upgrade |
| Safety                  | #![forbid(unsafe_code)]                      |
| Production dependencies | Remain independent of Vimbai business crates |
| Invocation              | cargo run -p xtask -- <command>              |
| Library                 | Reusable engineering verification functions  |
| Binary                  | Developer-facing command interface           |

The existing `lib.rs` explicitly establishes an important principle: the binary and tests call the same functions so that generators and verification gates do not develop competing implementations.

That principle shall remain binding.

### 4\. Existing verified commands

The inspected command documentation in `main.rs` includes:

| Command             | Existing purpose                                        |
| ------------------- | ------------------------------------------------------- |
| catalog             | Regenerate the service catalogue                        |
| catalog --check     | Verify committed catalogue freshness                    |
| gateway             | Identify published addresses the engine does not answer |
| gateway --addresses | Enumerate engine addresses                              |
| gateway --misrouted | Identify incorrect route forwarding                     |
| gateway --ports     | Verify declared ports                                   |
| gateway --static    | Inspect Go gateway routes                               |
| openapi             | Generate domain OpenAPI contracts                       |
| openapi --check     | Verify contract coverage and freshness                  |
| owners              | Attribute addresses to responsible crates               |
| domains             | Verify domain documentation                             |
| reachability        | Identify modules without reachable execution paths      |
| readme              | Verify front-page claims and references                 |
| roadmap             | Verify roadmap figures                                  |
| docs                | Verify documentation indexes and references             |
| book-policy --check | Verify Book-owned policy restrictions                   |
| safety              | Verify safe Rust and no-Python requirements             |
| preflight           | Compare local verification with CI                      |
| workspace           | Verify workspace membership                             |
| workflows           | Verify workflow references                              |
| images              | Verify deployment image publication                     |
| deploy              | Verify deployment rollout coverage                      |
| makefile            | Verify Makefile targets                                 |
| boundaries          | Verify crate dependency rules                           |

These commands shall remain compatible during restructuring.

### 5\. Existing engineering principles

The inspected source establishes several architectural decisions that must not be lost.

### 5.1 Independent tooling

`boundaries.rs` explicitly states that repository tooling must remain independently buildable.

XTASK must be capable of detecting a broken production crate without needing to compile that crate first.

### 5.2 Offline development

The existing dependency and deployment scanners deliberately avoid introducing TOML and YAML parser dependencies because XTASK is intended to build on machines without network access.

This is an important existing design constraint.

However, avoiding additional dependencies must not result in unsupported syntax being silently accepted as valid. The expanded architecture shall distinguish complete parsing from restricted structural inspection.

### 5.3 Single-source ownership

`single_source.rs` currently checks that accounting ageing bands remain defined in one authoritative location.

This establishes a useful foundation for broader duplicate-responsibility verification.

XTASK shall detect duplicated business rules without becoming another owner of those rules.

### 5.4 Repository-wide consistency

Existing tooling connects the actual implementation to:

* Gateway routes.

* Service catalogue.

* OpenAPI contracts.

* Domain documentation.

* Deployment manifests.

* Container images.

* CI workflows.

* Workspace membership.

* Application consumers.

* Engineering policy.

XTASK is therefore more than a build helper. It is already an architectural consistency and governance tool.

### 6\. Verified weaknesses and improvement opportunities

The following findings are based on inspected source ranges.

| Existing implementation                                            | Required improvement                                                 |
| ------------------------------------------------------------------ | -------------------------------------------------------------------- |
| repository.rs silently returns when directory enumeration fails    | Explicit incomplete-discovery errors                                 |
| Directory entries with errors are filtered out                     | Preserve discovery failure evidence                                  |
| Recursive traversal uses path.is_dir()                             | Establish symlink and repository-containment policies                |
| Atomic writing uses process ID in the temporary filename           | Unique per-operation temporary files                                 |
| Atomic replacement operates one file at a time                     | Recoverable multi-file generation                                    |
| safety.rs checks for the safety attribute using string containment | Syntax-aware verification of actual crate attributes                 |
| Safety root discovery relies on conventional filenames             | Discover custom Cargo targets                                        |
| boundaries.rs reads manifests by line shape                        | Authoritative dependency resolution or explicitly restricted parsing |
| Existing crate families are represented by a fixed enum            | Reconcile newly introduced architectural families, including Runtime |
| workflows.rs treats a jobs block as a limited YAML validity check  | Distinguish structural inspection from complete validation           |
| preflight.rs compares a limited set of tool/subcommand names       | Compare arguments, features, targets and execution conditions        |
| book_policy.rs scans a fixed list of source directories            | Discover protected components from authoritative policy              |
| single_source.rs uses literal patterns for ageing bands            | Expand evidence-based ownership verification                         |
| reachability.rs uses static source analysis                        | Distinguish possible reachability from verified execution            |
| owners.rs derives ownership from handler delegation                | Preserve explicit ambiguity and require resolution                   |

These findings do not establish that every existing gate is defective. They identify specific limitations that should be addressed as the repository grows.

### 7\. Existing module responsibility inventory

I also retrieved the introductory source sections of the remaining engineering modules. Their documented responsibilities establish the following baseline.

| Existing module   | Responsibility to preserve                               |
| ----------------- | -------------------------------------------------------- |
| app_calls.rs      | Discover addresses called by Flutter                     |
| book_policy.rs    | Verify Book-owned policy literals                        |
| boundaries.rs     | Enforce architectural dependency rules                   |
| business_words.rs | Prevent hardcoded business-specific account vocabulary   |
| catalog.rs        | Generate and verify service catalogue                    |
| crates.rs         | Verify crate placement and responsibility                |
| deploy.rs         | Verify deployment rollout coverage                       |
| documentation.rs  | Verify documentation indexes, references and claims      |
| domains.rs        | Verify domain documentation coverage                     |
| flutter.rs        | Verify Flutter architecture and migration progress       |
| gateway.rs        | Reconcile published and implemented routes               |
| images.rs         | Reconcile container image consumers and publishers       |
| makefile.rs       | Verify Makefile commands and help                        |
| manifests.rs      | Reconcile deployment manifests with implemented services |
| offline_schema.rs | Verify offline database schema consistency               |
| openapi.rs        | Generate and verify published API contracts              |
| owners.rs         | Attribute implemented addresses to responsible crates    |
| preflight.rs      | Verify local checks cover CI requirements                |
| published.rs      | Derive published endpoints from engine routes            |
| reachability.rs   | Identify unreachable implementation modules              |
| readme.rs         | Verify README and roadmap claims                         |
| repository.rs     | Shared repository discovery and atomic file writing      |
| runbook.rs        | Verify operational documentation against implementation  |
| safety.rs         | Verify safe Rust and no-Python requirements              |
| servers.rs        | Verify HTTP server resource-governance wiring            |
| settings.rs       | Reconcile deployment configuration with code             |
| single_source.rs  | Detect duplicate authoritative rules                     |
| vocabulary.rs     | Enforce purpose-based account resolution                 |
| wiring.rs         | Detect duplicate registrations and source duplication    |
| workflows.rs      | Verify CI workflow references                            |
| workspace.rs      | Verify Cargo workspace membership                        |

### 8\. Existing architectural decisions reflected in XTASK

The inspected source explicitly refers to important repository decisions.

### ADR-014 — Business independence

Business-specific account numbers, account names, currencies, tax configurations and calendars belong to Book data rather than hardcoded financial engine behaviour.

The existing `business_words.rs` includes a ratchet mechanism: existing violations constitute a shrinking backlog, not permanent permission to introduce more violations.

### ADR-018 — Purpose-based account resolution

The existing `vocabulary.rs` verifies that financial operations resolve accounts by authoritative accounting purposes rather than business-specific account names.

XTASK must preserve this requirement without implementing account resolution itself.

### Existing migration preservation

The existing Gateway, Flutter, Catalogue and OpenAPI modules preserve compatibility while Vimbai transitions away from retired service implementations.

Historical service addresses must not disappear merely because their original implementation has been retired.

### Existing contract ownership

The OpenAPI generator explicitly distinguishes:

```text
contracts/openapi/v1/
├── services/     # Handwritten detailed contracts
└── domains/      # Generated domain coverage
```

The handwritten contracts must not be overwritten by generated approximations.

Generated contracts must state only what the generator can establish from authoritative evidence.

### PART II — PURPOSE AND ARCHITECTURAL RESPONSIBILITIES

### 9\. Purpose of XTASK

XTASK shall become Vimbai's comprehensive engineering assurance infrastructure.

Its purpose is to ensure that Vimbai's implementation, architecture, documentation, published contracts, configuration, deployment infrastructure and verification evidence remain consistent as the repository expands.

It shall support the complete engineering lifecycle:

```mermaid
flowchart TD
    A[Architecture and requirements] --> B[Design verification]
    B --> C[Implementation]
    C --> D[Static verification]
    D --> E[Build and test orchestration]
    E --> F[Integration verification]
    F --> G[Readiness assessment]
    G --> H[Release preparation]
    H --> I[Deployment verification]
    I --> J[Engineering evidence]
    J --> A
```

XTASK shall provide mechanisms for detecting architectural degradation before it becomes a production defect.

### 10\. Fundamental capabilities

| Capability               | Responsibility                                           |
| ------------------------ | -------------------------------------------------------- |
| Repository discovery     | Discover the actual repository estate                    |
| Architecture enforcement | Verify component responsibility boundaries               |
| Dependency governance    | Detect prohibited coupling                               |
| Duplication prevention   | Detect competing implementations                         |
| Contract generation      | Generate derived engineering artifacts                   |
| Contract verification    | Reconcile implementation and published promises          |
| Documentation governance | Verify documentation coverage and accuracy               |
| Financial assurance      | Coordinate authoritative financial verification          |
| Security assurance       | Verify security integration and engineering requirements |
| Build orchestration      | Invoke supported build tools                             |
| Test orchestration       | Execute and reconcile verification suites                |
| CI governance            | Verify pipeline completeness                             |
| Release engineering      | Prepare reproducible release evidence                    |
| Deployment assurance     | Verify deployment configuration                          |
| Migration governance     | Verify controlled architectural transitions              |
| Readiness assessment     | Evaluate evidence against readiness criteria             |
| Supply-chain assurance   | Verify dependency and artifact provenance                |
| Offline engineering      | Support disconnected development                         |
| Repository portability   | Support different development environments               |
| Engineering diagnostics  | Produce actionable findings                              |

### 11\. Responsibility boundaries

XTASK must not duplicate production components.

| Component               | Authoritative responsibility               | XTASK responsibility                     |
| ----------------------- | ------------------------------------------ | ---------------------------------------- |
| common/                 | Shared financial and technical primitives  | Verify appropriate usage                 |
| kernel/ledger-core/     | Financial recording integrity              | Coordinate verification                  |
| kernel/ledger-services/ | Ledger services and queries                | Verify integration                       |
| domains/accounting/     | Accounting recognition and treatment       | Verify ownership boundaries              |
| domains/security/       | Security decisions and policies            | Verify integration and coverage          |
| domains/automation/     | Automation semantics                       | Verify implementation contracts          |
| runtime/                | Production execution infrastructure        | Verify architectural integration         |
| application/            | Business orchestration                     | Verify dependency boundaries             |
| adapters/database/      | Persistence                                | Coordinate backend conformance tests     |
| adapters/wire/          | Canonical serialization                    | Verify contract compatibility            |
| adapters/gateway/       | Production routing                         | Verify route coverage                    |
| platform/events/        | Event infrastructure                       | Verify event contracts                   |
| platform/documents/     | Business document management               | Verify integration                       |
| platform/offline-sync/  | Replication and reconciliation             | Coordinate offline verification          |
| apps/worker/            | Background workload hosting                | Verify execution integration             |
| apps/api-server/        | API hosting                                | Verify published interfaces              |
| apps/local-runtime/     | Local execution hosting                    | Verify local integration                 |
| apps/sync-server/       | Synchronisation hosting                    | Verify synchronisation integration       |
| rust/tests/             | Independent verification suites            | Discover, execute and aggregate evidence |
| Cargo                   | Rust compilation and dependency resolution | Invoke and inspect                       |
| Git                     | Repository history and version control     | Consume repository evidence              |
| CI platforms            | Pipeline execution                         | Verify and coordinate                    |
| Repository Manager      | Authorised repository operations           | Produce compatible engineering artifacts |

### 12\. Architectural position

Developers · CI · Repository Manager

### rust/xtask/

Discover · Analyse · Generate · Verify · Orchestrate · Report

Repository source

Architecture and ADRs

Published contracts

Build and test tools

Deployment infrastructure

Engineering evidence

Production applications must not depend on XTASK. XTASK inspects production components without becoming part of their runtime.

### 13\. XTASK versus Runtime versus Worker

| Capability                      | XTASK                 | Runtime             | Worker             |
| ------------------------------- | --------------------- | ------------------- | ------------------ |
| Repository inspection           | Owns                  | No                  | No                 |
| Engineering verification        | Owns                  | Supplies evidence   | Supplies evidence  |
| Code generation                 | Engineering artifacts | No                  | No                 |
| Build orchestration             | Owns                  | No                  | No                 |
| Test orchestration              | Owns                  | Test subject        | Test subject       |
| Production scheduling           | No                    | Owns                | Hosts              |
| Financial background operations | No                    | Executes            | Hosts              |
| Release preparation             | Owns tooling          | No                  | No                 |
| Production recovery             | Verifies              | Governs             | Coordinates        |
| Engineering diagnostics         | Owns                  | Runtime diagnostics | Worker diagnostics |

XTASK shall not be used as a production job scheduler.

### PART III — COMPREHENSIVE EXPANDED DIRECTORY STRUCTURE

### 14\. Root directory

```text
rust/xtask/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── XTASK-DESIGN.md
├── XTASK-CONTRACT.md
│
├── src/
├── contracts/
├── specifications/
├── configuration/
├── policies/
├── schemas/
├── templates/
├── docs/
├── runbooks/
├── tests/
├── benches/
└── examples/
```

Repository-wide authoritative policies shall remain at their established repository locations. XTASK shall consume them rather than maintain competing copies.

### 15\. Complete proposed source architecture

```text
src/
├── main.rs
├── lib.rs
│
├── foundation/
├── cli/
├── configuration/
├── repository/
├── discovery/
├── parsing/
├── analysis/
├── architecture/
├── dependencies/
├── workspace/
├── ownership/
├── duplication/
├── governance/
├── policies/
├── book_policy/
├── financial_assurance/
├── ledger_assurance/
├── security_assurance/
├── safety/
├── privacy_assurance/
├── catalogue/
├── contracts/
├── openapi/
├── gateway/
├── reachability/
├── wiring/
├── documentation/
├── readiness/
├── applications/
├── flutter/
├── offline_schema/
├── database_assurance/
├── interoperability/
├── generation/
├── verification/
├── build/
├── testing/
├── benchmarks/
├── preflight/
├── ci/
├── workflows/
├── makefile/
├── manifests/
├── settings/
├── images/
├── deployment/
├── migration/
├── compatibility/
├── supply_chain/
├── release/
├── artifacts/
├── provenance/
├── evidence/
├── execution/
├── resources/
├── offline/
├── portability/
├── reporting/
├── diagnostics/
└── errors/
```

This is the proposed logical architecture, not a claim that these directories already exist.

Existing source modules shall be migrated incrementally. No empty placeholder files shall be introduced simply to satisfy this tree.

### 16\. Foundation

```text
foundation/
├── mod.rs
├── context.rs
├── repository_reference.rs
├── revision_reference.rs
├── component_reference.rs
├── command_reference.rs
├── rule_reference.rs
├── finding.rs
├── severity.rs
├── verdict.rs
├── source_location.rs
├── evidence_reference.rs
└── version.rs
```

Foundation shall contain engineering-specific primitives.

XTASK should remain independent of production financial types. It shall not introduce a second implementation of Money, financial identifiers or ledger data models.

### 17\. CLI

```text
cli/
├── mod.rs
├── arguments.rs
├── parser.rs
├── dispatch.rs
├── command_registry.rs
├── command_descriptor.rs
├── options.rs
├── validation.rs
├── help.rs
├── completion.rs
├── exit_status.rs
│
└── commands/
    ├── mod.rs
    ├── inspect.rs
    ├── check.rs
    ├── generate.rs
    ├── verify.rs
    ├── build.rs
    ├── test.rs
    ├── preflight.rs
    ├── readiness.rs
    ├── release.rs
    └── diagnostics.rs
```

One authoritative command registry shall drive command dispatch, help generation, documentation verification and Makefile integration.

The existing command names shall remain supported.

### 18\. Configuration

```text
configuration/
├── mod.rs
├── model.rs
├── loader.rs
├── precedence.rs
├── validation.rs
├── defaults.rs
├── environment.rs
├── effective_configuration.rs
│
├── discovery/
│   ├── mod.rs
│   ├── include_policy.rs
│   └── exclude_policy.rs
│
├── verification/
│   ├── mod.rs
│   ├── gate_selection.rs
│   ├── evidence_policy.rs
│   └── exception_policy.rs
│
└── execution/
    ├── mod.rs
    ├── toolchain_policy.rs
    ├── network_policy.rs
    └── resource_policy.rs
```

Configuration shall govern engineering execution, not Vimbai's business configuration.

### PART IV — REPOSITORY DISCOVERY AND SOURCE ANALYSIS

### 19\. Repository subsystem

Expand the existing `repository.rs`.

```text
repository/
├── mod.rs
├── root.rs
├── context.rs
├── identity.rs
├── revision.rs
├── snapshot.rs
├── working_tree.rs
├── tracked_files.rs
├── changed_files.rs
├── untracked_files.rs
├── exclusions.rs
├── containment.rs
├── symlink_policy.rs
│
├── traversal/
│   ├── mod.rs
│   ├── walker.rs
│   ├── directory.rs
│   ├── file.rs
│   ├── ordering.rs
│   └── traversal_error.rs
│
├── reading/
│   ├── mod.rs
│   ├── text.rs
│   ├── binary.rs
│   ├── encoding.rs
│   └── bounded_read.rs
│
├── writing/
│   ├── mod.rs
│   ├── atomic_write.rs
│   ├── temporary_file.rs
│   ├── replacement.rs
│   ├── write_plan.rs
│   ├── conflict_detection.rs
│   └── recovery.rs
│
└── history/
    ├── mod.rs
    ├── git_binding.rs
    ├── historical_file.rs
    ├── revision_comparison.rs
    └── compatibility_evidence.rs
```

### Required improvements

Repository discovery must distinguish:

* Tracked source.

* Untracked development files.

* Generated files.

* Build output.

* Historical source.

* External dependencies.

* Symbolic links.

* Unreadable files.

* Missing files.

* Explicitly excluded paths.

An incomplete repository scan must not produce a successful comprehensive verification result.

### 20\. Discovery

```text
discovery/
├── mod.rs
├── inventory.rs
├── discovery_context.rs
├── discovery_result.rs
├── completeness.rs
│
├── components/
│   ├── mod.rs
│   ├── crates.rs
│   ├── applications.rs
│   ├── domains.rs
│   ├── platform.rs
│   ├── kernel.rs
│   ├── runtime.rs
│   └── tooling.rs
│
├── assets/
│   ├── mod.rs
│   ├── contracts.rs
│   ├── documentation.rs
│   ├── configuration.rs
│   ├── migrations.rs
│   └── deployment.rs
│
└── verification/
    ├── mod.rs
    ├── tests.rs
    ├── benchmarks.rs
    ├── fixtures.rs
    └── workflows.rs
```

Adding another crate must automatically make it discoverable.

No manually maintained duplicate inventory of every Vimbai crate should be required.

### 21\. Parsing

```text
parsing/
├── mod.rs
├── parser_capability.rs
├── parse_result.rs
├── source_span.rs
├── unsupported_syntax.rs
│
├── rust/
│   ├── mod.rs
│   ├── syntax.rs
│   ├── attributes.rs
│   ├── modules.rs
│   ├── imports.rs
│   ├── exports.rs
│   ├── functions.rs
│   ├── macros.rs
│   ├── literals.rs
│   └── conditional_compilation.rs
│
├── cargo/
│   ├── mod.rs
│   ├── metadata_binding.rs
│   ├── manifest.rs
│   ├── dependencies.rs
│   ├── features.rs
│   └── targets.rs
│
├── structured/
│   ├── mod.rs
│   ├── json.rs
│   ├── toml_binding.rs
│   └── yaml_binding.rs
│
├── documentation/
│   ├── mod.rs
│   ├── markdown.rs
│   ├── links.rs
│   └── code_blocks.rs
│
└── external/
    ├── mod.rs
    ├── dart.rs
    ├── go.rs
    ├── shell.rs
    └── makefile.rs
```

The existing `syn` dependency shall be reused for Rust syntax analysis.

XTASK shall not implement complete Rust, Dart, Go, YAML or TOML compilers.

Where an authoritative parser or compiler interface is unavailable offline, the result must explicitly state the limitations of the restricted scanner.

### 22\. Analysis

```text
analysis/
├── mod.rs
├── analysis_context.rs
├── source_index.rs
├── symbol_index.rs
├── relationship_index.rs
│
├── graphs/
│   ├── mod.rs
│   ├── dependency_graph.rs
│   ├── module_graph.rs
│   ├── reference_graph.rs
│   ├── cycle_detection.rs
│   └── graph_traversal.rs
│
├── matching/
│   ├── mod.rs
│   ├── syntax_matching.rs
│   ├── literal_matching.rs
│   ├── pattern_matching.rs
│   └── structural_matching.rs
│
└── completeness/
    ├── mod.rs
    ├── analysis_coverage.rs
    ├── unresolved_reference.rs
    └── analysis_limitations.rs
```

Shared source analysis shall replace unnecessary duplicate file walkers and parsing implementations.

### PART V — ARCHITECTURAL GOVERNANCE

### 23\. Architecture

Expand the existing `crates.rs` and applicable portions of `boundaries.rs`.

```text
architecture/
├── mod.rs
├── architecture_model.rs
├── component_family.rs
├── component_classification.rs
├── layer_model.rs
├── responsibility_model.rs
│
├── boundaries/
│   ├── mod.rs
│   ├── boundary_rules.rs
│   ├── allowed_dependencies.rs
│   ├── prohibited_dependencies.rs
│   ├── boundary_violations.rs
│   └── boundary_exceptions.rs
│
├── components/
│   ├── mod.rs
│   ├── placement.rs
│   ├── ownership.rs
│   ├── visibility.rs
│   └── public_surface.rs
│
└── verification/
    ├── mod.rs
    ├── layer_verification.rs
    ├── component_verification.rs
    ├── architecture_drift.rs
    └── architecture_report.rs
```

The architectural classification must accommodate the expanding Vimbai structure.

```text
rust/
├── crates/
│   ├── common/
│   ├── kernel/
│   ├── calculations/
│   ├── domains/
│   ├── platform/
│   ├── adapters/
│   ├── runtime/
│   └── application/
├── apps/
├── tests/
└── xtask/
```

The final permitted dependency graph shall be derived from reconciled architectural decisions, not from assumptions introduced by XTASK.

### 24\. Dependencies

```text
dependencies/
├── mod.rs
├── dependency_model.rs
├── dependency_discovery.rs
├── alias_resolution.rs
├── workspace_inheritance.rs
│
├── graph/
│   ├── mod.rs
│   ├── construction.rs
│   ├── direct.rs
│   ├── transitive.rs
│   ├── cycles.rs
│   └── reverse_dependencies.rs
│
├── kinds/
│   ├── mod.rs
│   ├── normal.rs
│   ├── development.rs
│   ├── build.rs
│   ├── optional.rs
│   └── target_specific.rs
│
├── features/
│   ├── mod.rs
│   ├── feature_graph.rs
│   ├── activation.rs
│   └── compatibility.rs
│
└── verification/
    ├── mod.rs
    ├── prohibited_edges.rs
    ├── circular_dependencies.rs
    ├── unexpected_dependencies.rs
    └── dependency_report.rs
```

XTASK must distinguish development-only dependencies from production dependencies.

An independent financial integrity test suite may legitimately depend on numerous production crates. Those production crates must not depend on the integrity suite.

### 25\. Workspace

Expand the existing `workspace.rs`.

```text
workspace/
├── mod.rs
├── workspace_model.rs
├── membership.rs
├── exclusions.rs
├── nested_workspaces.rs
├── manifest_discovery.rs
├── package_identity.rs
├── target_discovery.rs
├── feature_discovery.rs
├── lockfile_binding.rs
├── orphan_crates.rs
├── duplicate_packages.rs
└── workspace_report.rs
```

Workspace verification shall detect:

* Crates absent from workspace membership.

* Stale workspace members.

* Unauthorised exclusions.

* Duplicate package identities.

* Broken path dependencies.

* Invalid workspace inheritance.

* Unregistered test targets.

* Incompatible lockfile state.

### 26\. Ownership

Expand the existing `owners.rs`.

```text
ownership/
├── mod.rs
├── owner_reference.rs
├── ownership_model.rs
├── component_ownership.rs
├── responsibility_registry.rs
│
├── interfaces/
│   ├── mod.rs
│   ├── route_ownership.rs
│   ├── operation_ownership.rs
│   ├── contract_ownership.rs
│   └── event_ownership.rs
│
├── implementation/
│   ├── mod.rs
│   ├── handler_attribution.rs
│   ├── crate_attribution.rs
│   ├── domain_attribution.rs
│   └── reexport_resolution.rs
│
└── verification/
    ├── mod.rs
    ├── missing_owner.rs
    ├── ambiguous_owner.rs
    ├── competing_owners.rs
    └── ownership_report.rs
```

An ownership conflict must remain visible until resolved.

A majority of routes pointing to one crate must not automatically establish that crate as the owner of every operation in the group.

### 27\. Duplication prevention

Expand the existing `single_source.rs` and duplication-related portions of `wiring.rs`.

```text
duplication/
├── mod.rs
├── duplication_model.rs
├── authoritative_source.rs
├── ownership_binding.rs
│
├── source/
│   ├── mod.rs
│   ├── exact_duplicates.rs
│   ├── structural_duplicates.rs
│   ├── repeated_literals.rs
│   └── repeated_algorithms.rs
│
├── registrations/
│   ├── mod.rs
│   ├── route_duplicates.rs
│   ├── operation_duplicates.rs
│   ├── calculator_duplicates.rs
│   ├── event_duplicates.rs
│   └── identifier_duplicates.rs
│
├── responsibility/
│   ├── mod.rs
│   ├── competing_implementations.rs
│   ├── financial_rule_ownership.rs
│   ├── policy_ownership.rs
│   └── schema_ownership.rs
│
└── verification/
    ├── mod.rs
    ├── authorised_reuse.rs
    ├── compatibility_facades.rs
    ├── exception_binding.rs
    └── duplication_report.rs
```

XTASK must distinguish intentional reuse from competing implementations.

A compatibility facade delegating to the authoritative implementation is not equivalent to copying that implementation.

### 28\. Governance

```text
governance/
├── mod.rs
├── engineering_rules.rs
├── instruction_discovery.rs
├── applicable_instructions.rs
├── rule_precedence.rs
│
├── decisions/
│   ├── mod.rs
│   ├── adr_discovery.rs
│   ├── adr_identity.rs
│   ├── adr_status.rs
│   ├── adr_references.rs
│   ├── supersession.rs
│   └── decision_conflicts.rs
│
├── changes/
│   ├── mod.rs
│   ├── change_scope.rs
│   ├── affected_components.rs
│   ├── impact_analysis.rs
│   └── required_verification.rs
│
└── exceptions/
    ├── mod.rs
    ├── exception_reference.rs
    ├── justification.rs
    ├── approval_evidence.rs
    ├── expiry.rs
    └── exception_report.rs
```

XTASK shall discover applicable `AGENTS.md` instructions, architecture decisions and engineering requirements.

It must not independently invent or approve exceptions to those requirements.

### 29\. Policy verification

```text
policies/
├── mod.rs
├── policy_reference.rs
├── rule_registry.rs
├── rule_descriptor.rs
├── rule_evaluation.rs
├── rule_version.rs
├── rule_scope.rs
│
├── ratchets/
│   ├── mod.rs
│   ├── baseline.rs
│   ├── regression.rs
│   ├── improvement.rs
│   ├── stale_exception.rs
│   └── ratchet_report.rs
│
└── verification/
    ├── mod.rs
    ├── policy_coverage.rs
    ├── contradictory_rules.rs
    └── policy_report.rs
```

The existing shrinking-backlog principle shall be reusable across engineering migration and architectural improvement programmes.

A baseline shall not become a permanent exemption.

### PART VI — BOOK AND FINANCIAL ASSURANCE

### 30\. Book policy

Expand the existing `book_policy.rs`, `business_words.rs` and `vocabulary.rs`.

```text
book_policy/
├── mod.rs
├── policy_binding.rs
├── protected_values.rs
├── source_discovery.rs
│
├── vocabulary/
│   ├── mod.rs
│   ├── accounting_purposes.rs
│   ├── account_names.rs
│   ├── account_numbers.rs
│   └── business_words.rs
│
├── configuration/
│   ├── mod.rs
│   ├── currency_ownership.rs
│   ├── calendar_ownership.rs
│   ├── tax_ownership.rs
│   ├── classification_ownership.rs
│   └── dimension_ownership.rs
│
├── defaults/
│   ├── mod.rs
│   ├── authorised_default_sources.rs
│   ├── default_boundaries.rs
│   └── default_override_verification.rs
│
├── compatibility/
│   ├── mod.rs
│   ├── legacy_literals.rs
│   ├── legacy_progress.rs
│   └── exception_ratchet.rs
│
└── verification/
    ├── mod.rs
    ├── protected_literal_check.rs
    ├── account_resolution_check.rs
    ├── policy_duplication_check.rs
    └── book_policy_report.rs
```

Vimbai shall remain universally configurable.

XTASK shall detect unauthorised hardcoding of business-specific data without becoming a Book configuration engine.

### 31\. Financial assurance

```text
financial_assurance/
├── mod.rs
├── assurance_context.rs
├── financial_requirement.rs
├── verification_binding.rs
│
├── monetary/
│   ├── mod.rs
│   ├── money_usage.rs
│   ├── floating_point_detection.rs
│   ├── precision_boundary.rs
│   ├── rounding_ownership.rs
│   └── serialization_binding.rs
│
├── accounting/
│   ├── mod.rs
│   ├── recognition_ownership.rs
│   ├── account_resolution.rs
│   ├── accounting_policy_binding.rs
│   └── period_control_binding.rs
│
├── standards/
│   ├── mod.rs
│   ├── standards_reference.rs
│   ├── ifrs_evidence_binding.rs
│   ├── ipsas_evidence_binding.rs
│   └── jurisdiction_evidence_binding.rs
│
├── calculations/
│   ├── mod.rs
│   ├── authoritative_formula.rs
│   ├── calculation_ownership.rs
│   ├── reference_test_binding.rs
│   └── numerical_evidence.rs
│
└── reporting/
    ├── mod.rs
    ├── financial_test_coverage.rs
    ├── unresolved_financial_risks.rs
    └── financial_assurance_report.rs
```

XTASK shall not independently calculate depreciation, interest, taxes, actuarial liabilities, inventory costs or financial statements.

It shall verify that authoritative implementations exist, are reachable and have appropriate verification evidence.

### 32\. Ledger assurance

```text
ledger_assurance/
├── mod.rs
├── ledger_boundary.rs
├── ledger_contract_binding.rs
├── invariant_registry_binding.rs
│
├── integrity/
│   ├── mod.rs
│   ├── atomicity_evidence.rs
│   ├── consistency_evidence.rs
│   ├── isolation_evidence.rs
│   ├── durability_evidence.rs
│   ├── immutability_evidence.rs
│   ├── determinism_evidence.rs
│   ├── idempotency_evidence.rs
│   ├── traceability_evidence.rs
│   └── recoverability_evidence.rs
│
├── architecture/
│   ├── mod.rs
│   ├── posting_authority.rs
│   ├── bypass_detection.rs
│   ├── duplicate_ledger_detection.rs
│   └── financial_dependency_check.rs
│
├── conformance/
│   ├── mod.rs
│   ├── integrity_suite_binding.rs
│   ├── backend_suite_binding.rs
│   ├── concurrency_suite_binding.rs
│   ├── recovery_suite_binding.rs
│   └── independent_verification_binding.rs
│
└── reporting/
    ├── mod.rs
    ├── invariant_coverage.rs
    ├── missing_evidence.rs
    └── ledger_assurance_report.rs
```

### 33\. Ledger Core non-duplication contract

| Financial capability    | XTASK permitted behaviour           |
| ----------------------- | ----------------------------------- |
| Double-entry validation | Invoke authoritative tests          |
| Journal posting         | Verify authorised posting paths     |
| Ledger balance          | Consume verification evidence       |
| Hash-chain integrity    | Coordinate independent verification |
| Reversals               | Verify contract coverage            |
| Immutability            | Coordinate mutation-refusal tests   |
| Transaction atomicity   | Coordinate failure-injection tests  |
| Monetary arithmetic     | Detect prohibited usage patterns    |
| Financial recovery      | Verify recovery test evidence       |

Independent reference implementations used as test oracles shall belong to the appropriate independent verification suites, not XTASK's production-facing tooling.

### 34\. End-to-end financial assurance

XTASK shall coordinate evidence across the complete transaction path.

```mermaid
flowchart TD
    A[API or local application] --> B[Application orchestration]
    B --> C[Security and tenancy]
    C --> D[Accounting and financial domains]
    D --> E[Ledger Core]
    E --> F[Database adapter]
    F --> G[Ledger Services and Reporting]
    G --> H[Independent verification]
    H --> I[XTASK evidence aggregation]
```

A successful static analysis must not be represented as proof that the ledger works end to end.

That conclusion requires actual execution evidence.

### PART VII — SECURITY, SAFETY AND PRIVACY ASSURANCE

### 35\. Security assurance

```text
security_assurance/
├── mod.rs
├── security_contract_binding.rs
├── threat_model_binding.rs
├── security_requirement.rs
│
├── identity/
│   ├── mod.rs
│   ├── authentication_wiring.rs
│   ├── service_identity_wiring.rs
│   └── credential_boundary.rs
│
├── authorisation/
│   ├── mod.rs
│   ├── rbac_binding.rs
│   ├── abac_binding.rs
│   ├── zero_trust_binding.rs
│   ├── enforcement_coverage.rs
│   └── bypass_detection.rs
│
├── tenancy/
│   ├── mod.rs
│   ├── organisation_scope.rs
│   ├── book_scope.rs
│   ├── cross_tenant_test_binding.rs
│   └── isolation_evidence.rs
│
├── cryptographic/
│   ├── mod.rs
│   ├── primitive_ownership.rs
│   ├── key_management_binding.rs
│   ├── cryptographic_test_binding.rs
│   └── evidence_verification.rs
│
├── applications/
│   ├── mod.rs
│   ├── api_server.rs
│   ├── local_runtime.rs
│   ├── sync_server.rs
│   └── worker.rs
│
└── reporting/
    ├── mod.rs
    ├── security_coverage.rs
    ├── unresolved_findings.rs
    └── security_assurance_report.rs
```

XTASK shall verify security integration without implementing another security policy evaluator.

### 36\. Safety

Expand the existing `safety.rs`.

```text
safety/
├── mod.rs
├── safe_rust_policy.rs
├── crate_root_discovery.rs
├── crate_attribute_verification.rs
├── unsafe_syntax_detection.rs
├── conditional_compilation_check.rs
├── generated_source_check.rs
├── prohibited_language_check.rs
├── foreign_interface_inventory.rs
├── dependency_safety_evidence.rs
└── safety_report.rs
```

Safe Rust verification shall distinguish:

| Category                 | Required evidence                        |
| ------------------------ | ---------------------------------------- |
| Authored Rust            | Compiler-enforced unsafe prohibition     |
| Integration tests        | Actual crate-root verification           |
| Examples                 | Actual target verification               |
| Benchmarks               | Actual target verification               |
| Build scripts            | Applicable safety policy                 |
| Generated code           | Explicit verification coverage           |
| Third-party dependencies | Separate dependency safety evidence      |
| Native dependencies      | Explicit inventory and policy assessment |

`#![forbid(unsafe_code)]` in Vimbai's own crates does not establish that every transitive dependency contains no unsafe code.

XTASK must report this distinction accurately.

### 37\. Privacy assurance

```text
privacy_assurance/
├── mod.rs
├── privacy_requirement.rs
├── sensitive_data_inventory.rs
├── credential_detection.rs
├── secret_reference_check.rs
├── diagnostic_redaction_check.rs
├── telemetry_policy_check.rs
├── fixture_privacy_check.rs
├── external_transfer_check.rs
├── retention_evidence_binding.rs
└── privacy_assurance_report.rs
```

XTASK shall avoid uploading repository source, credentials, financial data or diagnostic information to external services without explicit authorisation.

### PART VIII — CATALOGUE, CONTRACTS AND INTEROPERABILITY

### 38\. Service catalogue

Expand the existing `catalog.rs` and `published.rs`.

```text
catalogue/
├── mod.rs
├── catalogue_model.rs
├── catalogue_source.rs
├── ownership_binding.rs
├── service_discovery.rs
├── service_identity.rs
├── service_classification.rs
│
├── published/
│   ├── mod.rs
│   ├── endpoint_discovery.rs
│   ├── endpoint_attribution.rs
│   ├── published_surface.rs
│   └── compatibility_surface.rs
│
├── generation/
│   ├── mod.rs
│   ├── catalogue_generation.rs
│   ├── deterministic_ordering.rs
│   ├── rendering.rs
│   └── write_binding.rs
│
└── verification/
    ├── mod.rs
    ├── catalogue_freshness.rs
    ├── missing_services.rs
    ├── retired_services.rs
    ├── duplicate_services.rs
    └── catalogue_report.rs
```

This is Vimbai's engineering service catalogue, not the proposed business Catalogue domain for products and services managed by users.

### 39\. Contracts

```text
contracts/
├── mod.rs
├── contract_reference.rs
├── contract_discovery.rs
├── contract_registry.rs
├── contract_version.rs
├── contract_owner.rs
│
├── interfaces/
│   ├── mod.rs
│   ├── api_contract.rs
│   ├── event_contract.rs
│   ├── wire_contract.rs
│   ├── storage_contract.rs
│   └── workload_contract.rs
│
├── compatibility/
│   ├── mod.rs
│   ├── version_comparison.rs
│   ├── breaking_changes.rs
│   ├── deprecated_interfaces.rs
│   └── migration_requirements.rs
│
└── verification/
    ├── mod.rs
    ├── contract_coverage.rs
    ├── implementation_binding.rs
    ├── consumer_binding.rs
    ├── unresolved_contract.rs
    └── contract_report.rs
```

Authoritative published contracts remain in their established repository directories.

XTASK shall discover and verify them.

### 40\. OpenAPI

Expand the existing `openapi.rs`.

```text
openapi/
├── mod.rs
├── specification_discovery.rs
├── specification_model.rs
├── route_binding.rs
├── owner_binding.rs
├── operation_identity.rs
│
├── generation/
│   ├── mod.rs
│   ├── domain_specification.rs
│   ├── operation_generation.rs
│   ├── schema_reference.rs
│   ├── security_reference.rs
│   └── deterministic_rendering.rs
│
├── preservation/
│   ├── mod.rs
│   ├── handwritten_contracts.rs
│   ├── generated_contracts.rs
│   └── ownership_protection.rs
│
└── verification/
    ├── mod.rs
    ├── route_coverage.rs
    ├── method_coverage.rs
    ├── parameter_coverage.rs
    ├── schema_coverage.rs
    ├── security_coverage.rs
    ├── stale_operations.rs
    └── openapi_report.rs
```

The generator must not invent request schemas, response schemas, authentication requirements or business guarantees that cannot be established from authoritative sources.

### 41\. Gateway

Expand the existing `gateway.rs`.

```text
gateway/
├── mod.rs
├── gateway_model.rs
├── route_discovery.rs
├── route_identity.rs
├── route_normalisation.rs
│
├── sources/
│   ├── mod.rs
│   ├── rust_routes.rs
│   ├── go_routes.rs
│   ├── manifest_routes.rs
│   └── historical_routes.rs
│
├── routing/
│   ├── mod.rs
│   ├── prefix_mapping.rs
│   ├── path_parameters.rs
│   ├── forwarding.rs
│   ├── prefix_stripping.rs
│   ├── port_binding.rs
│   └── handler_binding.rs
│
└── verification/
    ├── mod.rs
    ├── missing_routes.rs
    ├── misrouted_addresses.rs
    ├── duplicate_routes.rs
    ├── incompatible_methods.rs
    ├── incorrect_ports.rs
    └── gateway_report.rs
```

XTASK shall inspect routing behaviour but must not become the production gateway.

### 42\. Reachability

Expand the existing `reachability.rs`.

```text
reachability/
├── mod.rs
├── reachability_model.rs
├── entrypoint_discovery.rs
├── module_discovery.rs
├── symbol_resolution.rs
├── alias_resolution.rs
├── reexport_resolution.rs
├── conditional_paths.rs
│
├── analysis/
│   ├── mod.rs
│   ├── direct_reachability.rs
│   ├── transitive_reachability.rs
│   ├── dynamic_registration.rs
│   ├── macro_generated_paths.rs
│   └── unresolved_paths.rs
│
└── verification/
    ├── mod.rs
    ├── unreachable_modules.rs
    ├── unreachable_operations.rs
    ├── test_only_reachability.rs
    ├── runtime_evidence_binding.rs
    └── reachability_report.rs
```

Reachability must distinguish:

| State                | Meaning                                                    |
| -------------------- | ---------------------------------------------------------- |
| Statically reachable | Source analysis establishes a possible path                |
| Registered           | Operation is present in an authoritative registry          |
| Build verified       | Applicable configuration compiles                          |
| Execution verified   | Actual execution evidence exists                           |
| Unreachable          | No supported path established under analysed configuration |
| Indeterminate        | Analysis cannot establish a reliable verdict               |

### 43\. Wiring

```text
wiring/
├── mod.rs
├── wiring_model.rs
├── registration_discovery.rs
├── handler_binding.rs
├── service_binding.rs
├── dependency_binding.rs
├── operation_binding.rs
├── event_binding.rs
├── workload_binding.rs
├── duplicate_registration.rs
├── missing_registration.rs
├── incompatible_registration.rs
└── wiring_report.rs
```

### 44\. Interoperability

```text
interoperability/
├── mod.rs
├── interoperability_requirement.rs
│
├── wire/
│   ├── mod.rs
│   ├── canonical_serialization.rs
│   ├── schema_compatibility.rs
│   └── round_trip_evidence.rs
│
├── clients/
│   ├── mod.rs
│   ├── client_contract_binding.rs
│   ├── request_compatibility.rs
│   └── response_compatibility.rs
│
├── portability/
│   ├── mod.rs
│   ├── import_contract_binding.rs
│   ├── export_contract_binding.rs
│   └── migration_evidence.rs
│
└── reporting/
    ├── mod.rs
    └── interoperability_report.rs
```

XTASK shall verify canonical wire contracts without implementing another wire adapter.

### PART IX — DOCUMENTATION AND DESIGN READINESS

### 45\. Documentation

Expand `documentation.rs`, `domains.rs`, `readme.rs` and `runbook.rs`.

```text
documentation/
├── mod.rs
├── document_discovery.rs
├── document_identity.rs
├── document_classification.rs
├── document_index.rs
│
├── references/
│   ├── mod.rs
│   ├── file_references.rs
│   ├── component_references.rs
│   ├── adr_references.rs
│   ├── command_references.rs
│   ├── test_references.rs
│   └── broken_references.rs
│
├── architecture/
│   ├── mod.rs
│   ├── crate_documentation.rs
│   ├── domain_documentation.rs
│   ├── subsystem_documentation.rs
│   └── responsibility_documentation.rs
│
├── components/
│   ├── mod.rs
│   ├── directory_coverage.rs
│   ├── file_coverage.rs
│   ├── component_design.rs
│   ├── interface_documentation.rs
│   └── invariant_documentation.rs
│
├── claims/
│   ├── mod.rs
│   ├── readme_claims.rs
│   ├── roadmap_claims.rs
│   ├── numerical_claims.rs
│   ├── implementation_claims.rs
│   └── readiness_claims.rs
│
├── operations/
│   ├── mod.rs
│   ├── runbook_verification.rs
│   ├── configuration_references.rs
│   └── deployment_documentation.rs
│
└── verification/
    ├── mod.rs
    ├── missing_documents.rs
    ├── stale_documents.rs
    ├── contradictory_documents.rs
    └── documentation_report.rs
```

### 46\. Comprehensive design-document verification

Every substantive component should have traceable design documentation under the applicable repository standard.

XTASK shall verify applicable coverage for:

| Component level              | Expected evidence          |
| ---------------------------- | -------------------------- |
| Repository                   | System architecture        |
| Architectural family         | Responsibility boundaries  |
| Crate                        | Master design and contract |
| Directory                    | Subsystem design           |
| Nested directory             | Subsystem responsibility   |
| Source file                  | Component specification    |
| Public interface             | Interface contract         |
| Financial operation          | Applicable invariants      |
| Security-sensitive operation | Security requirements      |
| Test                         | Verification objective     |
| Migration                    | Compatibility and recovery |
| Deployment                   | Operational requirements   |

XTASK shall not certify documentation as technically correct merely because the expected Markdown file exists.

### 47\. Readiness

```text
readiness/
├── mod.rs
├── readiness_model.rs
├── readiness_policy_binding.rs
├── readiness_level.rs
├── readiness_scope.rs
│
├── design/
│   ├── mod.rs
│   ├── requirements_coverage.rs
│   ├── architecture_coverage.rs
│   ├── contract_coverage.rs
│   ├── component_coverage.rs
│   ├── dependency_reconciliation.rs
│   └── implementation_plan_coverage.rs
│
├── implementation/
│   ├── mod.rs
│   ├── source_coverage.rs
│   ├── placeholder_detection.rs
│   ├── interface_implementation.rs
│   ├── build_evidence.rs
│   └── test_evidence.rs
│
├── assessment/
│   ├── mod.rs
│   ├── gate_evaluation.rs
│   ├── evidence_validation.rs
│   ├── unresolved_requirements.rs
│   ├── assessment_result.rs
│   └── review_binding.rs
│
└── reporting/
    ├── mod.rs
    ├── component_readiness.rs
    ├── crate_readiness.rs
    ├── system_readiness.rs
    └── readiness_report.rs
```

### 48\. D0–D7 readiness integration

Vimbai's existing readiness framework shall remain authoritative.

XTASK shall consume its definitions rather than introduce a competing maturity scale.

For the established D4 design target, verification should evaluate evidence such as:

* Responsibility boundaries.

* Comprehensive design coverage.

* Published contracts.

* Existing implementation reconciliation.

* Dependency compatibility.

* Security and financial requirements.

* Failure and recovery semantics.

* Implementation sequencing.

* Acceptance criteria.

* Traceability to verification requirements.

A design document's length, directory count or number of requirements must not determine its readiness level.

### 49\. Readiness evidence model

Authoritative requirement

Identified and versioned

Design specification

Responsibility, interfaces and invariants

Implementation evidence

Applicable source revision and configuration

Verification evidence

Actual results and unresolved limitations

Readiness assessment

Applicable authoritative gate decision

### PART X — APPLICATION, DATABASE AND OFFLINE VERIFICATION

### 50\. Applications

Expand the existing `app_calls.rs` and `servers.rs`.

```text
applications/
├── mod.rs
├── application_discovery.rs
├── application_model.rs
├── entrypoint_discovery.rs
│
├── api_server/
│   ├── mod.rs
│   ├── route_binding.rs
│   ├── security_wiring.rs
│   ├── resource_governance.rs
│   └── contract_coverage.rs
│
├── local_runtime/
│   ├── mod.rs
│   ├── operation_binding.rs
│   ├── local_authority.rs
│   └── offline_coverage.rs
│
├── sync_server/
│   ├── mod.rs
│   ├── protocol_binding.rs
│   ├── security_wiring.rs
│   └── synchronisation_coverage.rs
│
├── worker/
│   ├── mod.rs
│   ├── workload_binding.rs
│   ├── execution_ownership_evidence.rs
│   ├── recovery_evidence.rs
│   └── financial_effect_evidence.rs
│
└── store_move/
    ├── mod.rs
    ├── migration_binding.rs
    ├── cutover_evidence.rs
    └── reconciliation_evidence.rs
```

### 51\. Flutter

Expand the existing `flutter.rs`.

```text
flutter/
├── mod.rs
├── application_discovery.rs
├── source_discovery.rs
├── feature_discovery.rs
│
├── architecture/
│   ├── mod.rs
│   ├── feature_boundaries.rs
│   ├── core_boundaries.rs
│   ├── application_shell.rs
│   └── dependency_check.rs
│
├── migration/
│   ├── mod.rs
│   ├── legacy_directories.rs
│   ├── migration_baseline.rs
│   ├── regressions.rs
│   └── retired_entries.rs
│
├── interfaces/
│   ├── mod.rs
│   ├── api_addresses.rs
│   ├── request_contracts.rs
│   ├── response_contracts.rs
│   └── local_runtime_binding.rs
│
└── verification/
    ├── mod.rs
    ├── dangling_imports.rs
    ├── feature_coverage.rs
    ├── toolchain_binding.rs
    └── flutter_report.rs
```

### 52\. Offline schema

Expand the existing `offline_schema.rs`.

```text
offline_schema/
├── mod.rs
├── schema_discovery.rs
├── schema_model.rs
├── table_discovery.rs
├── column_discovery.rs
│
├── creation/
│   ├── mod.rs
│   ├── fresh_install.rs
│   └── initial_schema.rs
│
├── migration/
│   ├── mod.rs
│   ├── upgrade_path.rs
│   ├── migration_order.rs
│   └── schema_equivalence.rs
│
├── usage/
│   ├── mod.rs
│   ├── read_operations.rs
│   ├── write_operations.rs
│   └── referenced_columns.rs
│
└── verification/
    ├── mod.rs
    ├── missing_tables.rs
    ├── missing_columns.rs
    ├── incompatible_schema.rs
    └── offline_schema_report.rs
```

Fresh installations and upgraded installations must satisfy the same applicable storage contract.

### 53\. Database assurance

```text
database_assurance/
├── mod.rs
├── database_contract_binding.rs
├── backend_discovery.rs
├── capability_binding.rs
│
├── sqlite/
│   ├── mod.rs
│   ├── conformance_binding.rs
│   ├── transaction_evidence.rs
│   └── recovery_evidence.rs
│
├── postgresql/
│   ├── mod.rs
│   ├── conformance_binding.rs
│   ├── isolation_evidence.rs
│   ├── concurrency_evidence.rs
│   └── recovery_evidence.rs
│
├── migration/
│   ├── mod.rs
│   ├── schema_migration_evidence.rs
│   ├── legacy_backend_binding.rs
│   └── data_reconciliation_evidence.rs
│
└── reporting/
    ├── mod.rs
    ├── cross_backend_conformance.rs
    ├── missing_backend_evidence.rs
    └── database_assurance_report.rs
```

XTASK shall coordinate authoritative database tests rather than implement storage engines or database migrations.

### PART XI — GENERATION AND VERIFICATION INFRASTRUCTURE

### 54\. Generation

```text
generation/
├── mod.rs
├── generator_registry.rs
├── generator_descriptor.rs
├── generation_context.rs
├── input_inventory.rs
├── output_inventory.rs
│
├── planning/
│   ├── mod.rs
│   ├── generation_plan.rs
│   ├── dependency_order.rs
│   ├── affected_files.rs
│   └── conflict_detection.rs
│
├── rendering/
│   ├── mod.rs
│   ├── template_binding.rs
│   ├── canonical_ordering.rs
│   ├── stable_formatting.rs
│   └── content_comparison.rs
│
├── commitment/
│   ├── mod.rs
│   ├── staging.rs
│   ├── validation.rs
│   ├── atomic_replacement.rs
│   ├── generation_journal.rs
│   └── interrupted_generation.rs
│
└── verification/
    ├── mod.rs
    ├── check_mode.rs
    ├── freshness.rs
    ├── reproducibility.rs
    └── generation_report.rs
```

### 55\. Deterministic generation

Every generator shall satisfy the following engineering invariant:

G(I,C,V)=O

Where:

* is the authoritative input snapshot.

* is the effective configuration.

* is the generator version.

* is the generated output.

Equivalent inputs, configuration and generator version shall produce equivalent canonical output.

Repeated generation should not create unnecessary Git differences.

### 56\. Check mode versus write mode

| Mode     | Behaviour                                 |
| -------- | ----------------------------------------- |
| Inspect  | Read and report                           |
| Check    | Compare actual state with expected state  |
| Plan     | Describe proposed modifications           |
| Generate | Produce authorised derived files          |
| Apply    | Commit an explicitly permitted write plan |
| Recover  | Reconcile interrupted generation          |

A verification command must not silently repair the files it is supposed to verify.

### 57\. Multi-file generation

The existing `write_atomic()` protects readers from partially written individual files under supported filesystem semantics.

The expanded generator should additionally support:

```mermaid
flowchart TD
    A[Capture input revision] --> B[Generate into staging area]
    B --> C[Validate complete output set]
    C --> D[Compare destination state]
    D --> E{Concurrent modification?}
    E -->|Yes| F[Refuse or replan]
    E -->|No| G[Commit recoverable write plan]
    G --> H[Verify resulting files]
    H --> I[Record generation evidence]
```

XTASK must not claim that a series of file renames constitutes a universally atomic multi-file transaction.

### 58\. Verification

```text
verification/
├── mod.rs
├── gate_registry.rs
├── gate_descriptor.rs
├── gate_context.rs
├── gate_dependencies.rs
├── gate_selection.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── evaluate.rs
│   ├── finding_collection.rs
│   ├── evidence_collection.rs
│   ├── exception_binding.rs
│   └── verdict.rs
│
├── coverage/
│   ├── mod.rs
│   ├── expected_scope.rs
│   ├── actual_scope.rs
│   ├── missing_scope.rs
│   └── coverage_report.rs
│
└── reporting/
    ├── mod.rs
    ├── gate_result.rs
    ├── aggregate_result.rs
    └── verification_report.rs
```

### 59\. Verification verdicts

| Verdict        | Meaning                                         |
| -------------- | ----------------------------------------------- |
| Passed         | Applicable requirements verified successfully   |
| Failed         | One or more requirements violated               |
| Blocked        | Required dependency or prerequisite unavailable |
| Indeterminate  | Available evidence cannot establish a verdict   |
| Skipped        | Verification intentionally not executed         |
| Not applicable | Requirement does not apply to verified scope    |

A skipped PostgreSQL test must not count as a passed PostgreSQL test.

An unreadable source file must not count as successfully inspected.

### PART XII — BUILD, TEST AND BENCHMARK ORCHESTRATION

### 60\. Build

```text
build/
├── mod.rs
├── build_context.rs
├── build_plan.rs
├── target_selection.rs
├── feature_selection.rs
│
├── toolchains/
│   ├── mod.rs
│   ├── rust.rs
│   ├── cargo.rs
│   ├── go.rs
│   ├── dart.rs
│   └── flutter.rs
│
├── profiles/
│   ├── mod.rs
│   ├── development.rs
│   ├── release.rs
│   ├── verification.rs
│   └── constrained.rs
│
└── verification/
    ├── mod.rs
    ├── build_result.rs
    ├── target_coverage.rs
    ├── feature_coverage.rs
    └── build_report.rs
```

Cargo and other authoritative toolchains remain responsible for compilation.

### 61\. Testing

```text
testing/
├── mod.rs
├── test_registry.rs
├── test_discovery.rs
├── test_descriptor.rs
├── test_plan.rs
├── test_selection.rs
│
├── suites/
│   ├── mod.rs
│   ├── unit.rs
│   ├── integration.rs
│   ├── conformance.rs
│   ├── financial_integrity.rs
│   ├── security.rs
│   ├── concurrency.rs
│   ├── recovery.rs
│   ├── offline.rs
│   ├── distributed.rs
│   └── end_to_end.rs
│
├── execution/
│   ├── mod.rs
│   ├── cargo_test_binding.rs
│   ├── external_test_binding.rs
│   ├── environment_isolation.rs
│   ├── test_sharding.rs
│   └── result_collection.rs
│
└── verification/
    ├── mod.rs
    ├── skipped_tests.rs
    ├── missing_suites.rs
    ├── flaky_tests.rs
    ├── regression_evidence.rs
    └── test_report.rs
```

XTASK shall orchestrate tests already owned by their respective components.

It shall not relocate all Vimbai business tests into XTASK.

### 62\. Benchmarks

```text
benchmarks/
├── mod.rs
├── benchmark_discovery.rs
├── benchmark_descriptor.rs
├── benchmark_plan.rs
├── environment_capture.rs
├── workload_reference.rs
├── measurement_binding.rs
├── baseline_comparison.rs
├── regression_analysis.rs
├── reproducibility.rs
└── benchmark_report.rs
```

Performance evidence must record the applicable environment, workload, revision and configuration.

XTASK must not invent throughput measurements or production capacity claims.

### 63\. Preflight

Expand the existing `preflight.rs`.

```text
preflight/
├── mod.rs
├── preflight_plan.rs
├── required_gates.rs
├── local_checks.rs
├── pipeline_checks.rs
├── command_normalisation.rs
├── argument_comparison.rs
├── target_comparison.rs
├── feature_comparison.rs
├── environment_comparison.rs
├── missing_checks.rs
├── execution_binding.rs
└── preflight_report.rs
```

Preflight must compare more than command names.

For example:

```bash
cargo test -p xtask
```

is not equivalent to:

```bash
cargo test --workspace --all-features
```

The actual required feature and target combinations must follow Vimbai's supported build matrix.

### PART XIII — CI AND DEPLOYMENT ASSURANCE

### 64\. CI

```text
ci/
├── mod.rs
├── pipeline_discovery.rs
├── pipeline_model.rs
├── job_discovery.rs
├── matrix_discovery.rs
├── required_checks.rs
├── dependency_order.rs
├── execution_conditions.rs
├── coverage_analysis.rs
├── result_binding.rs
└── ci_report.rs
```

### 65\. Workflows

Expand the existing `workflows.rs`.

```text
workflows/
├── mod.rs
├── workflow_discovery.rs
├── workflow_model.rs
├── syntax_binding.rs
│
├── references/
│   ├── mod.rs
│   ├── local_actions.rs
│   ├── external_actions.rs
│   ├── job_references.rs
│   ├── file_references.rs
│   └── script_references.rs
│
├── execution/
│   ├── mod.rs
│   ├── matrix_binding.rs
│   ├── conditional_execution.rs
│   ├── skipped_jobs.rs
│   └── artifact_binding.rs
│
└── verification/
    ├── mod.rs
    ├── invalid_references.rs
    ├── missing_jobs.rs
    ├── circular_dependencies.rs
    ├── incomplete_coverage.rs
    └── workflow_report.rs
```

### 66\. Makefile

```text
makefile/
├── mod.rs
├── target_discovery.rs
├── phony_targets.rs
├── help_coverage.rs
├── command_binding.rs
├── dependency_binding.rs
├── stale_targets.rs
└── makefile_report.rs
```

### 67\. Deployment manifests

Expand the existing `manifests.rs`.

```text
manifests/
├── mod.rs
├── manifest_discovery.rs
├── manifest_model.rs
├── resource_identity.rs
│
├── kubernetes/
│   ├── mod.rs
│   ├── deployments.rs
│   ├── services.rs
│   ├── configmaps.rs
│   ├── secrets_references.rs
│   ├── probes.rs
│   ├── ports.rs
│   ├── resource_requests.rs
│   └── overlays.rs
│
├── containers/
│   ├── mod.rs
│   ├── dockerfile_binding.rs
│   ├── compose_binding.rs
│   └── image_binding.rs
│
└── verification/
    ├── mod.rs
    ├── orphan_resources.rs
    ├── missing_resources.rs
    ├── incorrect_probes.rs
    ├── incompatible_ports.rs
    ├── configuration_drift.rs
    └── manifest_report.rs
```

### 68\. Settings

Expand the existing `settings.rs`.

```text
settings/
├── mod.rs
├── setting_discovery.rs
├── setting_reference.rs
├── source_usage.rs
├── environment_binding.rs
├── manifest_binding.rs
├── compose_binding.rs
├── runbook_binding.rs
├── secret_reference.rs
├── external_setting_exceptions.rs
├── unused_settings.rs
├── missing_settings.rs
└── settings_report.rs
```

XTASK shall verify configuration names and references without collecting or displaying secret values.

### 69\. Images

Expand the existing `images.rs`.

```text
images/
├── mod.rs
├── image_reference.rs
├── image_discovery.rs
├── publisher_discovery.rs
├── consumer_discovery.rs
├── dockerfile_binding.rs
├── registry_binding.rs
├── tag_policy.rs
├── digest_binding.rs
├── architecture_coverage.rs
├── missing_publishers.rs
├── missing_consumers.rs
└── image_report.rs
```

### 70\. Deployment

Expand the existing `deploy.rs`.

```text
deployment/
├── mod.rs
├── deployment_context.rs
├── deployment_plan.rs
├── environment_reference.rs
│
├── verification/
│   ├── mod.rs
│   ├── manifest_coverage.rs
│   ├── image_availability_binding.rs
│   ├── configuration_coverage.rs
│   ├── migration_requirements.rs
│   └── readiness_requirements.rs
│
├── rollout/
│   ├── mod.rs
│   ├── deployment_discovery.rs
│   ├── rollout_coverage.rs
│   ├── rollout_evidence.rs
│   └── rollback_evidence.rs
│
└── reporting/
    ├── mod.rs
    └── deployment_report.rs
```

XTASK shall verify deployment plans and may coordinate explicitly authorised deployment tools.

Ordinary verification commands must never deploy to production.

### PART XIV — MIGRATION AND COMPATIBILITY

### 71\. Migration

```text
migration/
├── mod.rs
├── migration_reference.rs
├── migration_plan.rs
├── migration_scope.rs
├── migration_dependencies.rs
│
├── repository/
│   ├── mod.rs
│   ├── file_relocation.rs
│   ├── module_relocation.rs
│   ├── crate_restructuring.rs
│   └── reference_reconciliation.rs
│
├── architecture/
│   ├── mod.rs
│   ├── retired_components.rs
│   ├── replacement_components.rs
│   ├── compatibility_facades.rs
│   └── migration_ratchet.rs
│
└── verification/
    ├── mod.rs
    ├── migration_coverage.rs
    ├── migration_regressions.rs
    ├── stale_baselines.rs
    └── migration_report.rs
```

### 72\. Compatibility

```text
compatibility/
├── mod.rs
├── compatibility_model.rs
├── command_compatibility.rs
├── library_api_compatibility.rs
├── published_route_compatibility.rs
├── contract_compatibility.rs
├── generated_file_compatibility.rs
├── configuration_compatibility.rs
├── historical_evidence.rs
├── deprecation.rs
└── compatibility_report.rs
```

Existing command names and public library functions shall remain compatible until their consumers have been reconciled.

### PART XV — SUPPLY CHAIN, RELEASES AND ARTIFACTS

### 73\. Supply-chain assurance

```text
supply_chain/
├── mod.rs
├── dependency_inventory.rs
├── lockfile_verification.rs
├── dependency_source.rs
├── checksum_binding.rs
├── license_inventory.rs
├── vulnerability_evidence_binding.rs
├── native_dependency_inventory.rs
├── build_tool_inventory.rs
├── external_action_inventory.rs
├── software_bill_of_materials.rs
└── supply_chain_report.rs
```

XTASK shall consume established vulnerability databases and verification tools where available.

It must not claim that dependencies are free of known vulnerabilities when its advisory information is unavailable or outdated.

### 74\. Release engineering

```text
release/
├── mod.rs
├── release_context.rs
├── release_identity.rs
├── release_plan.rs
├── version_binding.rs
├── changelog_binding.rs
│
├── preparation/
│   ├── mod.rs
│   ├── source_revision.rs
│   ├── clean_tree_policy.rs
│   ├── required_verification.rs
│   ├── artifact_requirements.rs
│   └── compatibility_requirements.rs
│
├── verification/
│   ├── mod.rs
│   ├── release_gate.rs
│   ├── reproducibility.rs
│   ├── artifact_verification.rs
│   └── provenance_verification.rs
│
└── reporting/
    ├── mod.rs
    ├── release_manifest.rs
    ├── release_evidence.rs
    └── release_report.rs
```

Release preparation must remain distinct from publishing or deploying a release.

### 75\. Artifacts

```text
artifacts/
├── mod.rs
├── artifact_reference.rs
├── artifact_inventory.rs
├── artifact_manifest.rs
├── artifact_validation.rs
│
├── archives/
│   ├── mod.rs
│   ├── archive_plan.rs
│   ├── zip_binding.rs
│   ├── canonical_paths.rs
│   ├── archive_validation.rs
│   └── extraction_safety.rs
│
├── integrity/
│   ├── mod.rs
│   ├── checksum_provider_binding.rs
│   ├── sha256_manifest.rs
│   ├── manifest_verification.rs
│   └── content_verification.rs
│
└── repository_manager/
    ├── mod.rs
    ├── import_manifest.rs
    ├── change_inventory.rs
    ├── base_revision.rs
    └── compatibility_validation.rs
```

For repository delivery, XTASK should support producing one consistent ZIP artifact with a SHA-256 manifest and a recorded base revision.

```text
Vimbai-Engineering-Artifact.zip
├── MANIFEST.json
├── SHA256SUMS
├── CHANGESET.json
├── VERIFICATION.json
└── files/
    └── ...
```

The actual archive layout must be reconciled with the Repository Manager's supported import contract.

XTASK shall not implement its own cryptographic hashing algorithm or duplicate the Repository Manager's approval and repository-write mechanisms.

### 76\. Provenance

```text
provenance/
├── mod.rs
├── provenance_model.rs
├── source_revision.rs
├── source_digest.rs
├── toolchain_identity.rs
├── dependency_identity.rs
├── configuration_identity.rs
├── build_provenance.rs
├── generation_provenance.rs
├── verification_provenance.rs
└── provenance_report.rs
```

### 77\. Evidence

```text
evidence/
├── mod.rs
├── evidence_model.rs
├── evidence_identity.rs
├── evidence_source.rs
├── evidence_scope.rs
├── evidence_revision.rs
├── evidence_collection.rs
├── evidence_validation.rs
├── evidence_freshness.rs
├── evidence_index.rs
├── evidence_export.rs
└── evidence_report.rs
```

Every engineering result must be attributable to the source revision and configuration it actually verified.

Evidence from an earlier revision must not automatically certify a later revision.

### PART XVI — EXECUTION, RESOURCE GOVERNANCE AND OFFLINE ENGINEERING

### 78\. Engineering execution

```text
execution/
├── mod.rs
├── execution_context.rs
├── execution_plan.rs
├── command_binding.rs
├── process_binding.rs
├── argument_validation.rs
├── environment_isolation.rs
├── output_capture.rs
├── cancellation.rs
├── timeout.rs
├── exit_status.rs
├── execution_result.rs
└── execution_report.rs
```

This subsystem shall coordinate engineering subprocesses using supported Rust and operating-system interfaces.

It shall not become a competing production Runtime.

### 79\. Resource governance

```text
resources/
├── mod.rs
├── resource_policy.rs
├── cpu_budget.rs
├── memory_budget.rs
├── storage_budget.rs
├── network_budget.rs
├── parallelism.rs
├── bounded_output.rs
├── incremental_analysis.rs
├── cache_policy.rs
└── resource_report.rs
```

XTASK shall support development on constrained laptops and offline environments as well as powerful CI infrastructure.

Large repository scans should support bounded memory, incremental analysis and configurable concurrency.

No arbitrary repository-size ceiling shall determine whether Vimbai can be verified.

### 80\. Offline engineering

```text
offline/
├── mod.rs
├── offline_mode.rs
├── dependency_availability.rs
├── toolchain_availability.rs
├── local_evidence.rs
├── cached_metadata.rs
├── unavailable_verification.rs
├── deferred_verification.rs
└── offline_report.rs
```

Offline operation shall distinguish what can be verified locally from what requires additional dependencies or external infrastructure.

| Verification                     | Offline capability                                       |
| -------------------------------- | -------------------------------------------------------- |
| Source inspection                | Supported with local source                              |
| Documentation verification       | Supported                                                |
| Dependency boundary analysis     | Supported with sufficient local metadata                 |
| Cargo builds                     | Supported when dependencies and toolchain are available  |
| Financial tests                  | Supported when required test infrastructure is available |
| Remote CI results                | Requires existing local evidence or connectivity         |
| Registry image availability      | Requires appropriate evidence or connectivity            |
| Current vulnerability advisories | Requires current advisory data                           |

### 81\. Portability

```text
portability/
├── mod.rs
├── operating_system.rs
├── path_normalisation.rs
├── filesystem_capabilities.rs
├── process_capabilities.rs
├── toolchain_discovery.rs
├── environment_compatibility.rs
├── encoding.rs
└── portability_report.rs
```

XTASK shall avoid assumptions that every developer uses Linux, a particular shell, a particular filesystem or continuous internet connectivity.

### PART XVII — REPORTING AND DIAGNOSTICS

### 82\. Reporting

```text
reporting/
├── mod.rs
├── report_model.rs
├── report_context.rs
├── finding_summary.rs
├── severity_summary.rs
├── coverage_summary.rs
├── evidence_summary.rs
│
├── formats/
│   ├── mod.rs
│   ├── terminal.rs
│   ├── json.rs
│   ├── markdown.rs
│   ├── junit_binding.rs
│   └── sarif_binding.rs
│
└── aggregation/
    ├── mod.rs
    ├── component_report.rs
    ├── crate_report.rs
    ├── repository_report.rs
    └── release_report.rs
```

### 83\. Engineering findings

Every actionable finding should contain:

```text
Finding
├── Rule identifier
├── Severity
├── Verdict
├── Component
├── Repository-relative path
├── Source location
├── Observed behaviour
├── Expected requirement
├── Authoritative requirement reference
├── Evidence reference
├── Suggested remediation
└── Applicable exception reference
```

### Illustrative finding

```text
Rule: ARCH-DEPENDENCY-001
Verdict: Failed
Severity: Error

Component:
    domains/example

Observed:
    A prohibited direct dependency on another domain.

Expected:
    Cross-domain orchestration must use the approved
    application boundary.

Evidence:
    Cargo.toml dependency declaration.

Remediation:
    Move orchestration to the authoritative application layer.
```

This is an illustrative finding, not a newly discovered violation in a crate named `example`.

### 84\. Diagnostics

```text
diagnostics/
├── mod.rs
├── repository_diagnostics.rs
├── configuration_diagnostics.rs
├── toolchain_diagnostics.rs
├── parser_diagnostics.rs
├── dependency_diagnostics.rs
├── verification_diagnostics.rs
├── evidence_diagnostics.rs
├── support_bundle.rs
└── redaction.rs
```

### 85\. Errors

```text
errors/
├── mod.rs
├── xtask_error.rs
├── repository_error.rs
├── discovery_error.rs
├── parsing_error.rs
├── configuration_error.rs
├── policy_error.rs
├── generation_error.rs
├── verification_error.rs
├── execution_error.rs
├── artifact_error.rs
├── evidence_error.rs
└── exit_mapping.rs
```

Errors must preserve their actual cause.

An unavailable toolchain, invalid source file and failed financial invariant are different outcomes.

### PART XVIII — COMMAND INTERFACE

### 86\. Proposed expanded commands

All commands below are proposed extensions unless identified earlier as existing.

| Command             | Purpose                                |
| ------------------- | -------------------------------------- |
| inspect             | Discover repository inventory          |
| architecture        | Verify architectural structure         |
| boundaries          | Verify dependency rules                |
| dependencies        | Inspect dependency graph               |
| workspace           | Verify workspace membership            |
| ownership           | Verify authoritative responsibility    |
| duplication         | Detect competing implementations       |
| book-policy --check | Verify Book-owned policy               |
| financial --check   | Evaluate financial assurance evidence  |
| ledger --verify     | Coordinate ledger verification         |
| security --check    | Verify security integration            |
| safety              | Verify safe Rust requirements          |
| privacy --check     | Verify privacy requirements            |
| catalog --check     | Verify service catalogue               |
| openapi --check     | Verify API contracts                   |
| contracts --check   | Verify published contracts             |
| gateway             | Verify routing                         |
| reachability        | Verify implementation reachability     |
| wiring              | Verify operation registration          |
| docs                | Verify documentation                   |
| readiness           | Assess applicable readiness evidence   |
| flutter             | Verify Flutter architecture            |
| database --verify   | Coordinate backend conformance         |
| offline --verify    | Coordinate offline verification        |
| build               | Coordinate builds                      |
| test                | Coordinate verification suites         |
| bench               | Coordinate benchmarks                  |
| preflight           | Execute or verify preflight plans      |
| workflows           | Verify CI workflows                    |
| manifests           | Verify deployment manifests            |
| settings            | Verify configuration references        |
| images              | Verify image publication coverage      |
| deploy              | Preserve existing rollout verification |
| release --check     | Verify release readiness               |
| artifact --plan     | Prepare artifact inventory             |
| artifact --verify   | Verify artifact integrity              |
| evidence            | Inspect engineering evidence           |
| diagnostics         | Diagnose engineering environment       |

### 87\. Scope selection

Proposed examples:

```bash
cargo run -p xtask -- inspect
```

```bash
cargo run -p xtask -- architecture --check
```

```bash
cargo run -p xtask -- readiness \
  --scope crates/kernel/ledger-core \
  --target D4
```

```bash
cargo run -p xtask -- verify \
  --scope crates/domains/accounting \
  --offline
```

```bash
cargo run -p xtask -- verify \
  --workspace \
  --format json
```

The proposed interface shall support repository-wide, crate-level, directory-level and changed-component verification.

### 88\. Proposed exit semantics

| Exit code | Meaning                                  |
| --------- | ---------------------------------------- |
| 0         | All required checks passed               |
| 1         | Verification requirements failed         |
| 2         | Invalid invocation or configuration      |
| 3         | Required dependency unavailable          |
| 4         | Verification incomplete or indeterminate |
| 5         | Generation or write conflict             |
| 6         | Internal tooling failure                 |

Existing exit-code behaviour shall be preserved where consumers depend on it, or migrated through a documented compatibility procedure.

### PART XIX — ENGINEERING CONFIGURATION AND POLICY FILES

### 89\. Configuration directory

```text
configuration/
├── README.md
├── xtask.example.toml
├── defaults.toml
│
├── profiles/
│   ├── development.toml
│   ├── offline.toml
│   ├── constrained.toml
│   ├── ci.toml
│   └── release.toml
│
└── reporting/
    ├── terminal.toml
    ├── machine-readable.toml
    └── verification-evidence.toml
```

### 90\. Policies directory

```text
policies/
├── README.md
├── rule-registry.json
│
├── architecture/
│   ├── component-family-bindings.json
│   ├── dependency-rule-bindings.json
│   └── responsibility-bindings.json
│
├── verification/
│   ├── gate-registry.json
│   ├── evidence-requirements.json
│   └── mandatory-check-bindings.json
│
├── exceptions/
│   ├── architecture-exceptions.json
│   └── migration-baselines.json
│
└── generation/
    ├── output-ownership.json
    └── protected-paths.json
```

These files should reference authoritative repository policies rather than reproduce them.

### 91\. Templates

```text
templates/
├── documentation/
│   ├── crate-design.md
│   ├── crate-contract.md
│   ├── component-design.md
│   └── verification-report.md
│
├── evidence/
│   ├── readiness-report.json
│   ├── release-manifest.json
│   └── artifact-manifest.json
│
└── reporting/
    ├── repository-report.md
    ├── architecture-report.md
    └── migration-report.md
```

Templates shall provide structure, not falsely populated implementation or verification claims.

### PART XX — COMPREHENSIVE DOCUMENTATION ARCHITECTURE

### 92\. Normative contracts

```text
contracts/
├── REPOSITORY-DISCOVERY-CONTRACT.md
├── SOURCE-ANALYSIS-CONTRACT.md
├── ARCHITECTURE-VERIFICATION-CONTRACT.md
├── DEPENDENCY-CONTRACT.md
├── WORKSPACE-CONTRACT.md
├── OWNERSHIP-CONTRACT.md
├── DUPLICATION-CONTRACT.md
├── GOVERNANCE-CONTRACT.md
├── POLICY-VERIFICATION-CONTRACT.md
├── BOOK-POLICY-CONTRACT.md
├── FINANCIAL-ASSURANCE-CONTRACT.md
├── LEDGER-ASSURANCE-CONTRACT.md
├── SECURITY-ASSURANCE-CONTRACT.md
├── SAFETY-CONTRACT.md
├── PRIVACY-ASSURANCE-CONTRACT.md
├── CATALOGUE-GENERATION-CONTRACT.md
├── PUBLISHED-CONTRACT-VERIFICATION.md
├── OPENAPI-GENERATION-CONTRACT.md
├── GATEWAY-VERIFICATION-CONTRACT.md
├── REACHABILITY-CONTRACT.md
├── WIRING-CONTRACT.md
├── DOCUMENTATION-CONTRACT.md
├── READINESS-CONTRACT.md
├── APPLICATION-VERIFICATION-CONTRACT.md
├── OFFLINE-SCHEMA-CONTRACT.md
├── DATABASE-ASSURANCE-CONTRACT.md
├── GENERATION-CONTRACT.md
├── VERIFICATION-CONTRACT.md
├── BUILD-CONTRACT.md
├── TEST-ORCHESTRATION-CONTRACT.md
├── PREFLIGHT-CONTRACT.md
├── CI-VERIFICATION-CONTRACT.md
├── DEPLOYMENT-VERIFICATION-CONTRACT.md
├── MIGRATION-CONTRACT.md
├── COMPATIBILITY-CONTRACT.md
├── SUPPLY-CHAIN-CONTRACT.md
├── RELEASE-CONTRACT.md
├── ARTIFACT-CONTRACT.md
├── PROVENANCE-CONTRACT.md
├── EVIDENCE-CONTRACT.md
├── OFFLINE-ENGINEERING-CONTRACT.md
├── RESOURCE-CONTRACT.md
└── REPORTING-CONTRACT.md
```

### 93\. Machine-readable specifications

```text
specifications/
├── repository/
│   ├── repository-inventory.schema.json
│   └── component-inventory.schema.json
│
├── architecture/
│   ├── dependency-graph.schema.json
│   ├── ownership-report.schema.json
│   └── boundary-finding.schema.json
│
├── verification/
│   ├── gate-descriptor.schema.json
│   ├── finding.schema.json
│   ├── verdict.schema.json
│   └── verification-report.schema.json
│
├── generation/
│   ├── generation-plan.schema.json
│   └── generated-output.schema.json
│
├── readiness/
│   ├── readiness-assessment.schema.json
│   └── readiness-evidence.schema.json
│
├── artifacts/
│   ├── artifact-manifest.schema.json
│   ├── changeset.schema.json
│   └── checksum-manifest.schema.json
│
└── release/
    ├── release-manifest.schema.json
    └── release-evidence.schema.json
```

Existing equivalent schemas shall be reused.

### 94\. Supporting documentation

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
│   ├── ENGINEERING_ARCHITECTURE.md
│   ├── REPOSITORY_DISCOVERY.md
│   ├── SOURCE_ANALYSIS.md
│   ├── DEPENDENCY_GOVERNANCE.md
│   ├── AUTHORITATIVE_OWNERSHIP.md
│   ├── DUPLICATION_PREVENTION.md
│   └── TOOLING_INDEPENDENCE.md
│
├── financial/
│   ├── LEDGER_CORE_BOUNDARY.md
│   ├── ACCOUNTING_BOUNDARY.md
│   ├── MONETARY_ASSURANCE.md
│   ├── FINANCIAL_VERIFICATION.md
│   └── INDEPENDENT_INTEGRITY_SUITES.md
│
├── security/
│   ├── THREAT_MODEL.md
│   ├── SAFE_RUST.md
│   ├── SECRET_PROTECTION.md
│   ├── REPOSITORY_CONTAINMENT.md
│   ├── SUBPROCESS_SECURITY.md
│   ├── SUPPLY_CHAIN_SECURITY.md
│   └── ARTIFACT_SECURITY.md
│
├── generation/
│   ├── DETERMINISTIC_GENERATION.md
│   ├── GENERATED_FILE_OWNERSHIP.md
│   ├── ATOMIC_FILE_REPLACEMENT.md
│   └── INTERRUPTED_GENERATION.md
│
├── verification/
│   ├── GATE_REGISTRY.md
│   ├── VERIFICATION_VERDICTS.md
│   ├── COVERAGE_REQUIREMENTS.md
│   ├── TEST_ORCHESTRATION.md
│   ├── EVIDENCE_VALIDATION.md
│   └── READINESS_ASSESSMENT.md
│
├── operations/
│   ├── INSTALLATION.md
│   ├── COMMAND_REFERENCE.md
│   ├── OFFLINE_DEVELOPMENT.md
│   ├── CONSTRAINED_ENVIRONMENTS.md
│   ├── PREFLIGHT.md
│   ├── CI_INTEGRATION.md
│   ├── RELEASE_PREPARATION.md
│   └── TROUBLESHOOTING.md
│
├── integration/
│   ├── CARGO_INTEGRATION.md
│   ├── GIT_INTEGRATION.md
│   ├── FLUTTER_INTEGRATION.md
│   ├── REPOSITORY_MANAGER_INTEGRATION.md
│   ├── DATABASE_TEST_INTEGRATION.md
│   ├── FINANCIAL_INTEGRITY_INTEGRATION.md
│   └── DEPLOYMENT_INTEGRATION.md
│
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── EXISTING_FILE_MAPPING.md
│   ├── ADR_RECONCILIATION.md
│   ├── IMPLEMENTATION_EVIDENCE.md
│   └── VERIFICATION_EVIDENCE.md
│
└── components/
    └── [Mirror every substantive src/ directory and file]
```

### 95\. Runbooks

```text
runbooks/
├── FIRST_RUN.md
├── OFFLINE_BOOTSTRAP.md
├── FAILED_PREFLIGHT.md
├── FAILED_ARCHITECTURE_GATE.md
├── DEPENDENCY_VIOLATION.md
├── DUPLICATE_IMPLEMENTATION.md
├── FINANCIAL_VERIFICATION_FAILURE.md
├── SECURITY_VERIFICATION_FAILURE.md
├── MISSING_TEST_INFRASTRUCTURE.md
├── STALE_GENERATED_FILES.md
├── INTERRUPTED_GENERATION.md
├── INVALID_WORKFLOW.md
├── FAILED_RELEASE_GATE.md
├── ARTIFACT_VERIFICATION_FAILURE.md
├── REPOSITORY_MANAGER_DELIVERY.md
└── READINESS_REASSESSMENT.md
```

### 96\. Per-file design standard

Every substantive XTASK source file shall have an applicable specification covering:

| Section           | Required information                         |
| ----------------- | -------------------------------------------- |
| Purpose           | Why the component exists                     |
| Ownership         | Its authoritative engineering responsibility |
| Scope             | What it handles                              |
| Non-scope         | Responsibilities it must not duplicate       |
| Inputs            | Accepted source and evidence                 |
| Outputs           | Findings, artifacts or reports               |
| Dependencies      | Permitted dependencies                       |
| Consumers         | Expected callers                             |
| Interfaces        | Supported contracts                          |
| Preconditions     | Required input conditions                    |
| Postconditions    | Expected outcomes                            |
| Invariants        | Binding requirements                         |
| Algorithm         | Engineering analysis behaviour               |
| Completeness      | What the analysis can establish              |
| Limitations       | Unsupported cases                            |
| Determinism       | Reproducibility requirements                 |
| Security          | Trust boundaries                             |
| Privacy           | Sensitive information protection             |
| Concurrency       | Parallel execution behaviour                 |
| Resources         | CPU, memory and storage requirements         |
| Offline operation | Disconnected capabilities                    |
| Failure handling  | Error and verdict semantics                  |
| Recovery          | Interrupted operation handling               |
| Compatibility     | Existing consumer preservation               |
| Testing           | Verification requirements                    |
| Acceptance        | Completion criteria                          |
| Traceability      | Authoritative requirement references         |

### PART XXI — TESTING XTASK ITSELF

### 97\. Preserve existing integration tests

All 18 existing integration test files shall be preserved or migrated through documented equivalent coverage.

The existing Book policy fixture shall also remain supported.

### 98\. Expanded test architecture

```text
tests/
├── app_addresses.rs
├── catalog_is_current.rs
├── contracts_cover_every_address.rs
├── dependency_rules.rs
├── deploy_rollout.rs
├── domain_docs.rs
├── env_settings.rs
├── flutter_migration.rs
├── gateway_addresses.rs
├── image_claims.rs
├── offline_schema.rs
├── openapi_owners.rs
├── preflight_coverage.rs
├── repository_rules.rs
├── standing_rules.rs
├── store_config.rs
├── workflow_references.rs
├── workspace_membership.rs
│
├── support/
│   ├── mod.rs
│   ├── temporary_repository.rs
│   ├── synthetic_workspace.rs
│   ├── fixture_builder.rs
│   ├── subprocess_fixture.rs
│   └── failure_injection.rs
│
├── repository/
│   ├── discovery.rs
│   ├── unreadable_directory.rs
│   ├── symlink_containment.rs
│   ├── deterministic_ordering.rs
│   └── concurrent_writes.rs
│
├── parsing/
│   ├── rust_attributes.rs
│   ├── dependency_aliases.rs
│   ├── workspace_inheritance.rs
│   ├── unsupported_syntax.rs
│   └── malformed_inputs.rs
│
├── architecture/
│   ├── prohibited_dependencies.rs
│   ├── circular_dependencies.rs
│   ├── runtime_classification.rs
│   ├── unknown_component.rs
│   └── exception_expiry.rs
│
├── duplication/
│   ├── competing_owners.rs
│   ├── duplicate_registrations.rs
│   ├── duplicated_financial_rules.rs
│   └── legitimate_facades.rs
│
├── financial/
│   ├── monetary_policy.rs
│   ├── ledger_boundary.rs
│   ├── account_vocabulary.rs
│   └── missing_integrity_evidence.rs
│
├── security/
│   ├── unsafe_attribute_detection.rs
│   ├── custom_cargo_targets.rs
│   ├── secret_redaction.rs
│   ├── command_argument_safety.rs
│   └── archive_path_containment.rs
│
├── generation/
│   ├── deterministic_output.rs
│   ├── read_only_check.rs
│   ├── handwritten_preservation.rs
│   ├── concurrent_modification.rs
│   └── interrupted_generation.rs
│
├── verification/
│   ├── incomplete_discovery.rs
│   ├── missing_dependencies.rs
│   ├── skipped_tests.rs
│   ├── stale_evidence.rs
│   └── verdict_aggregation.rs
│
├── readiness/
│   ├── missing_design.rs
│   ├── incomplete_contract.rs
│   ├── unsupported_claim.rs
│   └── evidence_traceability.rs
│
├── ci/
│   ├── argument_mismatch.rs
│   ├── missing_matrix_coverage.rs
│   ├── invalid_workflow.rs
│   └── skipped_required_job.rs
│
├── release/
│   ├── incomplete_verification.rs
│   ├── dirty_source_policy.rs
│   ├── artifact_integrity.rs
│   └── reproducibility.rs
│
└── fixtures/
    ├── book-policy/
    │   └── rules.json
    ├── synthetic-repositories/
    ├── cargo-manifests/
    ├── rust-sources/
    ├── architecture-cases/
    ├── contract-cases/
    ├── workflow-cases/
    ├── generation-cases/
    └── expected-reports/
```

Nested test files must be registered in actual Cargo test targets.

### 99\. Testing principles

XTASK's verification mechanisms must themselves be verified.

Every important gate should have evidence for:

* A valid input that passes.

* An invalid input that fails.

* An incomplete input that cannot pass.

* A malformed input that produces a meaningful error.

* An authorised exception.

* An expired or stale exception.

* Deterministic repeated evaluation.

* Applicable cross-platform behaviour.

### 100\. Critical acceptance scenarios

| Scenario                                          | Required outcome                       |
| ------------------------------------------------- | -------------------------------------- |
| New crate absent from workspace                   | Detect omission                        |
| New crate has no recognised architectural family  | Report unclassified component          |
| Domain directly imports prohibited domain         | Detect boundary violation              |
| Production crate depends on XTASK                 | Refuse architecture verification       |
| Duplicate financial implementation                | Report competing responsibility        |
| Compatibility facade delegates correctly          | Do not falsely classify as duplication |
| Unsafe attribute exists only in a comment         | Do not accept it                       |
| Custom Cargo binary lacks safety requirement      | Detect omission                        |
| Directory cannot be read                          | Mark verification incomplete           |
| Symlink escapes repository                        | Refuse unauthorised traversal          |
| Generated catalogue is stale                      | Fail check mode                        |
| Check mode encounters stale output                | Do not modify files                    |
| Handwritten OpenAPI contract exists               | Preserve it                            |
| Generator runs twice                              | Equivalent canonical output            |
| Two generators write concurrently                 | Detect or safely coordinate conflict   |
| Generator interrupted                             | Recover or report incomplete state     |
| Gateway route has no handler                      | Report missing implementation          |
| Handler has no published contract                 | Report coverage gap                    |
| Route ownership ambiguous                         | Report unresolved ownership            |
| Source module is publicly exported but unused     | Report applicable reachability gap     |
| Fresh offline schema differs from upgraded schema | Detect inconsistency                   |
| CI runs additional verification flags             | Detect preflight mismatch              |
| PostgreSQL test skipped                           | Record skipped or blocked              |
| Required verification unavailable offline         | Do not certify success                 |
| Evidence belongs to an older revision             | Reject or mark stale                   |
| Design contains unsupported readiness claims      | Report insufficient evidence           |
| Archive contains unsafe relative paths            | Refuse artifact                        |
| Artifact checksum differs                         | Fail integrity verification            |
| Required release verification fails               | Block release readiness                |
| Developer has limited resources                   | Support bounded engineering execution  |

### 101\. XTASK benchmarks

```text
benches/
├── repository_discovery.rs
├── source_parsing.rs
├── dependency_graph.rs
├── architecture_verification.rs
├── duplication_analysis.rs
├── route_discovery.rs
├── contract_generation.rs
├── documentation_verification.rs
├── incremental_analysis.rs
├── evidence_aggregation.rs
├── artifact_verification.rs
└── memory_footprint.rs
```

These benchmarks shall measure engineering tooling performance, not financial algorithm performance.

### PART XXII — EXISTING FILE MIGRATION

### 102\. Complete existing source mapping

| Existing file     | Proposed authoritative destination            |
| ----------------- | --------------------------------------------- |
| app_calls.rs      | applications/, flutter/interfaces/            |
| book_policy.rs    | book_policy/                                  |
| boundaries.rs     | architecture/boundaries/, dependencies/       |
| business_words.rs | book_policy/vocabulary/, policies/ratchets/   |
| catalog.rs        | catalogue/                                    |
| crates.rs         | architecture/components/                      |
| deploy.rs         | deployment/rollout/                           |
| documentation.rs  | documentation/                                |
| domains.rs        | documentation/architecture/                   |
| flutter.rs        | flutter/                                      |
| gateway.rs        | gateway/                                      |
| images.rs         | images/                                       |
| lib.rs            | Preserve public library facade                |
| main.rs           | Preserve binary entry point; delegate to cli/ |
| makefile.rs       | makefile/                                     |
| manifests.rs      | manifests/                                    |
| offline_schema.rs | offline_schema/                               |
| openapi.rs        | openapi/                                      |
| owners.rs         | ownership/                                    |
| preflight.rs      | preflight/                                    |
| published.rs      | catalogue/published/                          |
| reachability.rs   | reachability/                                 |
| readme.rs         | documentation/claims/                         |
| repository.rs     | repository/                                   |
| runbook.rs        | documentation/operations/                     |
| safety.rs         | safety/                                       |
| servers.rs        | applications/                                 |
| settings.rs       | settings/                                     |
| single_source.rs  | duplication/                                  |
| vocabulary.rs     | book_policy/vocabulary/                       |
| wiring.rs         | wiring/, duplication/registrations/           |
| workflows.rs      | workflows/, ci/                               |
| workspace.rs      | workspace/                                    |

Existing public module paths should remain available through compatibility re-exports where necessary.

There shall be no XTASK V2.

### PART XXIII — NORMATIVE INVARIANTS

### 103\. XTASK invariants

| ID     | Binding requirement                                                |
| ------ | ------------------------------------------------------------------ |
| XT-001 | Authored Rust shall forbid unsafe code                             |
| XT-002 | Package identity shall remain xtask                                |
| XT-003 | XTASK shall remain private workspace tooling                       |
| XT-004 | Production crates shall not depend on XTASK                        |
| XT-005 | XTASK shall remain independently buildable                         |
| XT-006 | No duplicate Ledger Core                                           |
| XT-007 | No duplicate accounting engine                                     |
| XT-008 | No duplicate financial calculation engine                          |
| XT-009 | No duplicate security engine                                       |
| XT-010 | No duplicate database engine                                       |
| XT-011 | No duplicate production Runtime                                    |
| XT-012 | No duplicate production gateway                                    |
| XT-013 | No duplicate business document engine                              |
| XT-014 | No duplicate Book policy engine                                    |
| XT-015 | Authoritative repository policies shall remain authoritative       |
| XT-016 | New crates shall be discoverable                                   |
| XT-017 | Unknown architectural families shall be reported                   |
| XT-018 | Prohibited dependencies shall be detected                          |
| XT-019 | Dependency aliases shall be resolved appropriately                 |
| XT-020 | Conditional compilation limitations shall be explicit              |
| XT-021 | Incomplete discovery shall not pass comprehensive verification     |
| XT-022 | Unreadable source shall remain visible as missing evidence         |
| XT-023 | Repository traversal shall respect containment                     |
| XT-024 | Symbolic links shall follow explicit policy                        |
| XT-025 | Source analysis shall preserve relevant source locations           |
| XT-026 | Unsupported syntax shall not silently pass                         |
| XT-027 | Restricted scanners shall not claim complete parsing               |
| XT-028 | Engineering exceptions shall be traceable                          |
| XT-029 | Migration baselines shall not permit regression                    |
| XT-030 | Stale exceptions shall be identified                               |
| XT-031 | Duplicate authoritative implementations shall be reported          |
| XT-032 | Legitimate delegation shall not be treated as duplication          |
| XT-033 | Book-owned data shall not become hardcoded engine policy           |
| XT-034 | Financial purposes shall remain authoritative                      |
| XT-035 | Financial verification shall use authoritative suites              |
| XT-036 | Static analysis shall not certify financial execution              |
| XT-037 | Monetary precision claims shall require evidence                   |
| XT-038 | Security integration claims shall require evidence                 |
| XT-039 | Authored-code safety shall be distinguished from dependency safety |
| XT-040 | Secrets shall not appear in diagnostic output                      |
| XT-041 | External information transfer shall require applicable authority   |
| XT-042 | Check mode shall remain read-only                                  |
| XT-043 | Generated artifacts shall have authoritative inputs                |
| XT-044 | Handwritten contracts shall be protected                           |
| XT-045 | Equivalent generation inputs shall produce equivalent outputs      |
| XT-046 | Concurrent modifications shall not be silently overwritten         |
| XT-047 | Interrupted generation shall remain recoverable                    |
| XT-048 | Multi-file atomicity shall not be falsely claimed                  |
| XT-049 | Published route coverage shall be verifiable                       |
| XT-050 | Ownership ambiguity shall remain visible                           |
| XT-051 | Reachability shall be distinguished from execution evidence        |
| XT-052 | Documentation existence shall not establish technical correctness  |
| XT-053 | Readiness shall follow authoritative criteria                      |
| XT-054 | Skipped tests shall not count as passed                            |
| XT-055 | Blocked checks shall remain visible                                |
| XT-056 | Verification coverage shall be explicit                            |
| XT-057 | Evidence shall identify the verified revision                      |
| XT-058 | Stale evidence shall not certify newer revisions                   |
| XT-059 | Build claims shall require actual build evidence                   |
| XT-060 | Performance claims shall require measured evidence                 |
| XT-061 | Preflight shall reconcile applicable CI requirements               |
| XT-062 | Deployment verification shall not implicitly deploy                |
| XT-063 | Release preparation shall not implicitly publish                   |
| XT-064 | Artifact paths shall be validated                                  |
| XT-065 | Artifact integrity shall be independently verifiable               |
| XT-066 | Existing supported commands shall remain compatible                |
| XT-067 | No arbitrary repository-volume ceilings                            |
| XT-068 | Physical resource constraints shall be respected                   |
| XT-069 | Offline limitations shall be explicitly reported                   |
| XT-070 | No empty placeholder implementation shall satisfy a readiness gate |
| XT-071 | Required verification failures shall block release readiness       |
| XT-072 | Engineering correctness shall take precedence over convenience     |

### PART XXIV — IMPLEMENTATION ROADMAP

### 104\. Dependency-first implementation sequence

| Phase | Required work                                         |
| ----- | ----------------------------------------------------- |
| 1     | Complete repository-wide engineering discovery        |
| 2     | Read all existing XTASK source and tests completely   |
| 3     | Reconcile applicable AGENTS instructions              |
| 4     | Reconcile architectural decisions                     |
| 5     | Discover every existing XTASK consumer                |
| 6     | Execute baseline XTASK tests                          |
| 7     | Establish command compatibility inventory             |
| 8     | Strengthen repository traversal                       |
| 9     | Introduce explicit discovery completeness             |
| 10    | Correct concurrent temporary-file handling            |
| 11    | Introduce recoverable generation plans                |
| 12    | Consolidate shared source parsing                     |
| 13    | Strengthen Rust syntax analysis                       |
| 14    | Reconcile Cargo metadata integration                  |
| 15    | Expand architectural family classification            |
| 16    | Strengthen dependency graph verification              |
| 17    | Strengthen workspace membership verification          |
| 18    | Establish authoritative ownership bindings            |
| 19    | Consolidate duplication detection                     |
| 20    | Strengthen Book policy verification                   |
| 21    | Preserve business vocabulary ratchets                 |
| 22    | Establish financial assurance bindings                |
| 23    | Integrate independent ledger verification evidence    |
| 24    | Establish security assurance bindings                 |
| 25    | Strengthen safe Rust verification                     |
| 26    | Establish privacy assurance                           |
| 27    | Consolidate service catalogue generation              |
| 28    | Strengthen published contract verification            |
| 29    | Preserve handwritten OpenAPI contracts                |
| 30    | Strengthen gateway and reachability verification      |
| 31    | Consolidate operation wiring verification             |
| 32    | Expand documentation governance                       |
| 33    | Integrate authoritative readiness criteria            |
| 34    | Strengthen application verification                   |
| 35    | Expand offline schema verification                    |
| 36    | Integrate cross-backend database conformance          |
| 37    | Establish reusable verification gate registry         |
| 38    | Establish structured verdict semantics                |
| 39    | Establish build orchestration                         |
| 40    | Establish test orchestration                          |
| 41    | Strengthen preflight and CI equivalence               |
| 42    | Strengthen workflow verification                      |
| 43    | Strengthen deployment manifest verification           |
| 44    | Strengthen configuration and image verification       |
| 45    | Establish supply-chain assurance                      |
| 46    | Establish release preparation                         |
| 47    | Establish artifact packaging and verification         |
| 48    | Establish provenance and evidence aggregation         |
| 49    | Introduce resource-aware incremental analysis         |
| 50    | Verify offline and cross-platform operation           |
| 51    | Complete compatibility migration                      |
| 52    | Complete per-component design documentation           |
| 53    | Complete XTASK regression and failure-injection tests |
| 54    | Complete engineering performance benchmarks           |
| 55    | Conduct D4 design readiness assessment                |

Implementation shall preserve functioning existing commands throughout migration.

### PART XXV — D4 AND PRODUCTION ACCEPTANCE

### 105\. D4 assessment

### XTASK D4 review checklist

0/24

### 0%

Complete existing source inspection

Repository instructions reconciled

Architecture decisions reconciled

Existing commands and consumers mapped

Responsibility boundaries established

No production component duplication

Repository discovery contract established

Parsing limitations specified

Dependency verification specified

Ownership verification specified

Book policy verification specified

Financial assurance boundaries established

Ledger verification integration specified

Security assurance specified

Generation and recovery specified

Contract verification specified

Documentation governance specified

Readiness framework reconciled

Build and test orchestration specified

CI and preflight verification specified

Artifact and release contracts specified

Offline and resource requirements specified

Per-file specifications completed

Acceptance criteria traceable

Manual review aid. Checked items do not independently establish D4 certification.

### 106\. Production tooling acceptance

| Area                | Required evidence                                |
| ------------------- | ------------------------------------------------ |
| Independence        | Builds without production crate dependencies     |
| Compatibility       | Existing commands and consumers remain supported |
| Safety              | Applicable safe Rust requirements verified       |
| Discovery           | Complete and bounded repository traversal        |
| Architecture        | Dependency and responsibility rules verified     |
| Financial assurance | Authoritative test evidence correctly aggregated |
| Security            | Integration and engineering security verified    |
| Generation          | Deterministic, recoverable output generation     |
| Documentation       | Coverage and claims verified                     |
| Readiness           | Evidence-based assessments                       |
| CI                  | Required verification coverage established       |
| Release             | Failed or incomplete gates prevent certification |
| Artifacts           | Integrity and containment verified               |
| Offline             | Supported disconnected execution verified        |
| Resources           | Bounded processing verified                      |
| Testing             | Mandatory XTASK verification executed and passed |

### PART XXVI — EXPECTED IMPACT ON VIMBAI

### 107\. What the expanded XTASK will enable

Architectural integrity

Prevent unauthorised coupling and competing implementations.

Financial assurance

Trace actual ledger and accounting verification evidence.

Documentation correctness

Keep designs, contracts and implementation references aligned.

Controlled development

Detect architectural regressions before release.

Reproducible artifacts

Consistent archives, manifests and verification evidence.

Offline engineering

Perform supported repository checks without internet access.

Scalable governance

Automatically discover and verify newly introduced crates.

Evidence-based readiness

Distinguish proposed, implemented, tested and verified capabilities.

### 108\. Repository evidence

The following resources were inspected at commit `4f70d7e35450ebdde7d20d6932d47ce7acde62ed`.

| Repository resource        | Inspection                                                               |
| -------------------------- | ------------------------------------------------------------------------ |
| rust/xtask/                | Complete recursive inventory                                             |
| Cargo.toml                 | Completely read                                                          |
| lib.rs                     | Completely read                                                          |
| main.rs                    | Initial command definitions inspected                                    |
| boundaries.rs              | Initial architecture definitions inspected                               |
| repository.rs              | Discovery and atomic writing inspected                                   |
| book_policy.rs             | Initial policy verification inspected                                    |
| preflight.rs               | Initial CI comparison inspected                                          |
| safety.rs                  | Initial safety verification inspected                                    |
| Remaining source modules   | Introductory responsibilities inspected; some retrieval output truncated |
| Existing integration tests | Directory inventory verified; complete test bodies not audited           |

### 109\. Completion status

Existing repository entries

### 57

Existing source modules

### 33

Normative invariants

### 72

Implementation phases

### 55

Design sections

### 109

D4 certificationPending

Outstanding work and limitations: I read the actual repository and grounded the existing module inventory and identified weaknesses in retrieved source. However, I have not completed a line-by-line audit of every source file and integration test, reconciled every applicable ADR and AGENTS instruction, or inspected all open pull requests and consumers.

The expanded directory architecture, additional commands, structured verdicts, release tooling and readiness mechanisms are proposed design decisions. The supporting documents are specified but have not individually been authored. No repository files have been modified, and no tests have been executed.

The most important architectural principle is that XTASK should become Vimbai's engineering assurance system, not another implementation of Vimbai itself.

As Vimbai expands, XTASK should automatically discover new components, verify their architectural boundaries, detect duplicated responsibilities, reconcile their documentation and contracts, and establish whether sufficient evidence exists to support their claimed readiness.

Ledger Core remains the authority for financial recording. XTASK verifies that the authority is respected.

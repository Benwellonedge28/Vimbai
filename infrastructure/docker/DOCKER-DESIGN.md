**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI DOCKER INFRASTRUCTURE

### Comprehensive containerisation, deployment, security, scalability, resilience and sovereign infrastructure design

| Property                     | Specification                                |
| ---------------------------- | -------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                       |
| Target directory             | infrastructure/docker/                       |
| Master design document       | DOCKER-DESIGN.md                             |
| Normative contract           | DOCKER-CONTRACT.md                           |
| Architectural classification | Container build and execution infrastructure |
| Development strategy         | Expand existing infrastructure               |
| Target design readiness      | D4                                           |
| Verified repository commit   | 89a3cdbfd88baf83d22390dc1ca06231133bb687     |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory structure

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of `infrastructure/docker/`.

The directory currently contains three files.

```text
infrastructure/docker/
├── Dockerfile.flutter-web
├── Dockerfile.gateway
└── Dockerfile.rust
```

| Existing file          | Verified size |
| ---------------------- | ------------- |
| Dockerfile.flutter-web | 923 bytes     |
| Dockerfile.gateway     | 929 bytes     |
| Dockerfile.rust        | 2,177 bytes   |
| Total                  | 4,029 bytes   |

An important architectural distinction is that `infrastructure/docker/` is not a Rust crate. It is deployment infrastructure and should remain so. It does not need a `Cargo.toml`, `src/lib.rs` or an independent production runtime.

Its responsibility is to package and execute Vimbai's existing components securely, reproducibly and efficiently, without implementing their financial or operational logic.

### 2\. Verified Dockerfile implementation

I read all three Dockerfiles completely at the pinned repository commit.

### 2.1 `Dockerfile.rust`

The existing Dockerfile uses a shared, multi-stage build for Rust applications.

| Property             | Existing implementation        |
| -------------------- | ------------------------------ |
| Builder              | rust:1-slim                    |
| Runtime              | debian:bookworm-slim           |
| Build context        | Repository root                |
| Package selection    | PACKAGE build argument         |
| Binary selection     | BIN build argument             |
| Compilation          | cargo build --release --locked |
| Runtime executable   | /usr/local/bin/app             |
| Runtime dependencies | CA certificates and curl       |
| Default health port  | 8099                           |
| Health endpoint      | /health                        |

The documented build targets are:

| Application            | Cargo package | Binary        |
| ---------------------- | ------------- | ------------- |
| API engine             | vimbai_api    | vimbai-api    |
| Worker                 | vimbai_worker | vimbai-worker |
| Synchronisation server | vimbai_sync   | vimbai-sync   |

The Dockerfile deliberately uses one shared Rust build definition rather than separate definitions that could drift apart.

It also copies:

```text
gateway/go/config/services.json
```

into the build environment because the Rust gateway adapter requires that routing catalogue during compilation.

This existing cross-directory dependency must be preserved until an approved architectural change removes it.

### 2.2 `Dockerfile.gateway`

The existing Go gateway image uses a multi-stage build.

| Property             | Existing implementation          |
| -------------------- | -------------------------------- |
| Builder              | golang:1.27-alpine               |
| Runtime              | alpine:3.24                      |
| Build context        | gateway/go/                      |
| Dependency manifests | go.mod, go.sum                   |
| Compilation          | CGO_ENABLED=0 go build -trimpath |
| Version argument     | VERSION, default dev             |
| Runtime user         | Non-root gateway                 |
| Runtime executable   | /usr/local/bin/gateway           |
| Configuration        | /app/config                      |
| Port                 | 8081                             |
| Health endpoint      | /health                          |

The Dockerfile explicitly states that the gateway handles routing, authentication, rate limiting, resilience, proxying and observability, but contains no financial logic.

This boundary shall remain unchanged.

### 2.3 `Dockerfile.flutter-web`

| Property             | Existing implementation           |
| -------------------- | --------------------------------- |
| Builder              | ghcr.io/cirruslabs/flutter:stable |
| Runtime              | nginx:1.29-alpine                 |
| Build context        | apps/flutter/                     |
| Dependency manifests | pubspec.yaml, pubspec.lock        |
| Compilation          | flutter build web --release       |
| Static content       | /usr/share/nginx/html             |
| Port                 | 80                                |
| Health endpoint      | /health                           |
| Routing              | Single-page application fallback  |

The existing image builds Vimbai's Flutter application and serves its web output without requiring a Flutter toolchain in the runtime container.

The Dockerfile currently generates its Nginx configuration through an inline `printf` command.

### 3\. Verified neighbouring infrastructure

The complete `infrastructure/` inventory contains 46 entries and establishes the following existing ownership structure:

```text
infrastructure/
├── README.md
├── docker/
├── compose/
│   ├── compose.yaml
│   ├── compose.dev.yaml
│   ├── compose.test.yaml
│   └── compose.observability.yaml
├── kubernetes/
│   ├── base/
│   └── overlays/
│       ├── development/
│       ├── staging/
│       └── production/
├── monitoring/
│   ├── prometheus.yml
│   ├── alert_rules.yml
│   ├── otel-collector-config.yaml
│   └── grafana/
└── security/
    └── README.md
```

Therefore, Docker must not absorb Compose orchestration, Kubernetes deployment definitions, monitoring infrastructure or central security policy.

It should provide the secure, portable container images consumed by those components.

### 4\. Verified infrastructure architecture

I also read the infrastructure README, base Compose configuration, infrastructure Security README, selected Kubernetes manifests, root `.dockerignore` and Rust workspace manifest.

The infrastructure README explicitly establishes the principle:

> One estate, not forty.

Vimbai deliberately consolidated its services into one financial engine, rather than deploying every financial domain as an independent container.

This is a fundamental architectural constraint for the expanded Docker infrastructure.

Adding a new financial crate must not automatically require adding a new Dockerfile, container, network port or deployment.

Accounting, Ledger Core, Treasury, Assets, Inventory, Taxation, Payroll and other domains should continue to execute through their authoritative application entry points.

### 5\. Verified inconsistencies and weaknesses

The additional repository inspection revealed several important issues.

| ID      | Verified observation                                                                  | Required improvement                                    |
| ------- | ------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| DK-F001 | Rust builder uses rust:1-slim                                                         | Pin approved toolchain and image digest                 |
| DK-F002 | Flutter builder uses stable                                                           | Pin exact Flutter SDK and image digest                  |
| DK-F003 | Runtime base images use mutable tags                                                  | Introduce immutable image references                    |
| DK-F004 | Rust runtime does not declare a non-root user                                         | Establish least-privilege execution                     |
| DK-F005 | Flutter runtime does not declare a non-root user                                      | Establish hardened static web execution                 |
| DK-F006 | Rust Dockerfile copies the complete Rust directory                                    | Minimise and validate build inputs                      |
| DK-F007 | Rust dependency downloads and compilation share one build step                        | Improve dependency caching and offline builds           |
| DK-F008 | Rust build accepts arbitrary PACKAGE and BIN arguments                                | Validate supported target combinations                  |
| DK-F009 | Go build does not explicitly enforce readonly module resolution                       | Strengthen dependency reproducibility                   |
| DK-F010 | Flutter dependency resolution does not explicitly enforce the lockfile                | Enforce supported locked resolution                     |
| DK-F011 | Nginx configuration is generated inline                                               | Introduce reviewable configuration files                |
| DK-F012 | Rust image health probe is inherited by the worker                                    | Separate HTTP and background execution health contracts |
| DK-F013 | Existing /health endpoint does not establish database readiness                       | Distinguish liveness from readiness                     |
| DK-F014 | Compose still configures Neo4j                                                        | Reconcile with PostgreSQL deployment architecture       |
| DK-F015 | Kubernetes engine and worker configure PostgreSQL                                     | Resolve Compose and Kubernetes database inconsistency   |
| DK-F016 | Compose includes default development secrets                                          | Prevent insecure defaults in production                 |
| DK-F017 | Kubernetes engine and worker reference :latest                                        | Enforce immutable production image identities           |
| DK-F018 | Infrastructure Security README claims cluster images never use latest                 | Correct documentation and implementation inconsistency  |
| DK-F019 | Root .dockerignore does not explicitly exclude common secret and backup file patterns | Strengthen build-context protection                     |
| DK-F020 | No Docker-specific tests or contracts exist in the inspected directory                | Establish independent image verification                |
| DK-F021 | No Docker-specific offline distribution mechanism exists in the directory             | Introduce portable image bundles                        |
| DK-F022 | Dockerfile comment mentions four binaries but documents three                         | Reconcile supported image targets                       |

These are not hypothetical observations. They arise from the inspected repository files.

The database inconsistency is particularly important: the Dockerfiles themselves must remain database-neutral, while Compose, Kubernetes and their configuration must be reconciled with the authoritative database architecture.

### PART II — PURPOSE AND ARCHITECTURAL POSITION

### 6\. Purpose of `infrastructure/docker/`

The Docker infrastructure shall provide Vimbai with secure, reproducible, portable, resource-efficient and independently verifiable container images.

It shall support deployment ranging from a small self-hosted computer to large distributed infrastructure.

Its responsibilities shall include:

* Container image construction.

* Build dependency management.

* Reproducible compilation.

* Multi-architecture packaging.

* Runtime image hardening.

* Container lifecycle integration.

* Image integrity verification.

* Software supply-chain protection.

* Offline image distribution.

* Resource-efficient execution.

* Container compatibility.

* Image provenance and traceability.

* Release packaging.

* Independent image verification.

* Long-term deployment portability.

It shall not implement financial, accounting, security-policy or business-domain functionality.

### 7\. Fundamental architectural position

Authoritative Vimbai source code

Rust workspace · Go gateway · Flutter application

### infrastructure/docker/

Build · Package · Harden · Verify · Distribute

Engine image

Gateway image

Worker image

Sync image

Flutter web image

Approved maintenance images

Compose

Local and self-hosted deployment

Kubernetes

Cluster deployment

Both deployment mechanisms consume the same verified application images.

### 8\. Responsibility boundaries

| Component               | Authoritative responsibility         | Docker responsibility                       |
| ----------------------- | ------------------------------------ | ------------------------------------------- |
| Ledger Core             | Financial recording invariants       | Package applications containing Ledger Core |
| Accounting              | Financial recognition and treatment  | Provide compatible execution environment    |
| Common                  | Shared primitives and exact money    | Preserve compiled behaviour                 |
| Application             | Cross-domain orchestration           | Package application entry points            |
| Runtime                 | Production execution and scheduling  | Container lifecycle integration             |
| Database                | Persistence and transactions         | Supply compatible runtime dependencies      |
| Security                | Security decisions and enforcement   | Container-level hardening                   |
| Identity                | Authentication and identity evidence | Secure runtime configuration binding        |
| Tenancy                 | Organisation and Book authority      | Infrastructure isolation support            |
| Offline Sync            | Replication and reconciliation       | Package sync application                    |
| Events                  | Event infrastructure                 | Provide execution environment               |
| Documents               | Document processing and lifecycle    | Supply approved runtime dependencies        |
| Gateway                 | Routing and request enforcement      | Build and package gateway                   |
| Compose                 | Single-host service orchestration    | Consume images                              |
| Kubernetes              | Cluster orchestration                | Consume images                              |
| Monitoring              | Metrics, dashboards and alerts       | Expose supported observation interfaces     |
| Infrastructure Security | Deployment security policy           | Implement applicable image controls         |
| XTASK                   | Engineering automation               | Coordinate image builds and verification    |
| rust/tests/             | Independent system verification      | Supply image execution targets              |

### 9\. What must never be implemented in Docker

Dockerfiles, entrypoints and image utilities shall not implement:

* Journal posting.

* Double-entry validation.

* Accounting recognition.

* Monetary arithmetic.

* Currency conversion.

* Financial calculations.

* Tax calculations.

* Inventory valuation.

* Organisation membership.

* Book access decisions.

* Application authentication.

* Financial reconciliation.

* Production job scheduling.

* Distributed consensus.

* Database transaction algorithms.

* Offline conflict resolution.

* Payment processing or money transfers.

These remain responsibilities of the authoritative components.

### PART III — COMPREHENSIVE EXPANDED DIRECTORY STRUCTURE

### 10\. Proposed root architecture

```text
infrastructure/docker/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── DOCKER-DESIGN.md
├── DOCKER-CONTRACT.md
│
├── Dockerfile.rust
├── Dockerfile.gateway
├── Dockerfile.flutter-web
│
├── Dockerfile.rust.dockerignore
├── Dockerfile.gateway.dockerignore
├── Dockerfile.flutter-web.dockerignore
│
├── docker-bake.hcl
│
├── build/
├── images/
├── base/
├── toolchains/
├── dependencies/
├── contexts/
├── configuration/
├── runtime/
├── entrypoints/
├── health/
├── security/
├── isolation/
├── resources/
├── networking/
├── storage/
├── lifecycle/
├── platforms/
├── reproducibility/
├── caching/
├── offline/
├── distribution/
├── registry/
├── release/
├── provenance/
├── sbom/
├── signing/
├── compatibility/
├── migration/
├── verification/
├── tests/
├── benchmarks/
├── fixtures/
├── specifications/
├── contracts/
├── examples/
├── runbooks/
└── docs/
```

The three existing Dockerfiles shall be preserved and expanded.

The additional directories represent proposed responsibilities. They should only be introduced when they contain meaningful implementation, configuration, verification or documentation.

No unnecessary Rust crate, empty subsystem or duplicate deployment mechanism shall be introduced.

### PART IV — BUILD INFRASTRUCTURE

### 11\. Build architecture

```text
build/
├── README.md
├── BUILD-CONTRACT.md
│
├── targets/
│   ├── targets.toml
│   ├── rust.toml
│   ├── gateway.toml
│   ├── flutter-web.toml
│   └── maintenance.toml
│
├── profiles/
│   ├── development.hcl
│   ├── testing.hcl
│   ├── release.hcl
│   ├── offline.hcl
│   └── constrained.hcl
│
├── arguments/
│   ├── build-arguments.schema.json
│   ├── required-arguments.toml
│   └── allowed-targets.toml
│
├── metadata/
│   ├── image-labels.toml
│   ├── build-metadata.schema.json
│   └── source-revision.toml
│
└── documentation/
    ├── BUILD_STAGES.md
    ├── TARGET_SELECTION.md
    └── BUILD_FAILURES.md
```

### 12\. Docker Buildx Bake

The proposed `docker-bake.hcl` shall provide a shared declaration of supported image builds.

It should coordinate:

* Dockerfile selection.

* Build contexts.

* Build arguments.

* Target platforms.

* Build cache bindings.

* Image labels.

* Image output destinations.

* Release metadata.

* Applicable attestations.

It must not become a competing CI system or deployment orchestrator.

XTASK and existing CI workflows should invoke this build definition rather than independently reproducing every Docker build command.

### 13\. Build stages

Source verification

Identify approved source revision and build inputs

Dependency preparation

Resolve and verify locked dependencies

Compilation

Compile the authoritative application

Artifact verification

Check expected binary or web output

Runtime assembly

Copy only necessary runtime artifacts

Image verification

Validate security and execution properties

Release packaging

Generate image digest, SBOM and provenance

A production image must not contain the complete source tree, build caches or development toolchain unless its explicit purpose requires them.

### 14\. Supported build targets

| Target                  | Existing status         | Design decision                     |
| ----------------------- | ----------------------- | ----------------------------------- |
| Engine                  | Existing                | Preserve                            |
| Worker                  | Existing                | Preserve                            |
| Sync server             | Existing                | Preserve                            |
| Gateway                 | Existing                | Preserve                            |
| Flutter web             | Existing                | Preserve                            |
| Store migration utility | Workspace member exists | Consider optional maintenance image |
| Local runtime           | Workspace member exists | Containerise only if justified      |
| Independent test runner | Proposed                | Development and verification only   |

The presence of a Rust workspace member does not automatically justify a production container.

### PART V — IMAGE ARCHITECTURE

### 15\. Image contracts

```text
images/
├── README.md
├── IMAGE-CATALOGUE.toml
│
├── engine/
│   ├── IMAGE-CONTRACT.md
│   ├── runtime-requirements.toml
│   ├── filesystem-contract.toml
│   └── health-contract.toml
│
├── worker/
│   ├── IMAGE-CONTRACT.md
│   ├── runtime-requirements.toml
│   ├── filesystem-contract.toml
│   └── health-contract.toml
│
├── sync/
│   ├── IMAGE-CONTRACT.md
│   ├── runtime-requirements.toml
│   └── health-contract.toml
│
├── gateway/
│   ├── IMAGE-CONTRACT.md
│   ├── runtime-requirements.toml
│   └── health-contract.toml
│
├── flutter-web/
│   ├── IMAGE-CONTRACT.md
│   ├── runtime-requirements.toml
│   └── health-contract.toml
│
└── maintenance/
    ├── IMAGE-CONTRACT.md
    └── migration-tool.toml
```

These directories contain image-specific contracts, not duplicate Dockerfiles.

### 16\. Engine image

The Engine image shall package the authoritative Rust API application.

It shall support:

* Financial and operational application endpoints.

* Applicable authentication and authorisation integrations.

* PostgreSQL deployment connectivity.

* Exact financial data handling through existing crates.

* Configurable resource budgets.

* Graceful shutdown.

* Health and readiness observation.

* Secure configuration injection.

* Structured diagnostics.

Adding Accounting, Assets, Insurance, Transport or another domain to the engine shall not require another container image.

### 17\. Worker image

The Worker image shall package the existing scheduling application.

Its responsibilities at the container level include:

* Running the authoritative worker executable.

* Delivering operating-system termination signals.

* Supporting graceful interruption.

* Exposing appropriate worker-health evidence.

* Supporting controlled restart.

* Preserving required persistent state through authoritative storage.

Docker must not implement another scheduler.

Increasing worker replicas must remain conditional on verified claim, idempotency, coordination and recovery guarantees.

### 18\. Sync image

The Sync image shall package the authoritative synchronisation server.

It must support secure device communication, applicable persistent storage, interruption recovery and independently configurable resource budgets.

Docker shall not resolve synchronisation conflicts or modify financial histories.

### 19\. Gateway image

The Gateway image shall package the existing Go gateway.

Its current non-root execution shall be preserved and strengthened.

The image must not introduce a separate route catalogue, authentication policy or financial calculation implementation.

The authoritative gateway configuration shall remain the source of truth.

### 20\. Flutter web image

The Flutter web image shall package the existing Flutter application as static web assets.

It shall support:

* Single-page application routing.

* Correct static asset content types.

* Appropriate browser caching.

* Configurable API connectivity.

* Security response headers.

* Non-root execution.

* Read-only static content.

* Resource-efficient serving.

* Controlled application updates.

It must not contain a Flutter SDK, Dart compiler or production financial backend.

### PART VI — BASE IMAGES AND TOOLCHAINS

### 21\. Base image governance

```text
base/
├── README.md
├── BASE-IMAGE-CONTRACT.md
├── base-images.lock.toml
│
├── builders/
│   ├── rust.toml
│   ├── go.toml
│   └── flutter.toml
│
├── runtimes/
│   ├── rust-runtime.toml
│   ├── gateway-runtime.toml
│   └── web-runtime.toml
│
├── verification/
│   ├── digest-requirements.toml
│   ├── signature-requirements.toml
│   └── compatibility-requirements.toml
│
└── updates/
    ├── UPDATE-PROCEDURE.md
    ├── SECURITY-PATCHING.md
    └── ROLLBACK.md
```

### 22\. Immutable image identities

The existing base images shall initially remain the compatibility baseline.

However, production builds shall use approved immutable references.

```dockerfile
FROM approved-builder@sha256:<verified-digest> AS build
```

The digest above is illustrative. No actual digest has been verified during this inspection.

Every approved base image record shall identify:

| Field                  | Purpose                       |
| ---------------------- | ----------------------------- |
| Registry               | Approved source               |
| Repository             | Base image identity           |
| Tag                    | Human-readable version        |
| Digest                 | Immutable content identity    |
| Architecture           | Supported target              |
| Licence                | Redistribution requirements   |
| Verification status    | Applicable integrity evidence |
| Approval revision      | Traceability                  |
| Compatibility evidence | Supported Vimbai execution    |

Pinning an image does not remove the need for security updates. It makes updates deliberate and reviewable.

### 23\. Toolchain governance

```text
toolchains/
├── README.md
├── TOOLCHAIN-CONTRACT.md
│
├── rust/
│   ├── toolchain-binding.toml
│   ├── cargo-configuration.toml
│   ├── target-support.toml
│   └── compatibility.md
│
├── go/
│   ├── toolchain-binding.toml
│   ├── module-resolution.toml
│   └── compatibility.md
│
├── flutter/
│   ├── sdk-binding.toml
│   ├── dart-binding.toml
│   ├── package-resolution.toml
│   └── compatibility.md
│
└── system/
    ├── build-dependencies.toml
    └── runtime-dependencies.toml
```

Toolchain bindings shall reference authoritative repository declarations.

Docker must not maintain competing Rust, Go or Flutter version requirements.

### 24\. Safe Rust boundary

Vimbai's authored Rust components shall continue to follow the safe Rust requirement.

However, Docker infrastructure necessarily includes Dockerfiles, OCI configuration, TOML, HCL and other infrastructure formats.

Existing Go, Flutter, operating-system and container-runtime dependencies are not themselves purely safe Rust.

The Docker design must preserve that distinction rather than falsely claiming that the complete container stack is implemented in safe Rust.

### PART VII — DEPENDENCIES AND BUILD CONTEXTS

### 25\. Dependency management

```text
dependencies/
├── README.md
├── DEPENDENCY-CONTRACT.md
│
├── rust/
│   ├── lockfile-binding.toml
│   ├── registry-policy.toml
│   ├── vendoring-policy.toml
│   └── native-dependencies.toml
│
├── go/
│   ├── module-binding.toml
│   ├── checksum-policy.toml
│   └── vendoring-policy.toml
│
├── flutter/
│   ├── lockfile-binding.toml
│   ├── package-source-policy.toml
│   └── offline-package-policy.toml
│
└── operating-system/
    ├── package-policy.toml
    ├── repository-policy.toml
    └── runtime-package-policy.toml
```

### 26\. Dependency authority

| Dependency family         | Authoritative source                           |
| ------------------------- | ---------------------------------------------- |
| Rust packages             | Existing Cargo manifests and Cargo.lock        |
| Go modules                | Existing go.mod and go.sum                     |
| Flutter packages          | Existing pubspec.yaml and pubspec.lock         |
| Container bases           | Approved immutable image references            |
| Operating-system packages | Approved package repositories and build inputs |
| Gateway routes            | Existing service catalogue                     |

Docker shall not create another dependency lockfile for application packages.

### 27\. Build contexts

```text
contexts/
├── README.md
├── BUILD-CONTEXT-CONTRACT.md
│
├── rust/
│   ├── required-paths.toml
│   ├── external-path-dependencies.toml
│   └── excluded-paths.toml
│
├── gateway/
│   ├── required-paths.toml
│   └── excluded-paths.toml
│
├── flutter-web/
│   ├── required-paths.toml
│   └── excluded-paths.toml
│
└── verification/
    ├── context-completeness.md
    └── sensitive-file-exclusion.md
```

The existing build contexts must initially remain compatible.

| Image family | Required context |
| ------------ | ---------------- |
| Rust         | Repository root  |
| Gateway      | gateway/go/      |
| Flutter web  | apps/flutter/    |

The Rust build must continue to include the gateway service catalogue at its expected path.

### 28\. Build-context protection

The existing `.dockerignore` shall be expanded through coordinated repository changes.

Sensitive and unnecessary content should be excluded, including applicable:

* Environment secret files.

* Private keys.

* Credential stores.

* Production database files.

* Financial backups.

* Local Book exports.

* Build artifacts.

* Developer caches.

* Unnecessary logs.

* Temporary files.

* Unrelated repository contents.

Dockerfile-specific ignore files should be considered where the existing build context requires different exclusions.

Tests must verify that exclusions do not accidentally remove required build inputs.

### PART VIII — RUNTIME INFRASTRUCTURE

### 29\. Runtime structure

```text
runtime/
├── README.md
├── RUNTIME-IMAGE-CONTRACT.md
│
├── identity/
│   ├── runtime-user.toml
│   ├── runtime-group.toml
│   └── ownership-policy.toml
│
├── filesystem/
│   ├── root-filesystem.toml
│   ├── writable-paths.toml
│   ├── temporary-storage.toml
│   └── persistent-paths.toml
│
├── environment/
│   ├── environment-contract.schema.json
│   ├── required-configuration.toml
│   └── prohibited-defaults.toml
│
├── certificates/
│   ├── trust-store-policy.toml
│   └── custom-authority-binding.md
│
├── processes/
│   ├── process-model.md
│   ├── signal-handling.md
│   └── child-process-policy.md
│
└── diagnostics/
    ├── diagnostic-policy.toml
    └── failure-output.md
```

### 30\. Runtime identity

All application images should execute using non-root users.

The design shall support:

* Stable runtime user and group identities.

* Appropriate filesystem ownership.

* Rootless container execution where supported.

* User namespace remapping.

* Compatibility with orchestrator-assigned user identities.

* No privilege escalation during normal execution.

The existing Gateway image already establishes a useful non-root baseline.

The Rust and Flutter web images require additional hardening.

### 31\. Filesystem model

| Content                     | Required treatment                    |
| --------------------------- | ------------------------------------- |
| Application executable      | Read-only                             |
| Static web assets           | Read-only                             |
| Default configuration       | Read-only                             |
| Secrets                     | Injected externally                   |
| Temporary files             | Explicit writable location            |
| Persistent application data | Authoritative external storage        |
| Build toolchains            | Excluded from production runtime      |
| Financial backups           | Managed externally                    |
| Diagnostic output           | Structured and appropriately redacted |

The writable container layer must not become the sole authoritative location of persistent financial data.

### 32\. Entrypoints

```text
entrypoints/
├── README.md
├── ENTRYPOINT-CONTRACT.md
├── engine.md
├── worker.md
├── sync.md
├── gateway.md
├── flutter-web.md
└── maintenance.md
```

The existing direct executable entrypoints should remain preferred.

```dockerfile
ENTRYPOINT ["/usr/local/bin/app"]
```

Additional wrapper programs shall only be introduced when necessary.

They must not silently perform database migrations, create privileged users, generate insecure credentials or alter financial records during container startup.

### PART IX — HEALTH AND LIFECYCLE

### 33\. Health architecture

```text
health/
├── README.md
├── HEALTH-CONTRACT.md
│
├── liveness/
│   ├── engine.toml
│   ├── gateway.toml
│   ├── sync.toml
│   └── flutter-web.toml
│
├── readiness/
│   ├── engine.toml
│   ├── gateway.toml
│   ├── sync.toml
│   └── flutter-web.toml
│
├── startup/
│   ├── engine.toml
│   ├── gateway.toml
│   └── sync.toml
│
├── worker/
│   ├── heartbeat-contract.md
│   ├── progress-contract.md
│   └── failure-contract.md
│
└── verification/
    ├── false-positive-health.md
    └── dependency-failure.md
```

### 34\. Distinguishing health guarantees

| Health condition   | Meaning                                           |
| ------------------ | ------------------------------------------------- |
| Liveness           | Application process is functioning                |
| Readiness          | Application can safely accept applicable work     |
| Startup            | Initialisation has completed                      |
| Dependency health  | Required external dependencies are available      |
| Worker progress    | Background execution is progressing appropriately |
| Degraded operation | Some capabilities are unavailable                 |
| Recovery           | Application is restoring operational state        |

The existing `/health` endpoint must not automatically be interpreted as proof that financial operations are available.

Readiness must reflect the application's authoritative capability and dependency requirements.

### 35\. Lifecycle structure

```text
lifecycle/
├── README.md
├── LIFECYCLE-CONTRACT.md
│
├── startup/
│   ├── configuration-validation.md
│   ├── dependency-readiness.md
│   └── startup-failure.md
│
├── shutdown/
│   ├── signal-delivery.md
│   ├── graceful-shutdown.md
│   ├── in-flight-operations.md
│   └── shutdown-time-budget.md
│
├── restart/
│   ├── interrupted-execution.md
│   ├── restart-safety.md
│   └── recovery-binding.md
│
└── replacement/
    ├── image-upgrade.md
    ├── version-compatibility.md
    └── rollback.md
```

### 36\. Financial transaction interruption

Container receives termination signal

Application and Runtime

Stop accepting applicable new work and coordinate in-flight operations

Committed

Preserve durable financial effects

Interrupted or uncertain

Recover through authoritative operation identity

Safe termination or recovery

Docker shall deliver lifecycle signals correctly.

Ledger Core, Application, Runtime and Database shall determine the actual financial recovery behaviour.

### PART X — CONTAINER SECURITY

### 37\. Security structure

```text
security/
├── README.md
├── IMAGE-SECURITY-CONTRACT.md
│
├── hardening/
│   ├── non-root.toml
│   ├── capabilities.toml
│   ├── no-new-privileges.toml
│   ├── read-only-filesystem.toml
│   └── privileged-execution-policy.toml
│
├── sandbox/
│   ├── seccomp/
│   │   ├── README.md
│   │   └── approved-profile.json
│   ├── apparmor/
│   │   └── README.md
│   └── selinux/
│       └── README.md
│
├── secrets/
│   ├── build-secret-policy.toml
│   ├── runtime-secret-policy.toml
│   ├── credential-redaction.toml
│   └── secret-exclusion-policy.toml
│
├── supply_chain/
│   ├── trusted-sources.toml
│   ├── dependency-integrity.toml
│   └── artifact-verification.toml
│
├── vulnerability_management/
│   ├── scanning-policy.toml
│   ├── exception-policy.toml
│   └── remediation-policy.toml
│
└── verification/
    ├── hardening-verification.md
    ├── secret-leakage-verification.md
    └── privilege-verification.md
```

These are container-specific implementations of the central infrastructure security policy.

They must not become a second security authority.

### 38\. Container hardening requirements

| Control              | Required production behaviour                  |
| -------------------- | ---------------------------------------------- |
| Privileged mode      | Prohibited for ordinary application containers |
| Root execution       | Prohibited unless explicitly justified         |
| Linux capabilities   | Drop unnecessary capabilities                  |
| Privilege escalation | Prevent                                        |
| Host filesystem      | No unrestricted mounts                         |
| Docker socket        | No ordinary application access                 |
| Root filesystem      | Read-only where compatible                     |
| Secrets              | Never embedded in image layers                 |
| Build credentials    | Temporary secret mounts                        |
| Runtime credentials  | External injection                             |
| Network access       | Least privilege                                |
| Device access        | Explicitly authorised only                     |
| Debugging tools      | Excluded unless justified                      |

Dockerfiles cannot enforce every runtime security control themselves. Compose, Kubernetes or the applicable container runtime must enforce the corresponding execution requirements.

### 39\. Secret management

Docker shall never embed:

* Production JWT signing secrets.

* PostgreSQL credentials.

* Encryption keys.

* Organisation credentials.

* User credentials.

* Registry access tokens.

* Private signing keys.

* Financial institution credentials.

* Production API tokens.

Secrets shall not be passed through ordinary build arguments when doing so risks exposing them in image metadata, history or cache.

Production deployment must refuse missing required credentials rather than silently substituting development defaults.

### 40\. Supply-chain security

Approved source revision

Verified repository identity

Approved dependencies

Locked and validated inputs

Trusted build environment

Controlled build execution

Container image

Immutable image digest

SBOM and provenance

Traceable composition and build evidence

Signature verification

Approved publisher identity

Deployment admission

Only approved release artifacts

An image signature establishes evidence of publisher identity and integrity under the applicable trust policy.

It does not independently establish that the application is financially correct or free from vulnerabilities.

### PART XI — ISOLATION AND RESOURCE GOVERNANCE

### 41\. Isolation structure

```text
isolation/
├── README.md
├── CONTAINER-ISOLATION-CONTRACT.md
├── process-isolation.md
├── filesystem-isolation.md
├── user-namespace-isolation.md
├── network-isolation.md
├── resource-isolation.md
├── installation-isolation.md
└── shared-kernel-limitations.md
```

### 42\. Isolation boundaries

Vimbai shall distinguish:

| Isolation level | Authoritative mechanism                            |
| --------------- | -------------------------------------------------- |
| User            | Identity and Security                              |
| Book            | Tenancy and application enforcement                |
| Organisation    | Tenancy, Security and storage scoping              |
| Process         | Operating system and container runtime             |
| Container       | Namespaces and applicable sandbox controls         |
| Installation    | Independent deployment infrastructure              |
| Host            | Operating system or virtualisation                 |
| Federation      | Independent administrative and financial authority |

Container isolation is not a substitute for organisation or Book isolation.

Containers sharing a host kernel also do not provide the same isolation boundary as independent virtual machines or physical hosts.

### 43\. Resource structure

```text
resources/
├── README.md
├── RESOURCE-CONTRACT.md
│
├── cpu/
│   ├── cpu-budget.md
│   ├── cpu-affinity.md
│   └── parallelism-binding.md
│
├── memory/
│   ├── memory-budget.md
│   ├── memory-pressure.md
│   └── exhaustion-behaviour.md
│
├── storage/
│   ├── writable-layer-budget.md
│   ├── temporary-storage-budget.md
│   └── storage-exhaustion.md
│
├── network/
│   ├── connection-budget.md
│   └── bandwidth-budget.md
│
└── profiles/
    ├── constrained.toml
    ├── development.toml
    ├── self-hosted.toml
    └── scalable.toml
```

### 44\. Configurable resource management

Vimbai must not establish arbitrary permanent business limits through its Docker images.

However, every deployment requires operational resource budgets.

These shall be configurable according to:

* Available processors.

* Available memory.

* Storage capacity.

* Network capacity.

* Workload requirements.

* Supported application concurrency.

* Deployment architecture.

A container memory limit is an infrastructure protection mechanism, not a maximum number of transactions or customers that Vimbai can support.

### 45\. Illustrative deployment resource planner

The following planner demonstrates how an operator could estimate application-container resource allocations.

These are adjustable planning assumptions, not measured Vimbai resource requirements.

### Container memory allocation planner

Engine per replica (MiB)

Engine replicas

Gateway (MiB)

Worker (MiB)

Sync (MiB)

Web (MiB)

Additional headroom

25%

Application allocation

### 1.19 GiB

Engine

Gateway

Worker

Sync

Web

Application allocation including selected headroom

### 1.48 GiB

Excludes PostgreSQL, host operating system, container runtime, monitoring, build tools and other infrastructure.

Actual minimum requirements shall be established through measured resource verification.

### PART XII — NETWORKING AND STORAGE

### 46\. Networking structure

```text
networking/
├── README.md
├── NETWORK-IMAGE-CONTRACT.md
│
├── interfaces/
│   ├── engine.toml
│   ├── gateway.toml
│   ├── sync.toml
│   ├── worker.toml
│   └── flutter-web.toml
│
├── connectivity/
│   ├── database-connectivity.md
│   ├── gateway-connectivity.md
│   ├── device-connectivity.md
│   └── telemetry-connectivity.md
│
├── transport_security/
│   ├── tls-binding.md
│   ├── trust-store.md
│   └── certificate-rotation.md
│
└── verification/
    ├── exposed-ports.md
    └── unexpected-listeners.md
```

### 47\. Network architecture

Users and devices

Flutter web

Optional web frontend

Gateway

Existing port 8081

Engine

Port 8099

Sync

Port 8099

Worker

No public port

Authoritative PostgreSQL deployment

Persistent financial and operational data

Target logical architecture. Compose database configuration still requires reconciliation.

Docker shall describe supported interfaces.

Compose and Kubernetes shall establish actual network topology, service discovery, ingress, egress and network policies.

### 48\. Storage structure

```text
storage/
├── README.md
├── STORAGE-IMAGE-CONTRACT.md
│
├── persistent/
│   ├── persistent-paths.toml
│   ├── ownership-requirements.toml
│   └── mount-requirements.toml
│
├── ephemeral/
│   ├── temporary-paths.toml
│   └── cleanup-policy.toml
│
├── database/
│   ├── postgresql-binding.md
│   ├── sqlite-binding.md
│   └── legacy-migration-binding.md
│
└── verification/
    ├── container-replacement.md
    ├── persistent-state-survival.md
    └── writable-layer-independence.md
```

### 49\. Database boundaries

Docker must remain neutral regarding database transaction implementation.

The target deployment architecture shall respect:

| Backend        | Role                                                            |
| -------------- | --------------------------------------------------------------- |
| PostgreSQL     | Authoritative supported server deployment                       |
| SQLite         | Supported embedded and local execution                          |
| Memory backend | Applicable test execution                                       |
| Neo4j          | Legacy compatibility or migration, subject to repository policy |

The current Compose Neo4j configuration must be reconciled separately.

Docker must not implement database replication, journal storage, transaction isolation or financial backup semantics.

### PART XIII — MULTI-ARCHITECTURE SUPPORT

### 50\. Platform structure

```text
platforms/
├── README.md
├── PLATFORM-CONTRACT.md
├── supported-platforms.toml
│
├── linux/
│   ├── amd64.toml
│   ├── arm64.toml
│   └── compatibility.toml
│
├── experimental/
│   ├── README.md
│   └── platform-admission.toml
│
├── cross_compilation/
│   ├── rust.md
│   ├── go.md
│   ├── flutter.md
│   └── native-dependencies.md
│
└── verification/
    ├── native-execution.md
    ├── emulated-execution.md
    └── architecture-parity.md
```

### 51\. Target platform support

| Platform                       | Proposed status                         |
| ------------------------------ | --------------------------------------- |
| Linux AMD64                    | Primary target                          |
| Linux ARM64                    | Primary target, subject to verification |
| Linux ARM variants             | Conditional                             |
| RISC-V Linux                   | Future evaluation                       |
| Other OCI-compatible platforms | Conditional                             |

The Docker infrastructure should not unnecessarily restrict Vimbai to one processor architecture.

However, platform support must be established by actual dependency compatibility, successful builds and execution tests.

Building an ARM64 image does not prove that every financial and operational workload functions correctly on ARM64.

### 52\. Multi-platform image manifests

A release may contain an OCI image index referencing architecture-specific images.

Vimbai release image index

One logical release identity

AMD64

Verified platform image

ARM64

Verified platform image

Each platform image has its own immutable digest and verification evidence.

Unsupported architectures must not be advertised as verified.

### PART XIV — REPRODUCIBILITY AND CACHING

### 53\. Reproducibility structure

```text
reproducibility/
├── README.md
├── REPRODUCIBILITY-CONTRACT.md
│
├── inputs/
│   ├── source-revision.md
│   ├── dependency-locks.md
│   ├── base-image-digests.md
│   └── toolchain-identity.md
│
├── environment/
│   ├── build-environment.md
│   ├── timestamp-policy.md
│   ├── locale-policy.md
│   └── architecture-policy.md
│
├── outputs/
│   ├── binary-identity.md
│   ├── static-asset-identity.md
│   └── image-identity.md
│
└── verification/
    ├── repeated-build.md
    ├── independent-build.md
    └── reproducibility-difference.md
```

### 54\. Reproducibility levels

| Level                       | Guarantee                                               |
| --------------------------- | ------------------------------------------------------- |
| Input reproducibility       | Same approved source and dependencies                   |
| Environment reproducibility | Same applicable toolchain and build environment         |
| Binary reproducibility      | Equivalent or identical executable output, as specified |
| Image reproducibility       | Identical image content under controlled conditions     |
| Behavioural reproducibility | Equivalent supported application behaviour              |

The design shall distinguish these levels.

Using `cargo build --locked` establishes an important dependency constraint, but it does not independently establish bit-for-bit reproducible images.

### 55\. Caching structure

```text
caching/
├── README.md
├── CACHE-CONTRACT.md
│
├── rust/
│   ├── cargo-registry-cache.toml
│   ├── cargo-git-cache.toml
│   └── compilation-cache.toml
│
├── go/
│   ├── module-cache.toml
│   └── compilation-cache.toml
│
├── flutter/
│   ├── package-cache.toml
│   └── sdk-cache.toml
│
├── images/
│   ├── layer-cache.toml
│   └── remote-cache.toml
│
└── verification/
    ├── cache-invalidation.md
    ├── cache-integrity.md
    └── clean-build-equivalence.md
```

### 56\. Build efficiency

The existing Rust build can be improved through appropriately scoped BuildKit cache mounts and dependency preparation.

The expanded design should avoid downloading and recompiling unchanged dependencies unnecessarily.

Cache identity must account for relevant:

* Toolchain versions.

* Target architecture.

* Dependency lockfiles.

* Build profiles.

* Compilation features.

* Native dependency requirements.

* Source changes.

Build caches must remain disposable.

A corrupted or missing cache must not make the application impossible to rebuild from approved inputs.

### PART XV — OFFLINE AND SOVEREIGN INFRASTRUCTURE

### 57\. Offline structure

```text
offline/
├── README.md
├── OFFLINE-IMAGE-CONTRACT.md
│
├── build/
│   ├── offline-build.md
│   ├── vendored-dependencies.md
│   ├── local-base-images.md
│   └── network-disabled-verification.md
│
├── installation/
│   ├── air-gapped-installation.md
│   ├── local-image-loading.md
│   ├── local-registry.md
│   └── installation-verification.md
│
├── updates/
│   ├── offline-update.md
│   ├── update-verification.md
│   └── rollback.md
│
└── recovery/
    ├── interrupted-import.md
    ├── corrupted-bundle.md
    └── missing-dependency.md
```

### 58\. Offline build requirements

An offline build shall be possible when all approved build prerequisites have been obtained beforehand.

This includes applicable:

* Base images.

* Rust dependencies.

* Go modules.

* Flutter packages.

* Toolchains.

* Operating-system packages.

* Native build dependencies.

* Verification metadata.

Offline building must not silently fall back to internet access.

### 59\. Offline execution

Vimbai containers should be capable of running without requiring continuous connectivity to an external container registry.

Where an application capability genuinely requires an external service, the authoritative application must classify that dependency correctly.

A self-hosted Vimbai installation should not become unusable merely because an external image registry is unavailable.

### 60\. Sovereign deployment

The Docker infrastructure shall support independently operated installations without imposing a mandatory central container registry or hosted control plane.

Organisations should be able to:

* Retain approved image copies.

* Operate private registries.

* Verify image authenticity locally.

* Install approved releases offline.

* Retain historical deployment artifacts.

* Control their own upgrade schedules.

* Operate without external registry availability.

This supports Vimbai's broader privacy-first, offline-first and sovereign infrastructure objectives.

### PART XVI — IMAGE DISTRIBUTION

### 61\. Distribution structure

```text
distribution/
├── README.md
├── DISTRIBUTION-CONTRACT.md
│
├── oci/
│   ├── image-layout.md
│   ├── image-index.md
│   └── artifact-binding.md
│
├── archives/
│   ├── archive-format.md
│   ├── archive-manifest.schema.json
│   ├── archive-verification.md
│   └── archive-import.md
│
├── transfer/
│   ├── resumable-transfer.md
│   ├── chunk-verification.md
│   └── interrupted-transfer.md
│
├── bundles/
│   ├── release-bundle.md
│   ├── platform-selection.md
│   ├── bundle-manifest.schema.json
│   └── bundle-verification.md
│
└── verification/
    ├── digest-verification.md
    ├── signature-verification.md
    └── completeness-verification.md
```

### 62\. Portable release bundle

A proposed portable distribution artifact could have the following structure:

```text
vimbai-container-release/
├── release-manifest.json
├── SHA256SUMS
├── signatures/
├── provenance/
├── sbom/
│
├── images/
│   ├── engine/
│   ├── gateway/
│   ├── worker/
│   ├── sync/
│   └── flutter-web/
│
├── compatibility/
├── installation/
├── licences/
└── README.md
```

Images should use standard OCI layouts or another explicitly supported container archive format.

Vimbai should not invent a proprietary container image format.

The bundle shall contain no production financial data, organisation secrets or user credentials.

### 63\. Distribution verification

Before importing a release bundle, the operator shall be able to establish:

| Verification  | Required evidence                        |
| ------------- | ---------------------------------------- |
| Completeness  | All required artifacts present           |
| Integrity     | Digests match                            |
| Authenticity  | Applicable publisher signatures verified |
| Compatibility | Supported architecture and runtime       |
| Version       | Release identity established             |
| Dependencies  | Required image set available             |
| Security      | Applicable release verification status   |

Offline verification cannot establish whether a newly published vulnerability or revocation exists unless the corresponding updated evidence is also available locally.

### PART XVII — REGISTRY AND RELEASE MANAGEMENT

### 64\. Registry structure

```text
registry/
├── README.md
├── REGISTRY-CONTRACT.md
│
├── configuration/
│   ├── registry-sources.toml
│   ├── repository-mapping.toml
│   └── mirror-policy.toml
│
├── authentication/
│   ├── credential-binding.md
│   └── least-privilege.md
│
├── publishing/
│   ├── image-publishing.md
│   ├── manifest-publishing.md
│   └── artifact-publishing.md
│
├── mirroring/
│   ├── private-registry.md
│   ├── sovereign-registry.md
│   └── offline-mirror.md
│
└── retention/
    ├── retention-policy.md
    └── historical-release-preservation.md
```

### 65\. Registry independence

Vimbai shall not require a specific commercial registry to function.

The image catalogue should support configurable registry locations.

Image references shall preserve authoritative release identities across approved mirrors.

Registry credentials must remain external to the image and source repository.

### 66\. Release structure

```text
release/
├── README.md
├── RELEASE-IMAGE-CONTRACT.md
│
├── manifests/
│   ├── release-manifest.schema.json
│   └── image-set.schema.json
│
├── channels/
│   ├── development.toml
│   ├── testing.toml
│   ├── staging.toml
│   └── stable.toml
│
├── compatibility/
│   ├── release-compatibility.md
│   └── mixed-version-policy.md
│
├── promotion/
│   ├── verification-gates.md
│   └── immutable-promotion.md
│
└── rollback/
    ├── image-rollback.md
    └── database-compatibility.md
```

### 67\. Build once, promote verified artifacts

Build

Create immutable application images

Verify

Execute required security and application tests

Development

Exercise approved artifacts

Staging

Validate deployment compatibility

Production

Promote the same verified image digests

Where environments require different configuration, that configuration should be injected externally.

A production release should not be rebuilt from different source merely to change its deployment environment.

### PART XVIII — PROVENANCE, SBOM AND SIGNING

### 68\. Provenance structure

```text
provenance/
├── README.md
├── PROVENANCE-CONTRACT.md
├── provenance.schema.json
├── source-identity.md
├── build-environment.md
├── dependency-identity.md
├── artifact-identity.md
├── attestation-policy.md
└── verification.md
```

Each release image shall be attributable to its source revision, approved build environment, dependency inputs and resulting immutable image digest.

### 69\. Software bill of materials

```text
sbom/
├── README.md
├── SBOM-CONTRACT.md
│
├── formats/
│   ├── spdx.md
│   └── cyclonedx.md
│
├── components/
│   ├── rust-dependencies.md
│   ├── go-dependencies.md
│   ├── flutter-dependencies.md
│   ├── operating-system-packages.md
│   └── native-libraries.md
│
└── verification/
    ├── completeness.md
    ├── licence-review.md
    └── vulnerability-binding.md
```

The SBOM shall describe the actual released image.

It should distinguish dependencies included in the runtime artifact from build-only dependencies.

### 70\. Signing structure

```text
signing/
├── README.md
├── IMAGE-SIGNING-CONTRACT.md
│
├── trust/
│   ├── publisher-identity.md
│   ├── trusted-keys.md
│   └── trust-root-rotation.md
│
├── signatures/
│   ├── image-signature.md
│   ├── manifest-signature.md
│   └── bundle-signature.md
│
└── verification/
    ├── online-verification.md
    ├── offline-verification.md
    ├── revoked-identity.md
    └── invalid-signature.md
```

The Docker infrastructure shall use approved cryptographic tooling rather than implementing its own signature algorithms.

Private signing keys shall never be stored inside released application images.

### PART XIX — COMPATIBILITY AND MIGRATION

### 71\. Compatibility structure

```text
compatibility/
├── README.md
├── COMPATIBILITY-CONTRACT.md
│
├── container_runtimes/
│   ├── docker.md
│   ├── podman.md
│   ├── containerd.md
│   └── cri-o.md
│
├── operating_systems/
│   ├── linux.md
│   └── desktop-virtualisation.md
│
├── architectures/
│   ├── amd64.md
│   └── arm64.md
│
├── applications/
│   ├── engine.md
│   ├── gateway.md
│   ├── worker.md
│   ├── sync.md
│   └── flutter-web.md
│
└── versions/
    ├── image-versioning.md
    ├── backward-compatibility.md
    └── mixed-version-deployment.md
```

OCI-compatible portability should be a design objective.

Support for specific container runtimes shall only be claimed after verification.

Docker infrastructure should not make Vimbai permanently dependent on one container engine vendor.

### 72\. Migration structure

```text
migration/
├── README.md
├── MIGRATION-CONTRACT.md
│
├── existing_images/
│   ├── rust-image.md
│   ├── gateway-image.md
│   └── flutter-web-image.md
│
├── configuration/
│   ├── legacy-environment.md
│   ├── secure-configuration.md
│   └── database-configuration.md
│
├── registries/
│   ├── legacy-image-names.md
│   └── immutable-image-references.md
│
└── deployment/
    ├── upgrade.md
    ├── compatibility-verification.md
    └── rollback.md
```

### 73\. Database migration boundaries

The existing `apps/store-move` workspace member may justify a separately approved maintenance image.

Such an image must:

* Execute the authoritative migration utility.

* Require explicit operator invocation.

* Use appropriately restricted credentials.

* Preserve migration evidence.

* Refuse unsupported source or destination configurations.

* Support reconciliation through the owning migration implementation.

Docker must not contain its own Neo4j-to-PostgreSQL conversion algorithm.

### 74\. Image rollback

Rolling back an image does not necessarily roll back the database schema.

An older image must not be started against a newer incompatible database merely because its container digest is available.

Rollback requires compatibility verification involving the authoritative Database and application contracts.

### PART XX — EXPANSION OF THE THREE EXISTING DOCKERFILES

### 75\. Expanded `Dockerfile.rust` design

The existing shared Dockerfile should remain the single authoritative build definition for the Engine, Worker and Sync binaries.

Its proposed logical stages are:

```text
Dockerfile.rust
├── Approved builder base
├── Build argument validation
├── Toolchain verification
├── Required source preparation
├── Locked dependency preparation
├── Architecture-aware compilation
├── Artifact verification
├── Runtime base preparation
├── Runtime identity configuration
├── Runtime dependency installation
├── Application binary installation
├── Image metadata
└── Direct executable entrypoint
```

### Required improvements

Preserve `PACKAGE` and `BIN` compatibility while restricting approved combinations.

Retain the existing `--locked` compilation requirement.

Preserve the external gateway catalogue dependency.

Introduce immutable base references, appropriate dependency caches, non-root execution and explicit runtime filesystem requirements.

The HTTP health probe should become target-appropriate rather than automatically applying to every Rust binary.

### 76\. Expanded `Dockerfile.gateway` design

```text
Dockerfile.gateway
├── Approved Go builder
├── Locked module preparation
├── Source preparation
├── Architecture-aware compilation
├── Binary verification
├── Approved runtime base
├── Non-root identity
├── Certificate preparation
├── Authoritative gateway configuration
├── Binary installation
├── Health contract
└── Direct executable entrypoint
```

The existing Go gateway architecture shall remain unchanged.

Dependency preparation should enforce applicable module checksums and readonly module resolution.

The gateway configuration shall be included from its authoritative source.

### 77\. Expanded `Dockerfile.flutter-web` design

```text
Dockerfile.flutter-web
├── Approved Flutter SDK image
├── Locked package preparation
├── Application source preparation
├── Release web compilation
├── Static asset verification
├── Approved web runtime
├── Non-root execution configuration
├── Static asset installation
├── Web server configuration
├── Browser security headers
├── Health contract
└── Web server execution
```

The inline Nginx configuration should be replaced with reviewable configuration files.

Because the existing Flutter build context is `apps/flutter/`, the location of those configuration files must be coordinated with the build context. They cannot simply be copied from an inaccessible directory.

### 78\. Web runtime configuration

```text
configuration/
├── README.md
├── CONFIGURATION-CONTRACT.md
│
├── nginx/
│   ├── nginx.conf
│   ├── server.conf
│   ├── security-headers.conf
│   ├── static-cache.conf
│   ├── spa-routing.conf
│   └── health.conf
│
├── environment/
│   ├── image-environment.schema.json
│   ├── engine.toml
│   ├── gateway.toml
│   ├── worker.toml
│   ├── sync.toml
│   └── flutter-web.toml
│
└── validation/
    ├── configuration-validation.md
    └── secret-exclusion.md
```

The final physical location of Nginx configuration shall be determined through build-context reconciliation.

No duplicate copy of the gateway route catalogue shall be maintained here.

### PART XXI — INDEPENDENT IMAGE VERIFICATION

### 79\. Verification structure

```text
verification/
├── README.md
├── VERIFICATION-CONTRACT.md
│
├── static/
│   ├── dockerfile-validation.md
│   ├── build-context-validation.md
│   ├── base-image-validation.md
│   └── dependency-validation.md
│
├── images/
│   ├── image-metadata.md
│   ├── runtime-user.md
│   ├── filesystem.md
│   ├── exposed-ports.md
│   └── image-contents.md
│
├── security/
│   ├── vulnerability-scanning.md
│   ├── secret-scanning.md
│   ├── privilege-verification.md
│   └── signature-verification.md
│
├── execution/
│   ├── startup.md
│   ├── shutdown.md
│   ├── restart.md
│   ├── health.md
│   └── resource-limits.md
│
└── evidence/
    ├── image-verification.schema.json
    ├── platform-verification.schema.json
    └── release-evidence.schema.json
```

### 80\. Tests structure

```text
tests/
├── README.md
├── TEST-CONTRACT.md
│
├── build/
│   ├── rust-build.md
│   ├── gateway-build.md
│   ├── flutter-build.md
│   ├── invalid-target.md
│   └── locked-dependencies.md
│
├── runtime/
│   ├── non-root.md
│   ├── read-only-filesystem.md
│   ├── required-writable-paths.md
│   ├── signal-handling.md
│   └── graceful-shutdown.md
│
├── health/
│   ├── engine-health.md
│   ├── worker-health.md
│   ├── gateway-health.md
│   ├── sync-health.md
│   └── web-health.md
│
├── security/
│   ├── embedded-secret-refusal.md
│   ├── unexpected-capabilities.md
│   ├── prohibited-privileges.md
│   └── untrusted-image.md
│
├── platforms/
│   ├── amd64-execution.md
│   └── arm64-execution.md
│
├── offline/
│   ├── offline-build.md
│   ├── offline-installation.md
│   └── offline-execution.md
│
└── resilience/
    ├── container-replacement.md
    ├── abrupt-termination.md
    ├── interrupted-startup.md
    └── persistent-state-survival.md
```

These files specify container-specific verification scenarios.

Executable verification should be integrated with XTASK and the existing independent test infrastructure where appropriate.

Financial invariant tests must remain under their authoritative test suites rather than being reimplemented here.

### 81\. Financial verification binding

Docker verification shall invoke applicable independent system tests against packaged applications.

| Guarantee      | Docker-specific verification                                                    |
| -------------- | ------------------------------------------------------------------------------- |
| Atomicity      | Container interruption does not invalidate authoritative transaction guarantees |
| Consistency    | Packaged application preserves financial invariants                             |
| Isolation      | Deployment configuration does not undermine scope enforcement                   |
| Durability     | Container replacement preserves committed external state                        |
| Immutability   | Image lifecycle does not rewrite financial history                              |
| Determinism    | Supported builds preserve applicable financial behaviour                        |
| Idempotency    | Restart does not cause duplicate financial effects                              |
| Traceability   | Deployment identity remains attributable                                        |
| Recoverability | Interrupted execution can be safely recovered                                   |

Docker shall provide the environment and interruption mechanisms.

Ledger Core and independent financial verification suites shall establish the financial assertions.

### PART XXII — PERFORMANCE AND EFFICIENCY

### 82\. Benchmarks structure

```text
benchmarks/
├── README.md
├── BENCHMARK-CONTRACT.md
│
├── build/
│   ├── cold-build.md
│   ├── warm-build.md
│   ├── incremental-build.md
│   └── multi-platform-build.md
│
├── images/
│   ├── compressed-size.md
│   ├── uncompressed-size.md
│   ├── layer-reuse.md
│   └── transfer-size.md
│
├── runtime/
│   ├── startup-time.md
│   ├── idle-memory.md
│   ├── peak-memory.md
│   ├── cpu-overhead.md
│   └── shutdown-time.md
│
└── constrained/
    ├── low-memory-build.md
    ├── low-bandwidth-distribution.md
    └── limited-storage-execution.md
```

### 83\. Measurement requirements

| Metric           | Required evidence                       |
| ---------------- | --------------------------------------- |
| Build duration   | Measured cold and warm builds           |
| Image size       | Actual compressed and uncompressed size |
| Transfer size    | Actual required image transfer          |
| Startup time     | Measured application startup            |
| Memory           | Idle and workload-dependent consumption |
| CPU              | Measured processing overhead            |
| Cache efficiency | Reused versus rebuilt layers            |
| Storage          | Image and writable-layer consumption    |
| Recovery         | Measured restart and recovery behaviour |

No image-size, throughput or minimum hardware claim shall be made without measured evidence.

### 84\. Resource-constrained development

The Docker infrastructure should support developers and operators with limited hardware, bandwidth and electricity.

Appropriate mechanisms include:

* Reusable build caches.

* Prebuilt verified images.

* Optional Flutter web builds.

* Selective application image builds.

* Resumable artifact transfers.

* Offline dependency caches.

* Architecture-specific image downloads.

* Avoidance of unnecessary development toolchains in runtime images.

The existing Compose web profile already demonstrates an appropriate principle: building the Flutter web application is optional rather than an unavoidable cost of starting the engine.

### PART XXIII — SPECIFICATIONS AND CONTRACTS

### 85\. Machine-readable specifications

```text
specifications/
├── images/
│   ├── image-descriptor.schema.json
│   ├── image-catalogue.schema.json
│   └── image-compatibility.schema.json
│
├── build/
│   ├── build-target.schema.json
│   ├── build-input.schema.json
│   └── build-result.schema.json
│
├── runtime/
│   ├── runtime-requirements.schema.json
│   ├── environment.schema.json
│   ├── filesystem.schema.json
│   └── health.schema.json
│
├── security/
│   ├── image-security.schema.json
│   └── security-exception.schema.json
│
├── distribution/
│   ├── bundle-manifest.schema.json
│   └── platform-manifest.schema.json
│
└── evidence/
    ├── provenance.schema.json
    ├── verification-result.schema.json
    └── release-evidence.schema.json
```

### 86\. Normative contracts

```text
contracts/
├── DOCKER-BOUNDARY-CONTRACT.md
├── BUILD-CONTRACT.md
├── BUILD-CONTEXT-CONTRACT.md
├── BASE-IMAGE-CONTRACT.md
├── TOOLCHAIN-CONTRACT.md
├── DEPENDENCY-CONTRACT.md
├── IMAGE-CONTRACT.md
├── RUNTIME-IMAGE-CONTRACT.md
├── ENTRYPOINT-CONTRACT.md
├── HEALTH-CONTRACT.md
├── LIFECYCLE-CONTRACT.md
├── IMAGE-SECURITY-CONTRACT.md
├── CONTAINER-ISOLATION-CONTRACT.md
├── RESOURCE-CONTRACT.md
├── NETWORK-IMAGE-CONTRACT.md
├── STORAGE-IMAGE-CONTRACT.md
├── PLATFORM-CONTRACT.md
├── REPRODUCIBILITY-CONTRACT.md
├── CACHE-CONTRACT.md
├── OFFLINE-IMAGE-CONTRACT.md
├── DISTRIBUTION-CONTRACT.md
├── REGISTRY-CONTRACT.md
├── RELEASE-IMAGE-CONTRACT.md
├── PROVENANCE-CONTRACT.md
├── SBOM-CONTRACT.md
├── IMAGE-SIGNING-CONTRACT.md
├── COMPATIBILITY-CONTRACT.md
├── MIGRATION-CONTRACT.md
├── VERIFICATION-CONTRACT.md
└── BENCHMARK-CONTRACT.md
```

Each normative contract must have one authoritative location.

Where a subsystem contains a similarly named contract file, that file should reference the authoritative contract rather than repeat its contents.

### PART XXIV — OPERATIONAL RUNBOOKS

### 87\. Runbook structure

```text
runbooks/
├── README.md
│
├── build/
│   ├── BUILD_ALL_IMAGES.md
│   ├── BUILD_SINGLE_IMAGE.md
│   ├── BUILD_OFFLINE.md
│   └── BUILD_MULTI_PLATFORM.md
│
├── security/
│   ├── COMPROMISED_BASE_IMAGE.md
│   ├── COMPROMISED_RELEASE_IMAGE.md
│   ├── EXPOSED_BUILD_SECRET.md
│   └── SIGNING_KEY_ROTATION.md
│
├── distribution/
│   ├── EXPORT_RELEASE_BUNDLE.md
│   ├── VERIFY_RELEASE_BUNDLE.md
│   ├── IMPORT_RELEASE_BUNDLE.md
│   └── PRIVATE_REGISTRY_MIRROR.md
│
├── recovery/
│   ├── FAILED_IMAGE_BUILD.md
│   ├── FAILED_CONTAINER_START.md
│   ├── INTERRUPTED_IMAGE_TRANSFER.md
│   ├── CORRUPTED_IMAGE_CACHE.md
│   └── IMAGE_ROLLBACK.md
│
└── maintenance/
    ├── UPDATE_BASE_IMAGES.md
    ├── UPDATE_TOOLCHAINS.md
    ├── REMOVE_UNUSED_IMAGES.md
    └── VERIFY_HISTORICAL_RELEASE.md
```

Cleanup runbooks must not instruct operators to indiscriminately remove persistent financial volumes.

Image cleanup and authoritative data deletion are separate operations.

### PART XXV — COMPREHENSIVE DOCUMENTATION

### 88\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── INVARIANTS.md
├── IMPLEMENTATION_PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
│
├── architecture/
│   ├── CONTAINER_ARCHITECTURE.md
│   ├── IMAGE_OWNERSHIP.md
│   ├── MODULAR_MONOLITH.md
│   ├── OCI_PORTABILITY.md
│   └── NON_DUPLICATION.md
│
├── build/
│   ├── RUST_BUILD.md
│   ├── GO_BUILD.md
│   ├── FLUTTER_BUILD.md
│   ├── BUILD_CONTEXTS.md
│   ├── MULTI_STAGE_BUILDS.md
│   └── REPRODUCIBLE_BUILDS.md
│
├── security/
│   ├── IMAGE_HARDENING.md
│   ├── SECRET_MANAGEMENT.md
│   ├── SUPPLY_CHAIN_SECURITY.md
│   ├── VULNERABILITY_MANAGEMENT.md
│   ├── IMAGE_SIGNING.md
│   └── CONTAINER_ISOLATION.md
│
├── deployment/
│   ├── SELF_HOSTING.md
│   ├── OFFLINE_INSTALLATION.md
│   ├── AIR_GAPPED_INSTALLATION.md
│   ├── MULTI_ARCHITECTURE.md
│   ├── RESOURCE_CONSTRAINED.md
│   └── SOVEREIGN_INFRASTRUCTURE.md
│
├── integration/
│   ├── ENGINE_INTEGRATION.md
│   ├── WORKER_INTEGRATION.md
│   ├── SYNC_INTEGRATION.md
│   ├── GATEWAY_INTEGRATION.md
│   ├── FLUTTER_INTEGRATION.md
│   ├── DATABASE_INTEGRATION.md
│   ├── APPLICATION_INTEGRATION.md
│   ├── RUNTIME_INTEGRATION.md
│   ├── SECURITY_INTEGRATION.md
│   ├── COMPOSE_INTEGRATION.md
│   ├── KUBERNETES_INTEGRATION.md
│   ├── MONITORING_INTEGRATION.md
│   ├── XTASK_INTEGRATION.md
│   └── INDEPENDENT_TESTS_INTEGRATION.md
│
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── EXISTING_FILE_MAPPING.md
│   ├── FINDINGS_REGISTER.md
│   ├── IMAGE_VERIFICATION.md
│   ├── SECURITY_EVIDENCE.md
│   ├── PLATFORM_EVIDENCE.md
│   └── READINESS_EVIDENCE.md
│
└── components/
    └── [Mirror substantive Docker components and files]
```

### 89\. Per-file documentation standard

Every substantive Docker infrastructure file shall have traceable documentation identifying:

| Documentation field | Requirement                            |
| ------------------- | -------------------------------------- |
| Purpose             | Why the file exists                    |
| Ownership           | Authoritative responsibility           |
| Non-responsibility  | What it must not implement             |
| Inputs              | Required source and configuration      |
| Outputs             | Produced artifacts                     |
| Dependencies        | Applicable external requirements       |
| Security            | Trust boundaries and controls          |
| Reproducibility     | Required build guarantees              |
| Compatibility       | Supported execution environments       |
| Resources           | Applicable resource consumption        |
| Failure behaviour   | Expected failure handling              |
| Recovery            | Supported recovery procedure           |
| Verification        | Applicable tests                       |
| Acceptance          | Conditions for implementation approval |
| Traceability        | Related contracts and requirements     |

### PART XXVI — NORMATIVE INVARIANTS

### 90\. Docker infrastructure invariants

| ID         | Binding requirement                                                               |
| ---------- | --------------------------------------------------------------------------------- |
| DOCKER-001 | Docker shall not implement financial logic                                        |
| DOCKER-002 | Ledger Core shall remain the financial recording authority                        |
| DOCKER-003 | Existing application entry points shall remain authoritative                      |
| DOCKER-004 | Existing three Dockerfiles shall be expanded rather than unnecessarily duplicated |
| DOCKER-005 | Financial domains shall not automatically become containers                       |
| DOCKER-006 | Docker shall not duplicate Compose orchestration                                  |
| DOCKER-007 | Docker shall not duplicate Kubernetes orchestration                               |
| DOCKER-008 | Docker shall not duplicate Runtime scheduling                                     |
| DOCKER-009 | Docker shall not duplicate Security decisions                                     |
| DOCKER-010 | Docker shall not duplicate Database transaction logic                             |
| DOCKER-011 | Production image inputs shall be traceable                                        |
| DOCKER-012 | Production base images shall use approved immutable identities                    |
| DOCKER-013 | Application dependency locks shall be respected                                   |
| DOCKER-014 | Supported build targets shall be validated                                        |
| DOCKER-015 | Required cross-directory build inputs shall be preserved                          |
| DOCKER-016 | Unnecessary build inputs shall be excluded                                        |
| DOCKER-017 | Production secrets shall not enter image layers                                   |
| DOCKER-018 | Build credentials shall be appropriately protected                                |
| DOCKER-019 | Runtime credentials shall be externally injected                                  |
| DOCKER-020 | Production execution shall use least privilege                                    |
| DOCKER-021 | Unnecessary Linux capabilities shall be removed                                   |
| DOCKER-022 | Privileged execution shall require explicit justification                         |
| DOCKER-023 | Production images shall exclude unnecessary build toolchains                      |
| DOCKER-024 | Writable paths shall be explicitly identified                                     |
| DOCKER-025 | Financial data shall not depend solely on ephemeral container layers              |
| DOCKER-026 | Health shall distinguish liveness from readiness                                  |
| DOCKER-027 | Worker health shall reflect background execution requirements                     |
| DOCKER-028 | Lifecycle signals shall reach authoritative applications                          |
| DOCKER-029 | Shutdown shall not bypass financial recovery contracts                            |
| DOCKER-030 | Restart shall not intentionally duplicate financial effects                       |
| DOCKER-031 | Image replacement shall preserve applicable persistent state                      |
| DOCKER-032 | Container isolation shall not replace tenancy enforcement                         |
| DOCKER-033 | Resource budgets shall remain configurable                                        |
| DOCKER-034 | Infrastructure limits shall not become arbitrary business ceilings                |
| DOCKER-035 | Supported architecture claims shall require verification                          |
| DOCKER-036 | Platform images shall have immutable identities                                   |
| DOCKER-037 | Build caches shall remain disposable                                              |
| DOCKER-038 | Cache corruption shall not undermine approved build integrity                     |
| DOCKER-039 | Offline builds shall use verified prepared dependencies                           |
| DOCKER-040 | Offline execution shall not require unnecessary registry connectivity             |
| DOCKER-041 | Independent installations shall support sovereign image ownership                 |
| DOCKER-042 | Portable distribution shall use documented interoperable formats                  |
| DOCKER-043 | Release bundles shall carry integrity evidence                                    |
| DOCKER-044 | Release bundles shall not contain production secrets                              |
| DOCKER-045 | Image promotion shall preserve approved artifact identity                         |
| DOCKER-046 | Image provenance shall identify the source revision                               |
| DOCKER-047 | Released images shall have applicable SBOM evidence                               |
| DOCKER-048 | Image signatures shall be independently verifiable                                |
| DOCKER-049 | Private signing keys shall remain outside released images                         |
| DOCKER-050 | Vulnerability exceptions shall be explicit and reviewable                         |
| DOCKER-051 | Image rollback shall respect database compatibility                               |
| DOCKER-052 | Migration utilities shall remain explicitly invoked                               |
| DOCKER-053 | Container tests shall not duplicate financial invariant implementations           |
| DOCKER-054 | Mandatory verification failures shall block release promotion                     |
| DOCKER-055 | Missing verification evidence shall remain visible                                |
| DOCKER-056 | Performance claims shall require measured evidence                                |
| DOCKER-057 | Development secrets shall not become production defaults                          |
| DOCKER-058 | Mutable production image tags shall not be authoritative                          |
| DOCKER-059 | Registry availability shall not be a mandatory runtime dependency                 |
| DOCKER-060 | Container cleanup shall not silently delete financial data                        |
| DOCKER-061 | No placeholder configuration shall satisfy production acceptance                  |
| DOCKER-062 | Image contracts shall remain traceable to actual applications                     |
| DOCKER-063 | Existing functioning build interfaces shall be preserved during migration         |
| DOCKER-064 | Container infrastructure shall remain replaceable without rewriting Vimbai        |

### PART XXVII — IMPLEMENTATION ROADMAP

### 91\. Dependency-first implementation sequence

| Phase | Required work                                           |
| ----- | ------------------------------------------------------- |
| 1     | Complete repository-wide Docker consumer inventory      |
| 2     | Reconcile applicable AGENTS instructions and ADRs       |
| 3     | Inspect all CI image build and publishing workflows     |
| 4     | Establish baseline builds of all existing images        |
| 5     | Reconcile image names and registry references           |
| 6     | Resolve PostgreSQL and Neo4j deployment inconsistencies |
| 7     | Establish authoritative image catalogue                 |
| 8     | Establish approved base image identities                |
| 9     | Reconcile Rust, Go and Flutter toolchains               |
| 10    | Strengthen build-context exclusions                     |
| 11    | Validate Rust package and binary combinations           |
| 12    | Establish shared Buildx Bake targets                    |
| 13    | Improve dependency preparation and caching              |
| 14    | Harden Rust runtime execution                           |
| 15    | Strengthen Gateway runtime hardening                    |
| 16    | Harden Flutter web runtime execution                    |
| 17    | Externalise reviewable web server configuration         |
| 18    | Establish runtime filesystem contracts                  |
| 19    | Establish runtime secret contracts                      |
| 20    | Reconcile health and readiness interfaces               |
| 21    | Establish graceful lifecycle verification               |
| 22    | Establish configurable resource requirements            |
| 23    | Establish container security verification               |
| 24    | Establish image metadata and provenance                 |
| 25    | Establish SBOM generation                               |
| 26    | Establish vulnerability verification                    |
| 27    | Establish image signing and verification                |
| 28    | Establish AMD64 verification                            |
| 29    | Establish ARM64 verification                            |
| 30    | Establish reproducibility verification                  |
| 31    | Establish offline dependency preparation                |
| 32    | Establish offline image building                        |
| 33    | Establish portable image bundles                        |
| 34    | Establish private registry mirroring                    |
| 35    | Establish immutable release promotion                   |
| 36    | Establish compatibility and rollback contracts          |
| 37    | Evaluate optional maintenance images                    |
| 38    | Establish container interruption verification           |
| 39    | Integrate independent financial verification            |
| 40    | Integrate XTASK and existing CI                         |
| 41    | Measure image and runtime resource requirements         |
| 42    | Complete operational runbooks                           |
| 43    | Complete per-component documentation                    |
| 44    | Conduct independent D4 design review                    |
| 45    | Establish production release acceptance evidence        |

Implementation shall proceed incrementally without breaking functioning existing build interfaces.

### PART XXVIII — D4 DESIGN READINESS

### 92\. D4 review gates

### Docker infrastructure D4 review

0/24

### 0%

Complete repository and Docker consumer inspection

Applicable AGENTS and ADRs reconciled

Existing image architecture preserved

Non-duplication boundaries established

Authoritative image catalogue completed

Base images and toolchains reconciled

Locked dependency contracts completed

Build-context security specified

Runtime hardening specified

Health and readiness contracts completed

Lifecycle and recovery contracts completed

Database deployment inconsistency resolved

Resource contracts completed

Multi-architecture requirements specified

Reproducibility requirements specified

Offline build and distribution specified

Registry independence specified

Provenance and SBOM specified

Image signing specified

Release and rollback contracts completed

Independent verification specified

XTASK and CI integration reconciled

Per-file design documentation completed

Acceptance evidence requirements traceable

Manual review aid. Selecting all requirements does not independently certify D4 readiness.

### 93\. Production acceptance scenarios

| Scenario                         | Required outcome                                     |
| -------------------------------- | ---------------------------------------------------- |
| Engine image build               | Approved binary produced                             |
| Worker image build               | Approved worker produced                             |
| Sync image build                 | Required gateway catalogue available                 |
| Gateway image build              | Locked dependencies respected                        |
| Flutter image build              | Valid static application output                      |
| Invalid build target             | Explicit refusal                                     |
| Missing required dependency      | Explicit failure                                     |
| Unapproved base image            | Release verification refused                         |
| Embedded secret                  | Verification failed                                  |
| Root runtime execution           | Refused or approved exception required               |
| Read-only runtime filesystem     | Supported application behaviour preserved            |
| Missing database                 | Correct readiness classification                     |
| Worker without HTTP listener     | Correct worker-health handling                       |
| Container termination            | Applicable graceful shutdown                         |
| Abrupt termination               | Authoritative recovery remains possible              |
| Container replacement            | Persistent state preserved                           |
| Duplicate restart processing     | No duplicate prohibited financial effects            |
| Corrupted image                  | Integrity verification failed                        |
| Invalid signature                | Deployment approval refused                          |
| Unsupported architecture         | Explicit refusal                                     |
| Offline installation             | Verified images load successfully                    |
| Registry unavailable             | Existing supported local deployment remains operable |
| Interrupted image transfer       | Safe recovery or explicit failure                    |
| Incompatible rollback            | Refused                                              |
| Mandatory financial test failure | Release promotion refused                            |

### PART XXIX — EXISTING FILE MIGRATION

### 94\. Existing file mapping

| Existing file                    | Proposed treatment                                             |
| -------------------------------- | -------------------------------------------------------------- |
| Dockerfile.rust                  | Preserve and expand shared Rust image build                    |
| Dockerfile.gateway               | Preserve and harden                                            |
| Dockerfile.flutter-web           | Preserve and harden                                            |
| Root .dockerignore               | Strengthen through coordinated repository change               |
| infrastructure/README.md         | Update image architecture documentation                        |
| compose/compose.yaml             | Reconcile database and image configuration in owning directory |
| Kubernetes image references      | Reconcile immutable release identities in owning directory     |
| Infrastructure Security README   | Reconcile container security claims                            |
| Existing Rust workspace manifest | Preserve authoritative package membership                      |
| Gateway service catalogue        | Preserve authoritative routing data                            |

### 95\. Avoiding unnecessary duplication

The proposed expanded infrastructure shall continue to follow this principle:

| Addition to Vimbai                   | Dockerfile required? |
| ------------------------------------ | -------------------- |
| New accounting capability            | No                   |
| New financial calculation crate      | No                   |
| New inventory domain                 | No                   |
| New transport domain                 | No                   |
| New taxation capability              | No                   |
| New Book type                        | No                   |
| New security policy                  | No                   |
| New financial report                 | No                   |
| New independent test suite           | Usually no           |
| New genuinely independent executable | Possibly             |
| New isolated maintenance utility     | Possibly             |

Vimbai should grow through its modular architecture, not through unnecessary proliferation of containers.

### PART XXX — EXPECTED IMPACT

### 96\. What the expanded infrastructure will enable

Secure execution

Hardened images, restricted privileges and verified dependencies.

Reproducible releases

Traceable source, dependencies, toolchains and image identities.

Offline deployment

Verified portable images without continuous registry connectivity.

Self-hosting

Independent operation under the installation owner's authority.

Hardware portability

Verified deployment across supported processor architectures.

Resource efficiency

Smaller runtime artifacts and reusable build dependencies.

Resilience

Controlled replacement, interruption and recovery integration.

Supply-chain assurance

Immutable images, signatures, SBOMs and provenance.

### 97\. Repository evidence

The design is grounded in the following repository resources at commit `89a3cdbfd88baf83d22390dc1ca06231133bb687`.

| Repository resource            | Inspection status            |
| ------------------------------ | ---------------------------- |
| infrastructure/docker/         | Complete recursive inventory |
| Dockerfile.rust                | Completely read              |
| Dockerfile.gateway             | Completely read              |
| Dockerfile.flutter-web         | Completely read              |
| infrastructure/                | Complete recursive inventory |
| Infrastructure README          | Completely read              |
| Base Compose configuration     | Completely read              |
| Infrastructure Security README | Completely read              |
| Kubernetes engine manifest     | Completely read              |
| Kubernetes worker manifest     | Completely read              |
| Root .dockerignore             | Completely read              |
| Rust workspace manifest        | Completely read              |

### 98\. Completion status

Existing Dockerfiles inspected

### 3/3

Infrastructure entries inventoried

### 46

Existing findings

### 22

Normative invariants

### 64

Implementation phases

### 45

Proposed normative contracts

### 30

D4 certification

Pending

Outstanding work and limitations: All three existing Dockerfiles were completely inspected, together with the relevant neighbouring files identified above. However, the complete CI workflow inventory, applicable AGENTS instructions, ADRs, application startup implementations, remaining deployment manifests and open pull requests have not been fully audited in this turn.

The expanded directory structure, Buildx Bake integration, offline bundles, image signing, platform targets and security controls are proposed architectural decisions. Actual base image digests, toolchain compatibility, resource requirements and platform support have not been verified through builds.

Supporting documents have been specified but not individually authored. No repository modifications, container builds, vulnerability scans or test executions were performed.

### 99\. Final architectural principle

Vimbai's Docker infrastructure should remain a secure and replaceable packaging layer.

| Component                  | Fundamental responsibility                   |
| -------------------------- | -------------------------------------------- |
| rust/crates/               | Implement authoritative Vimbai functionality |
| rust/tests/                | Independently verify functionality           |
| rust/xtask/                | Coordinate engineering operations            |
| infrastructure/docker/     | Build, harden, verify and distribute images  |
| infrastructure/compose/    | Coordinate single-host deployments           |
| infrastructure/kubernetes/ | Coordinate cluster deployments               |
| infrastructure/security/   | Govern infrastructure security               |
| infrastructure/monitoring/ | Observe infrastructure behaviour             |

Vimbai must be capable of running inside containers without becoming dependent on containers for its fundamental financial correctness.

Ledger Core must remain authoritative whether Vimbai executes on a mobile device, directly on an operating system, inside Docker, through Kubernetes or within independently operated federated infrastructure.

Docker should make Vimbai easier to deploy, secure, distribute, recover and maintain—not become another implementation of Vimbai itself.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns reproducible image build and qualification.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `infrastructure/docker/Dockerfile.flutter-web:10` (`COPY pubspec.yaml pubspec.lock ./`): The Flutter web Docker definition explicitly copies both dependency manifest and lock metadata.

Revision 50 source observation at 2187ba166dcc (blob 807a13603f0ec08551236427ac37d3a7e9065314): Repository has three distinct Dockerfiles for Rust, gateway and Flutter web.
Proposed readiness behavior: Pin digest and role/platform manifest, and distinguish image construction from deployed generation.

Reconciliation rule: Track manifest and lock editions together in build inputs and distinguish image definition from actual successful image artifact evidence.

# Integration

```text
qualified release inputs and intended environment
   ↓
reproducible image build and qualification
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

File-specific proposed acceptance (NotRun): Inspect synthetic image definition referencing manifest and lock revisions; with missing build artifact, retain input references and image verification NotRun.

Proposed acceptance IDs DR02, DR03, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
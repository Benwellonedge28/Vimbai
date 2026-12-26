**Status:** design specification. It is not evidence that anything described here is implemented.

**Database authority:** [ADR-007](../../docs/decisions/ADR-007-data-storage.md) governs. PostgreSQL is the deployment system of record; no new feature is built on Neo4j. Neo4j appears below only as the state of the current `compose.yaml` and as a migration source.

### VIMBAI COMPOSE INFRASTRUCTURE

### Comprehensive single-host deployment, orchestration, self-hosting, security, scalability, resilience and sovereign infrastructure design

| Property                     | Specification                                                               |
| ---------------------------- | --------------------------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                                      |
| Target directory             | infrastructure/compose/                                                     |
| Master design document       | COMPOSE-DESIGN.md                                                           |
| Normative contract           | COMPOSE-CONTRACT.md                                                         |
| Architectural classification | Single-host container orchestration infrastructure                          |
| Development strategy         | Expand existing implementation                                              |
| Target design readiness      | D4                                                                          |
| Verified repository commit   | 0baf90e625229af04178b1ec305f4d1d9709a85c                                    |
| Deployment philosophy        | Offline-first, privacy-first, self-hosted, sovereign and resource-efficient |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory structure

I accessed the Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of `infrastructure/compose/` at the repository commit identified above.

The directory currently contains four files.

```text
infrastructure/compose/
├── compose.yaml
├── compose.dev.yaml
├── compose.test.yaml
└── compose.observability.yaml
```

| Existing file              | Verified size |
| -------------------------- | ------------- |
| compose.yaml               | 3,940 bytes   |
| compose.dev.yaml           | 785 bytes     |
| compose.test.yaml          | 836 bytes     |
| compose.observability.yaml | 1,509 bytes   |
| Total                      | 7,070 bytes   |

Like `infrastructure/docker/`, this directory is not a Rust crate. It is infrastructure configuration and should remain so.

It does not require a `Cargo.toml`, a separate Rust runtime, a financial engine or its own implementation of Ledger Core.

Its purpose is to coordinate the execution of existing Vimbai applications, databases and supporting infrastructure on an independently operated host.

### 2\. Verified existing Compose implementation

I read all four Compose files completely, together with the infrastructure README, the shared Rust Dockerfile, selected Kubernetes manifests, infrastructure security documentation and the authoritative database selection implementation.

### 2.1 `compose.yaml`

The existing base configuration defines the following deployment:

| Service | Existing image or build  | Responsibility                   |
| ------- | ------------------------ | -------------------------------- |
| neo4j   | neo4j:5.24-community     | Legacy database                  |
| engine  | vimbai/engine:local      | Financial and operational engine |
| gateway | vimbai/gateway:local     | API gateway                      |
| worker  | vimbai/worker:local      | Scheduled background operations  |
| sync    | vimbai/sync:local        | Device synchronisation           |
| web     | vimbai/flutter-web:local | Optional Flutter web application |

The web service is disabled by default through the `web` Compose profile.

The existing configuration establishes:

* A Compose project named `vimbai`.

* Shared Rust Dockerfile builds for the engine, worker and sync server.

* Separate Gateway and Flutter web builds.

* Persistent Neo4j storage through `neo4j-data`.

* HTTP health checks for the engine and sync server.

* Gateway and worker startup dependencies on engine health.

* A disabled HTTP health check for the worker.

* Automatic restart policies.

* Development credential defaults.

* A default worker interval of 30 seconds.

### 2.2 `compose.dev.yaml`

The development overlay extends the base configuration rather than defining another deployment.

| Service | Development configuration          |
| ------- | ---------------------------------- |
| Engine  | VIMBAI_STORE_FILE=/data/store.json |
| Engine  | Port 8099:8099                     |
| Gateway | Port 8081:8081                     |
| Sync    | VIMBAI_STORE_FILE=/data/store.json |
| Sync    | Port 8100:8099                     |
| Neo4j   | Ports 7474:7474 and 7687:7687      |

It introduces two persistent volumes:

```text
engine-data
sync-data
```

The file-based storage configuration must now be reconciled with the authoritative PostgreSQL deployment policy.

### 2.3 `compose.test.yaml`

The existing test overlay attempts to provide a disposable environment without requiring a database.

It configures:

* Neo4j behind an optional `with-database` profile.

* Temporary file-based storage.

* Empty `NEO4J_URI` values.

* `VIMBAI_WORKER_ONCE=1`.

* A test-only gateway signing secret.

* No additional published ports.

The test environment must distinguish stateless calculation testing from persistent financial integrity testing.

A successful calculation endpoint or HTTP health check does not prove that ledger posting, database transactions or financial recovery work.

### 2.4 `compose.observability.yaml`

The existing observability overlay introduces:

| Service                 | Existing image                               | Published ports |
| ----------------------- | -------------------------------------------- | --------------- |
| OpenTelemetry Collector | otel/opentelemetry-collector-contrib:0.109.0 | 4317, 4318      |
| Prometheus              | prom/prometheus:v2.55.0                      | 9090            |
| Grafana                 | grafana/grafana:11.3.0                       | 3000            |

The file explicitly acknowledges that adding an OpenTelemetry Collector does not enable application tracing when the applications do not contain the required exporters.

That distinction must be preserved.

The overlay currently enables anonymous Grafana access and supplies a default administrator password of `admin`.

Its monitoring configuration paths also require reconciliation with the existing `infrastructure/monitoring/` directory.

### 3\. Critical database architecture inconsistency

I independently read:

```text
rust/crates/adapters/database/src/choose.rs
```

at the same repository commit.

The implementation explicitly establishes:

> Postgres is the deployment store (ADR-007).

The actual `deployment_from_env()` function uses:

```text
VIMBAI_POSTGRES_URL
```

It does not fall back to Neo4j when PostgreSQL is unavailable.

The implementation explicitly directs legacy Neo4j installations towards the existing `vimbai-store-move` migration utility.

However, the current Compose base configuration still supplies:

```text
NEO4J_URI
NEO4J_USER
NEO4J_PASSWORD
```

The Kubernetes engine and worker manifests already supply `VIMBAI_POSTGRES_URL`.

Existing Compose configuration

Neo4j

Legacy database configuration

Inconsistent with deployment selector

Authoritative database implementation

PostgreSQL

VIMBAI_POSTGRES_URL

Required deployment backend

Required correction: Reconcile Compose with the existing PostgreSQL deployment architecture before expanding its capabilities.

This is not a recommendation to replace Vimbai's database architecture. It is a requirement to bring outdated infrastructure configuration into alignment with the architecture already implemented in the repository.

### 4\. Verified monitoring inconsistencies

I also inspected the monitoring directory and its Prometheus and OpenTelemetry configuration.

The authoritative monitoring files exist under:

```text
infrastructure/monitoring/
├── README.md
├── alert_rules.yml
├── prometheus.yml
├── otel-collector-config.yaml
└── grafana/
    ├── dashboards/
    └── provisioning/
```

However, the existing Compose observability overlay references:

```yaml
../../otel-collector-config.yaml
../../prometheus.yml
```

These references resolve towards the repository root rather than the identified monitoring directory.

Furthermore, the inspected Prometheus configuration still references retired independent services, including:

```text
accounting-service:8001
npo-service:8002
banking-integration-service:8003
finance-service:8004
fraud-detection-service:8005
reporting-service:8006
workflow-service:8007
automation-engine-service:8008
multimodal-pipeline-service:8009
supply-chain-service:8010
invoicing-service:8011
```

This conflicts with Vimbai's consolidated engine architecture.

The OpenTelemetry configuration also references a Jaeger destination, while the existing Compose observability overlay does not define a Jaeger service.

These inconsistencies must be resolved through coordinated changes to Compose and the authoritative monitoring directory, rather than creating duplicate monitoring configurations.

### 5\. Existing findings register

| ID       | Verified finding                                                            | Required resolution                                      |
| -------- | --------------------------------------------------------------------------- | -------------------------------------------------------- |
| CMP-F001 | Compose uses Neo4j                                                          | Reconcile with PostgreSQL                                |
| CMP-F002 | No VIMBAI_POSTGRES_URL in base Compose                                      | Bind authoritative database configuration                |
| CMP-F003 | Development uses file-store settings                                        | Verify and reconcile supported development storage       |
| CMP-F004 | Test configuration uses legacy database variables                           | Establish supported test modes                           |
| CMP-F005 | Engine and sync have separate development volumes                           | Verify authoritative storage requirements                |
| CMP-F006 | Development database ports bind without explicit host restriction           | Default to loopback or approved interfaces               |
| CMP-F007 | Base configuration contains default database credentials                    | Prohibit production fallback credentials                 |
| CMP-F008 | Gateway has a default development JWT secret                                | Require production secrets                               |
| CMP-F009 | Grafana has default administrator credentials                               | Require secure configuration                             |
| CMP-F010 | Grafana anonymous access is enabled                                         | Disable by default                                       |
| CMP-F011 | Monitoring mount paths do not reference the identified monitoring directory | Correct and validate paths                               |
| CMP-F012 | Prometheus references retired services                                      | Reconcile monitoring targets                             |
| CMP-F013 | OpenTelemetry references Jaeger without a corresponding Compose service     | Reconcile telemetry dependencies                         |
| CMP-F014 | Worker has no health probe                                                  | Introduce authoritative worker progress evidence         |
| CMP-F015 | Engine health does not establish database readiness                         | Distinguish readiness and liveness                       |
| CMP-F016 | Base images use mutable tags                                                | Consume verified immutable image identities              |
| CMP-F017 | Base Compose contains application build definitions                         | Separate development building from production deployment |
| CMP-F018 | No explicit service network segmentation                                    | Establish least-privilege network topology               |
| CMP-F019 | No explicit application resource budgets                                    | Introduce configurable resource controls                 |
| CMP-F020 | No explicit container hardening settings                                    | Bind infrastructure security requirements                |
| CMP-F021 | No Compose-specific backup and recovery contracts                           | Establish operational recovery procedures                |
| CMP-F022 | Fixed default project name                                                  | Support independently named installations                |
| CMP-F023 | Test overlay inherits base restart policies                                 | Establish deterministic test termination                 |
| CMP-F024 | No Compose-specific documentation directory                                 | Establish normative contracts and runbooks               |
| CMP-F025 | No dedicated production or offline overlay                                  | Establish secure release deployment modes                |

These findings identify configuration and architectural issues. They do not establish that every corresponding runtime operation fails, because the deployment has not been executed during this review.

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 6\. Purpose of Compose infrastructure

The `infrastructure/compose/` directory shall provide Vimbai with a unified, configurable and independently operable single-host deployment environment.

It shall support:

* Local development.

* Integration testing.

* Financial integrity testing.

* Self-hosted installations.

* Production single-host installations.

* Private organisational installations.

* Resource-constrained deployments.

* Offline and air-gapped installations.

* Multiple independent installations.

* Edge deployments.

* Controlled maintenance.

* Disaster recovery.

* Infrastructure observability.

* Secure upgrades and rollback.

* Federated installations operating under independent administrative authority.

Compose shall coordinate existing components without implementing their internal functionality.

### 7\. Architectural position

Vimbai source code

Applications · Domains · Kernel · Platform · Common

infrastructure/docker/

Build, harden, verify and distribute images

### infrastructure/compose/

Configure · Connect · Start · Stop · Isolate · Recover

Engine

Gateway

Worker

Sync server

PostgreSQL

Optional web application

Independently operated host

Private server, workstation, edge computer or virtual machine

### 8\. Non-duplication boundaries

| Component         | Authoritative responsibility              | Compose responsibility                      |
| ----------------- | ----------------------------------------- | ------------------------------------------- |
| Ledger Core       | Financial recording invariants            | Execute applications containing Ledger Core |
| Ledger Services   | Ledger-derived services                   | Connect applicable applications             |
| Accounting        | Accounting recognition and treatment      | Provide deployment environment              |
| Common            | Shared financial and technical primitives | None beyond execution                       |
| Application       | Cross-domain orchestration                | Service-level orchestration only            |
| Runtime           | Execution, concurrency and scheduling     | Configure runtime processes                 |
| Worker            | Background job execution                  | Start, stop and observe worker              |
| Database          | Persistence, transactions and recovery    | Provision or connect supported database     |
| Security          | Security decisions and enforcement        | Apply infrastructure controls               |
| Identity          | Authentication and identity evidence      | Supply secure configuration                 |
| Tenancy           | Organisation and Book isolation           | Installation-level isolation                |
| Books             | Book lifecycle and portability            | Persistent storage bindings                 |
| Offline Sync      | Synchronisation semantics                 | Network and execution environment           |
| Events            | Event delivery infrastructure             | Connect required components                 |
| Docker            | Image construction and verification       | Consume approved images                     |
| Kubernetes        | Cluster orchestration                     | No duplication                              |
| Monitoring        | Metrics, alerts and dashboards            | Deploy and connect monitoring components    |
| XTASK             | Engineering automation                    | Invoke Compose operations                   |
| Independent tests | Financial and system verification         | Supply test environments                    |

### 9\. Prohibited responsibilities

Compose must never implement financial calculations, ledger posting, accounting rules, monetary precision, taxation, payroll, financial reconciliation, authentication algorithms, tenant membership, distributed consensus, offline conflict resolution or payment transfers.

Compose also must not introduce another scheduler, database engine, service catalogue, image build system or application configuration authority.

### PART III — COMPREHENSIVE EXPANDED DIRECTORY STRUCTURE

### 10\. Proposed root structure

```text
infrastructure/compose/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── COMPOSE-DESIGN.md
├── COMPOSE-CONTRACT.md
│
├── compose.yaml
├── compose.dev.yaml
├── compose.test.yaml
├── compose.observability.yaml
│
├── compose.production.yaml
├── compose.self-hosted.yaml
├── compose.offline.yaml
├── compose.constrained.yaml
├── compose.external-database.yaml
├── compose.maintenance.yaml
├── compose.recovery.yaml
│
├── .env.example
├── .gitignore
│
├── deployment/
├── services/
├── configuration/
├── environment/
├── profiles/
├── networking/
├── ingress/
├── security/
├── secrets/
├── isolation/
├── database/
├── storage/
├── volumes/
├── resources/
├── concurrency/
├── lifecycle/
├── health/
├── resilience/
├── scaling/
├── distributed/
├── federation/
├── offline/
├── backup/
├── restoration/
├── recovery/
├── migration/
├── maintenance/
├── observability/
├── privacy/
├── compatibility/
├── release/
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

All four existing Compose files shall be preserved and expanded.

The additional directories represent proposed architectural responsibilities, not existing repository contents. They should be introduced incrementally when substantive configuration, contracts or verification requirements justify them.

The expanded structure must not become another collection of duplicated service definitions.

### PART IV — COMPOSE MANIFEST ARCHITECTURE

### 11\. Authoritative base manifest

`compose.yaml` shall define the common deployment topology.

Its primary responsibilities shall include:

* Service identities.

* Approved image bindings.

* Shared network definitions.

* Persistent volume declarations.

* Common lifecycle requirements.

* Applicable health contracts.

* Required configuration interfaces.

* Common security controls.

* Service dependency relationships.

Environment-specific settings shall be introduced through overlays.

### 12\. Compose overlay responsibilities

| Manifest                       | Responsibility                              |
| ------------------------------ | ------------------------------------------- |
| compose.yaml                   | Authoritative common deployment             |
| compose.dev.yaml               | Source builds and developer access          |
| compose.test.yaml              | Disposable integration testing              |
| compose.observability.yaml     | Optional monitoring services                |
| compose.production.yaml        | Hardened production requirements            |
| compose.self-hosted.yaml       | Independently operated installations        |
| compose.offline.yaml           | Locally available verified images           |
| compose.constrained.yaml       | Configurable constrained-resource execution |
| compose.external-database.yaml | Approved externally managed PostgreSQL      |
| compose.maintenance.yaml       | Explicitly invoked maintenance operations   |
| compose.recovery.yaml          | Controlled restoration environment          |

The overlays must remain additive or deliberately override documented properties.

They must not independently reproduce the entire base service estate.

### 13\. Overlay composition model

compose.yaml

One authoritative service topology

Development

Testing

Production

Self-hosted

Offline

Constrained resources

Observability

External database

Maintenance

Recovery

Only documented, compatible overlay combinations shall be accepted.

### 14\. Overlay compatibility

Not every overlay combination is valid.

| Combination                                | Proposed treatment                                     |
| ------------------------------------------ | ------------------------------------------------------ |
| Production + observability                 | Supported after verification                           |
| Production + external database             | Supported                                              |
| Self-hosted + offline                      | Supported                                              |
| Self-hosted + constrained                  | Supported                                              |
| Offline + observability                    | Conditional on local image availability                |
| Development + observability                | Supported                                              |
| Production + development                   | Prohibited                                             |
| Production + disposable test               | Prohibited                                             |
| Recovery + normal write-enabled production | Prohibited unless explicitly isolated                  |
| Maintenance + production                   | Conditional on maintenance authority and compatibility |

The actual rendered Compose configuration must be validated, including how arrays, ports, volumes, environment variables and service profiles merge.

### PART V — DEPLOYMENT MANAGEMENT

### 15\. Deployment structure

```text
deployment/
├── README.md
├── DEPLOYMENT-CONTRACT.md
│
├── installation/
│   ├── installation-identity.md
│   ├── installation-directory.md
│   ├── project-naming.md
│   └── installation-manifest.schema.json
│
├── modes/
│   ├── development.toml
│   ├── testing.toml
│   ├── production.toml
│   ├── self-hosted.toml
│   ├── offline.toml
│   └── constrained.toml
│
├── composition/
│   ├── overlay-order.toml
│   ├── compatible-overlays.toml
│   ├── prohibited-combinations.toml
│   └── rendered-configuration.md
│
├── preflight/
│   ├── host-requirements.md
│   ├── runtime-requirements.md
│   ├── image-availability.md
│   ├── storage-availability.md
│   ├── port-availability.md
│   ├── secret-availability.md
│   └── database-compatibility.md
│
└── state/
    ├── deployment-state.md
    ├── deployment-revision.md
    ├── deployment-evidence.md
    └── configuration-fingerprint.md
```

### 16\. Deployment lifecycle

Every installation shall follow a controlled lifecycle.

Prepare

Identify installation, configuration and required resources

Validate

Verify images, secrets, database and overlay compatibility

Provision

Create approved networks and persistent storage

Start

Start required infrastructure and applications

Verify

Establish application and dependency readiness

Operate

Observe supported capabilities and infrastructure health

Maintain

Apply authorised updates and maintenance

Recover or retire

Restore operation or safely decommission

Compose shall coordinate these operations through supported container runtime mechanisms and engineering automation.

It shall not introduce an independent production orchestration engine.

### PART VI — SERVICE ARCHITECTURE

### 17\. Service contracts

```text
services/
├── README.md
├── SERVICE-CATALOGUE.toml
│
├── engine/
│   ├── SERVICE-CONTRACT.md
│   ├── dependencies.toml
│   ├── configuration.toml
│   ├── networking.toml
│   ├── storage.toml
│   └── health.toml
│
├── gateway/
│   ├── SERVICE-CONTRACT.md
│   ├── dependencies.toml
│   ├── configuration.toml
│   └── networking.toml
│
├── worker/
│   ├── SERVICE-CONTRACT.md
│   ├── dependencies.toml
│   ├── execution.toml
│   ├── concurrency.toml
│   └── health.toml
│
├── sync/
│   ├── SERVICE-CONTRACT.md
│   ├── dependencies.toml
│   ├── configuration.toml
│   ├── networking.toml
│   └── storage.toml
│
├── web/
│   ├── SERVICE-CONTRACT.md
│   ├── configuration.toml
│   └── networking.toml
│
├── postgresql/
│   ├── SERVICE-CONTRACT.md
│   ├── configuration.toml
│   ├── persistence.toml
│   └── health.toml
│
├── monitoring/
│   ├── collector-binding.md
│   ├── prometheus-binding.md
│   └── grafana-binding.md
│
└── maintenance/
    ├── migration-binding.md
    ├── backup-binding.md
    ├── restoration-binding.md
    └── verification-binding.md
```

The service catalogue shall describe deployment services, not reproduce Vimbai's application routing catalogue.

### 18\. Engine service

The engine shall remain the primary financial and operational application.

Compose shall configure its:

* Image identity.

* Required environment.

* Database connectivity.

* Network membership.

* Runtime resource budgets.

* Health and readiness interfaces.

* Shutdown requirements.

* Applicable persistent storage.

* Security restrictions.

All existing and future financial domains shall continue to execute through authoritative application entry points.

Adding a new accounting capability must not require another Compose service.

### 19\. Gateway service

The Gateway shall remain the primary external application access point.

Compose shall configure its upstream connectivity, approved external interface, signing-secret binding, TLS integration and runtime resources.

It shall not introduce another routing or authentication implementation.

The actual gateway configuration must be reconciled with Compose service names and ports.

### 20\. Worker service

The Worker shall execute authoritative background operations.

Compose shall support:

* Long-running execution.

* Explicit one-shot test execution.

* Controlled shutdown.

* Configurable scheduling parameters.

* Appropriate restart behaviour.

* Database connectivity.

* Worker progress observation.

* Controlled maintenance suspension.

The existing Kubernetes manifest deliberately uses one worker replica and a replacement strategy that avoids overlapping workers.

Compose should preserve a conservative single-worker default until concurrent worker execution is independently verified.

### 21\. Sync service

The Sync service shall provide the execution environment for authoritative device synchronisation.

Compose shall configure:

* Device communication interfaces.

* Gateway connectivity.

* Authentication configuration.

* Authoritative database access.

* Applicable persistent state.

* Resource budgets.

* Recovery and restart behaviour.

Compose shall not implement replication, merge algorithms or conflict resolution.

### 22\. Web service

The existing optional `web` profile shall be preserved.

The web service shall remain optional because not every Vimbai installation requires a browser frontend.

A headless installation serving mobile applications or integrations should not be forced to build or execute Flutter web.

### 23\. PostgreSQL service

The proposed PostgreSQL service shall replace the legacy Neo4j deployment role.

Its responsibility is to provide the supported database engine required by Vimbai's authoritative Database adapter.

The PostgreSQL version, image digest, configuration and extension requirements must be established through compatibility verification.

No unverified database version should be declared supported.

### PART VII — CONFIGURATION AND ENVIRONMENT

### 24\. Configuration structure

```text
configuration/
├── README.md
├── CONFIGURATION-CONTRACT.md
│
├── installation/
│   ├── installation.schema.json
│   ├── installation.example.toml
│   └── configuration-precedence.md
│
├── services/
│   ├── engine.toml
│   ├── gateway.toml
│   ├── worker.toml
│   ├── sync.toml
│   ├── web.toml
│   └── database.toml
│
├── validation/
│   ├── required-settings.toml
│   ├── prohibited-defaults.toml
│   ├── incompatible-settings.toml
│   └── unknown-setting-policy.md
│
└── rendering/
    ├── compose-interpolation.md
    ├── overlay-merging.md
    ├── configuration-redaction.md
    └── rendered-config-verification.md
```

### 25\. Environment structure

```text
environment/
├── README.md
├── ENVIRONMENT-CONTRACT.md
│
├── examples/
│   ├── development.env.example
│   ├── testing.env.example
│   ├── production.env.example
│   ├── self-hosted.env.example
│   └── offline.env.example
│
├── bindings/
│   ├── application-environment.toml
│   ├── database-environment.toml
│   ├── image-environment.toml
│   ├── network-environment.toml
│   └── resource-environment.toml
│
└── verification/
    ├── missing-configuration.md
    ├── invalid-configuration.md
    └── environment-precedence.md
```

### 26\. Existing configuration variables

| Variable                       | Repository evidence                     | Required treatment                                 |
| ------------------------------ | --------------------------------------- | -------------------------------------------------- |
| VIMBAI_POSTGRES_URL            | Authoritative deployment selector       | Required for persistent server deployment          |
| VIMBAI_API_ADDR                | Existing engine configuration           | Preserve                                           |
| VIMBAI_WORKER_INTERVAL_SECONDS | Existing worker configuration           | Preserve subject to runtime contract               |
| VIMBAI_WORKER_ONCE             | Existing test overlay                   | Verify against worker implementation               |
| JWT_SECRET                     | Existing gateway and sync configuration | Secure injection                                   |
| PORT                           | Existing gateway configuration          | Preserve                                           |
| VIMBAI_STORE_FILE              | Existing development/test overlays      | Reconcile with authoritative application behaviour |
| NEO4J_URI                      | Legacy Compose configuration            | Remove from ordinary deployment                    |
| NEO4J_USER                     | Legacy Compose configuration            | Restrict to applicable migration operations        |
| NEO4J_PASSWORD                 | Legacy Compose configuration            | Restrict to applicable migration operations        |
| GRAFANA_PASSWORD               | Existing observability overlay          | Require secure configuration                       |

New environment variables must not be invented and assumed to work.

Each proposed variable must be traced to its consuming application or explicitly implemented through an approved change.

### PART VIII — DEPLOYMENT PROFILES

### 27\. Profile structure

```text
profiles/
├── README.md
├── PROFILE-CONTRACT.md
│
├── core/
│   ├── required-services.toml
│   └── optional-services.toml
│
├── web/
│   ├── web-profile.md
│   └── web-dependencies.toml
│
├── observability/
│   ├── metrics-profile.md
│   └── tracing-profile.md
│
├── maintenance/
│   ├── migration-profile.md
│   ├── backup-profile.md
│   └── verification-profile.md
│
└── recovery/
    ├── restoration-profile.md
    └── isolated-recovery-profile.md
```

Profiles shall select optional infrastructure capabilities.

They must not introduce hardcoded business or industry profiles.

For example, a transport operator, household, government department and manufacturing company should not require separate Compose architectures merely because their financial activities differ.

Their Book configuration and application capabilities determine their business behaviour.

### PART IX — NETWORKING

### 28\. Networking structure

```text
networking/
├── README.md
├── NETWORK-CONTRACT.md
│
├── topology/
│   ├── network-topology.md
│   ├── service-connectivity.toml
│   └── trust-boundaries.md
│
├── networks/
│   ├── ingress-network.toml
│   ├── application-network.toml
│   ├── database-network.toml
│   ├── observability-network.toml
│   └── maintenance-network.toml
│
├── discovery/
│   ├── service-discovery.md
│   ├── service-aliases.md
│   └── external-database-discovery.md
│
├── ports/
│   ├── published-ports.toml
│   ├── internal-ports.toml
│   ├── port-conflict.md
│   └── interface-binding.md
│
├── egress/
│   ├── external-connectivity.md
│   ├── restricted-egress.md
│   └── offline-egress.md
│
└── verification/
    ├── network-reachability.md
    ├── unexpected-exposure.md
    └── cross-installation-isolation.md
```

### 29\. Target network topology

Users · Devices · Approved integrations

Ingress network

Gateway

Optional web

Private application network

Engine

Worker

Sync

Restricted database network

PostgreSQL

No ordinary public database port

Optional private observability network

Collector · Prometheus · Grafana

The diagram represents a proposed logical topology. Actual network membership must be restricted to verified service communication requirements.

Compose network segmentation is not equivalent to a complete firewall or Kubernetes NetworkPolicy implementation. Host-level controls may also be required.

### 30\. Port governance

| Service            | Existing internal port | Proposed production exposure     |
| ------------------ | ---------------------- | -------------------------------- |
| Gateway            | 8081                   | Approved ingress                 |
| Engine             | 8099                   | Private                          |
| Sync               | 8099                   | Private through approved routing |
| Worker             | None                   | None                             |
| Flutter web        | 80                     | Optional approved ingress        |
| PostgreSQL         | Normally 5432          | Private                          |
| OpenTelemetry gRPC | 4317                   | Private                          |
| OpenTelemetry HTTP | 4318                   | Private                          |
| Prometheus         | 9090                   | Private                          |
| Grafana            | 3000                   | Restricted administration        |

Existing development ports should remain configurable.

Production must not automatically publish database, engine, metrics or administration interfaces to all host network interfaces.

### PART X — INGRESS AND TRANSPORT SECURITY

### 31\. Ingress structure

```text
ingress/
├── README.md
├── INGRESS-CONTRACT.md
│
├── gateway/
│   ├── gateway-binding.md
│   ├── public-interface.md
│   └── upstream-connectivity.md
│
├── web/
│   ├── web-ingress.md
│   ├── same-origin-deployment.md
│   └── browser-connectivity.md
│
├── tls/
│   ├── certificate-binding.md
│   ├── private-ca.md
│   ├── certificate-renewal.md
│   └── offline-certificates.md
│
└── external_proxy/
    ├── proxy-integration.md
    ├── trusted-proxy-boundary.md
    └── forwarded-header-policy.md
```

Compose shall support deployments behind approved external reverse proxies or load balancers.

It shall not create another application gateway.

TLS termination location must be explicitly defined, including whether internal service communication requires TLS.

Certificate validation must not be disabled merely to simplify self-hosted deployment.

### PART XI — SECURITY AND SECRETS

### 32\. Security structure

```text
security/
├── README.md
├── COMPOSE-SECURITY-CONTRACT.md
│
├── container_controls/
│   ├── non-root.md
│   ├── capabilities.md
│   ├── no-new-privileges.md
│   ├── read-only-filesystem.md
│   ├── prohibited-mounts.md
│   └── privileged-mode.md
│
├── host_controls/
│   ├── rootless-runtime.md
│   ├── host-firewall.md
│   ├── host-permissions.md
│   └── container-runtime-access.md
│
├── supply_chain/
│   ├── approved-images.md
│   ├── image-digest-verification.md
│   └── signature-verification-binding.md
│
├── access/
│   ├── operator-access.md
│   ├── maintenance-access.md
│   └── emergency-access.md
│
└── verification/
    ├── production-security-checks.md
    ├── insecure-defaults.md
    ├── excessive-privileges.md
    └── unexpected-exposure.md
```

### 33\. Production container controls

| Control              | Requirement                                     |
| -------------------- | ----------------------------------------------- |
| Privileged mode      | Prohibited for ordinary applications            |
| Host networking      | Prohibited by default                           |
| Docker socket access | Prohibited for ordinary applications            |
| Root execution       | Restricted to explicitly justified requirements |
| Linux capabilities   | Remove unnecessary capabilities                 |
| Privilege escalation | Prevent                                         |
| Root filesystem      | Read-only where compatible                      |
| Writable mounts      | Explicitly authorised                           |
| Image identity       | Approved immutable digest                       |
| Runtime secrets      | External injection                              |
| Published interfaces | Least privilege                                 |
| Restart behaviour    | Service-specific                                |
| Logging              | Redacted and resource-bounded                   |

The Docker image must support these controls, and Compose must apply the appropriate runtime configuration.

### 34\. Secrets structure

```text
secrets/
├── README.md
├── SECRET-BINDING-CONTRACT.md
│
├── declarations/
│   ├── required-secrets.toml
│   ├── optional-secrets.toml
│   └── service-secret-access.toml
│
├── providers/
│   ├── local-secret-files.md
│   ├── external-secret-manager.md
│   └── operator-provisioned-secrets.md
│
├── rotation/
│   ├── database-credential-rotation.md
│   ├── signing-secret-rotation.md
│   ├── certificate-rotation.md
│   └── rotation-recovery.md
│
└── verification/
    ├── missing-secrets.md
    ├── secret-permissions.md
    ├── secret-leakage.md
    └── development-secret-refusal.md
```

### 35\. Secret injection requirements

Production deployments must not use:

```text
vimbai-dev-password
dev-only-secret-change-me
test-only-secret
admin
```

as default production credentials.

The existing applications must be inspected to establish which secrets support file-based injection and which currently require environment variables.

Compose secret mounts do not automatically make an application capable of reading secrets from files. That capability must exist in the consuming application.

Where environment-based injection remains necessary, the associated visibility and operator-access risks must be documented.

### PART XII — INSTALLATION AND TENANT ISOLATION

### 36\. Isolation structure

```text
isolation/
├── README.md
├── INSTALLATION-ISOLATION-CONTRACT.md
│
├── projects/
│   ├── project-identity.md
│   ├── project-naming.md
│   └── project-collision.md
│
├── networks/
│   ├── independent-networks.md
│   └── shared-network-restrictions.md
│
├── storage/
│   ├── independent-volumes.md
│   ├── storage-ownership.md
│   └── cross-installation-access.md
│
├── credentials/
│   ├── independent-secrets.md
│   └── credential-scope.md
│
└── verification/
    ├── multiple-installations.md
    ├── cross-installation-access.md
    └── installation-failure-isolation.md
```

### 37\. Multiple independent Vimbai installations

The current default project name is `vimbai`.

The expanded design shall allow independently named Compose projects.

Installation A

Gateway

Engine · Worker · Sync

Independent database

Independent networks, volumes and secrets

Installation B

Gateway

Engine · Worker · Sync

Independent database

Independent networks, volumes and secrets

Shared physical host

Configurable resource budgets and host-level protections

A failure in one installation should not unnecessarily disrupt another installation.

However, installations sharing one physical host remain exposed to common host failures, storage failures and kernel-level risks.

Compose cannot guarantee complete failure isolation on shared hardware.

Organisation and Book isolation inside an installation remains the responsibility of Tenancy, Security, Application and Database.

### PART XIII — DATABASE INFRASTRUCTURE

### 38\. Database structure

```text
database/
├── README.md
├── DATABASE-DEPLOYMENT-CONTRACT.md
│
├── postgresql/
│   ├── image-binding.toml
│   ├── version-compatibility.toml
│   ├── configuration-contract.md
│   ├── connection-contract.md
│   ├── authentication-contract.md
│   ├── tls-contract.md
│   └── persistence-contract.md
│
├── managed/
│   ├── local-database.md
│   ├── database-volume.md
│   └── database-initialisation.md
│
├── external/
│   ├── external-postgresql.md
│   ├── connection-verification.md
│   └── external-failure.md
│
├── lifecycle/
│   ├── startup.md
│   ├── shutdown.md
│   ├── maintenance.md
│   └── version-upgrade.md
│
├── legacy/
│   ├── neo4j-retirement.md
│   ├── legacy-volume-preservation.md
│   └── store-move-binding.md
│
└── verification/
    ├── shared-store-identity.md
    ├── database-readiness.md
    ├── connection-failure.md
    └── persistent-state.md
```

### 39\. Single authoritative deployment database

The engine, worker and other applicable server applications must connect to the intended authoritative deployment database.

Engine

Worker

Sync

Approved database connection configuration

VIMBAI_POSTGRES_URL where supported by the application

Authoritative PostgreSQL deployment

Applications may use appropriately restricted database credentials while connecting to the same intended database.

The system must not silently create independent financial stores because the intended database is temporarily unavailable.

### 40\. Managed and external PostgreSQL

| Deployment mode | Database arrangement                              |
| --------------- | ------------------------------------------------- |
| Development     | Disposable or persistent local PostgreSQL         |
| Testing         | Isolated PostgreSQL where persistence is required |
| Self-hosted     | Locally managed or external PostgreSQL            |
| Production      | Approved managed or external PostgreSQL           |
| Offline         | Locally accessible PostgreSQL                     |
| Recovery        | Isolated restoration database                     |

External PostgreSQL support must not result in an unnecessary local database container being started.

The effective Compose configuration must establish exactly which database arrangement is active.

### 41\. Database connection budgeting

Database connection pools must remain owned by the Database adapter.

Compose shall coordinate deployment-wide resource planning.

For example, three engine replicas with independent connection pools can consume more database connections than one engine replica.

The total allocation must account for engine, worker, sync, maintenance, monitoring and administrative connections.

No permanent arbitrary connection ceiling should be introduced into financial business logic.

### PART XIV — STORAGE AND VOLUMES

### 42\. Storage structure

```text
storage/
├── README.md
├── STORAGE-CONTRACT.md
│
├── persistent/
│   ├── financial-data.md
│   ├── document-content.md
│   ├── application-state.md
│   └── configuration-state.md
│
├── temporary/
│   ├── temporary-files.md
│   ├── temporary-capacity.md
│   └── cleanup.md
│
├── permissions/
│   ├── ownership.md
│   ├── filesystem-permissions.md
│   └── mount-verification.md
│
├── capacity/
│   ├── storage-planning.md
│   ├── storage-pressure.md
│   └── exhaustion-behaviour.md
│
└── verification/
    ├── persistence.md
    ├── container-replacement.md
    └── storage-failure.md
```

### 43\. Volume structure

```text
volumes/
├── README.md
├── VOLUME-CONTRACT.md
│
├── database/
│   ├── postgresql-data.toml
│   └── database-volume-lifecycle.md
│
├── application/
│   ├── persistent-path-bindings.toml
│   └── application-volume-lifecycle.md
│
├── observability/
│   ├── prometheus-data.toml
│   └── grafana-data.toml
│
├── maintenance/
│   ├── backup-destination.toml
│   └── restoration-source.toml
│
└── protection/
    ├── deletion-protection.md
    ├── ownership-verification.md
    └── accidental-removal.md
```

### 44\. Persistent storage guarantees

| Storage category           | Required behaviour                                   |
| -------------------------- | ---------------------------------------------------- |
| Financial database         | Survives container replacement                       |
| Authoritative documents    | Survive according to Documents and storage contracts |
| Required application state | Explicitly persisted                                 |
| Temporary processing data  | Disposable when safe                                 |
| Monitoring history         | Configurable retention                               |
| Configuration              | Traceable and recoverable                            |
| Secrets                    | Separately protected                                 |
| Backups                    | Independent from ordinary container writable layers  |

A container restart, recreation or image upgrade must not silently erase authoritative financial data.

### 45\. Destructive operation protection

The following operation must not be presented as ordinary production maintenance:

```bash
docker compose down --volumes
```

It can remove Compose-managed volumes and destroy persistent data.

Production runbooks must distinguish:

* Stopping services.

* Removing containers.

* Removing unused images.

* Removing disposable test volumes.

* Retiring an installation.

* Permanently deleting authoritative data.

These operations have different consequences and require different authority.

### PART XV — RESOURCE GOVERNANCE

### 46\. Resource structure

```text
resources/
├── README.md
├── RESOURCE-CONTRACT.md
│
├── cpu/
│   ├── cpu-allocation.toml
│   ├── cpu-contention.md
│   └── parallelism-binding.md
│
├── memory/
│   ├── memory-allocation.toml
│   ├── memory-pressure.md
│   └── out-of-memory-recovery.md
│
├── storage/
│   ├── persistent-storage-budget.md
│   ├── temporary-storage-budget.md
│   └── log-storage-budget.md
│
├── networking/
│   ├── connection-budget.md
│   └── bandwidth-budget.md
│
├── profiles/
│   ├── constrained.toml
│   ├── development.toml
│   ├── self-hosted.toml
│   └── production.toml
│
└── verification/
    ├── effective-resource-limits.md
    ├── resource-contention.md
    └── resource-exhaustion.md
```

### 47\. Resource planning

Compose shall support installations ranging from constrained computers to powerful servers.

Resource settings must be configurable and measured.

The actual container runtime must be verified to enforce the selected CPU, memory and process limits. Merely declaring limits in YAML does not establish enforcement across every Compose implementation.

### 48\. Interactive deployment resource planner

The following planner provides illustrative allocations for a single-host installation.

These are planning assumptions, not measured Vimbai minimum requirements.

### Single-host memory planner

Host RAM (GiB)

2481632

Engine (MiB)

Worker (MiB)

Sync (MiB)

Gateway (MiB)

PostgreSQL (MiB)

Include web frontend (128 MiB)

Include monitoring (1,536 MiB)

Host memory reserve

25%

Container allocation

### 3.25 GiB

Available after reserve

### 6.00 GiB

Engine

768 MiB

Worker

384 MiB

Sync

384 MiB

Gateway

128 MiB

PostgreSQL

1536 MiB

Web

128 MiB

Remaining allocation headroom: 2.75 GiB.

Actual workloads, database caching, filesystem caches and runtime overhead require independent measurement.

### PART XVI — CONCURRENCY AND SCALABILITY

### 49\. Concurrency structure

```text
concurrency/
├── README.md
├── DEPLOYMENT-CONCURRENCY-CONTRACT.md
│
├── engine/
│   ├── replica-concurrency.md
│   ├── request-concurrency.md
│   └── shared-database.md
│
├── worker/
│   ├── single-worker-baseline.md
│   ├── concurrent-worker-admission.md
│   ├── replacement-overlap.md
│   └── claim-recovery-binding.md
│
├── sync/
│   ├── concurrent-device-connections.md
│   └── replica-compatibility.md
│
└── verification/
    ├── concurrent-execution.md
    ├── duplicate-processing.md
    └── interrupted-operations.md
```

### 50\. Scaling structure

```text
scaling/
├── README.md
├── SCALING-CONTRACT.md
│
├── vertical/
│   ├── cpu-scaling.md
│   ├── memory-scaling.md
│   └── storage-scaling.md
│
├── horizontal/
│   ├── engine-replicas.md
│   ├── gateway-replicas.md
│   ├── worker-replicas.md
│   ├── sync-replicas.md
│   └── load-balancer-binding.md
│
├── capacity/
│   ├── database-capacity.md
│   ├── connection-capacity.md
│   └── workload-capacity.md
│
└── transition/
    ├── compose-to-kubernetes.md
    └── multi-host-requirements.md
```

### 51\. Scaling boundaries

| Component  | Scaling strategy                                                   |
| ---------- | ------------------------------------------------------------------ |
| Engine     | Additional verified replicas                                       |
| Gateway    | Additional replicas with compatible load balancing                 |
| Worker     | Conditional on verified concurrency and claim guarantees           |
| Sync       | Conditional on authoritative shared-state and session requirements |
| PostgreSQL | Database-supported capacity and replication mechanisms             |
| Web        | Additional static serving capacity                                 |
| Monitoring | Independent resource allocation                                    |

Scaling services must not create duplicate financial effects.

Compose cannot establish exactly-once financial processing merely by increasing or decreasing replica counts.

Those guarantees remain owned by the authoritative application, runtime, database and ledger implementations.

### 52\. Compose versus Kubernetes

| Capability                        | Compose                          | Kubernetes                            |
| --------------------------------- | -------------------------------- | ------------------------------------- |
| Single-host deployment            | Primary responsibility           | Supported but potentially unnecessary |
| Local development                 | Primary responsibility           | Optional                              |
| Independent self-hosting          | Strong fit                       | Conditional                           |
| Multi-host orchestration          | Not provided by ordinary Compose | Primary responsibility                |
| Automated cross-host rescheduling | Not provided                     | Supported when configured             |
| Cluster-level scaling             | Limited                          | Primary responsibility                |
| Host failure recovery             | External/manual arrangements     | Conditional on cluster design         |
| Financial correctness             | Application responsibility       | Application responsibility            |

Compose should not be expanded into a custom replacement for Kubernetes.

### PART XVII — DISTRIBUTED AND FEDERATED DEPLOYMENT

### 53\. Distributed structure

```text
distributed/
├── README.md
├── DISTRIBUTED-DEPLOYMENT-BOUNDARY.md
│
├── connectivity/
│   ├── external-database.md
│   ├── external-service-connectivity.md
│   └── remote-installation-connectivity.md
│
├── authority/
│   ├── deployment-authority.md
│   ├── shared-state-boundaries.md
│   └── partition-behaviour.md
│
└── transition/
    ├── multi-host-deployment.md
    └── cluster-orchestration-handoff.md
```

### 54\. Federation structure

```text
federation/
├── README.md
├── FEDERATED-DEPLOYMENT-CONTRACT.md
│
├── installations/
│   ├── independent-authority.md
│   ├── installation-identity.md
│   └── independent-release-management.md
│
├── connectivity/
│   ├── approved-peer-connectivity.md
│   ├── certificate-trust.md
│   └── connectivity-interruption.md
│
├── privacy/
│   ├── data-residency.md
│   └── cross-installation-boundaries.md
│
└── verification/
    ├── independent-operation.md
    ├── peer-unavailability.md
    └── federation-failure-isolation.md
```

### 55\. Sovereign federation model

Organisation A

Independent Vimbai installationOwn database and authority

Organisation B

Independent Vimbai installationOwn database and authority

Organisation C

Independent Vimbai installationOwn database and authority

Independent institution

Independent Vimbai installationOwn database and authority

Authoritative Vimbai federation and synchronisation protocols

Approved exchange without a mandatory shared financial database

Compose shall make independently operated installations possible.

It shall not implement federation protocols, global financial authority or distributed transaction consensus.

### PART XVIII — HEALTH AND READINESS

### 56\. Health structure

```text
health/
├── README.md
├── HEALTH-CONTRACT.md
│
├── startup/
│   ├── database-startup.md
│   ├── engine-startup.md
│   ├── gateway-startup.md
│   └── sync-startup.md
│
├── liveness/
│   ├── engine-liveness.md
│   ├── gateway-liveness.md
│   ├── sync-liveness.md
│   └── web-liveness.md
│
├── readiness/
│   ├── database-readiness.md
│   ├── engine-readiness.md
│   ├── gateway-readiness.md
│   └── sync-readiness.md
│
├── worker/
│   ├── process-health.md
│   ├── heartbeat-binding.md
│   ├── progress-binding.md
│   └── stalled-execution.md
│
└── verification/
    ├── false-positive-health.md
    ├── dependency-unavailability.md
    └── degraded-capabilities.md
```

### 57\. Health classification

| Condition   | Meaning                                             |
| ----------- | --------------------------------------------------- |
| Running     | Container process exists                            |
| Live        | Application responds appropriately                  |
| Ready       | Application can safely perform applicable work      |
| Degraded    | Some capabilities are unavailable                   |
| Recovering  | Authoritative recovery is in progress               |
| Unavailable | Required capability cannot operate                  |
| Failed      | Application or infrastructure encountered a failure |

The current engine `/health` endpoint can respond without a configured database.

Consequently, it must not be used as the sole evidence that accounting, posting or persistent financial operations are ready.

### 58\. Startup dependency model

The proposed startup order shall establish applicable dependencies without creating unnecessary dependency cycles.

PostgreSQL

Database available and compatible

Authorised schema preparation

Through the authoritative database migration mechanism

Engine

Worker

Sync

Gateway and optional web

Applicable capabilities become available

The exact dependencies must be reconciled with application startup behaviour.

Compose startup dependencies do not continuously guarantee that a dependency remains available after startup.

### PART XIX — LIFECYCLE AND RESILIENCE

### 59\. Lifecycle structure

```text
lifecycle/
├── README.md
├── LIFECYCLE-CONTRACT.md
│
├── startup/
│   ├── startup-order.md
│   ├── startup-time-budget.md
│   └── startup-failure.md
│
├── shutdown/
│   ├── shutdown-order.md
│   ├── graceful-termination.md
│   ├── in-flight-operations.md
│   └── shutdown-time-budget.md
│
├── restart/
│   ├── restart-policy.md
│   ├── restart-loop.md
│   └── interrupted-execution.md
│
├── replacement/
│   ├── container-replacement.md
│   ├── configuration-replacement.md
│   └── image-replacement.md
│
└── retirement/
    ├── installation-retirement.md
    ├── data-preservation.md
    └── authorised-deletion.md
```

### 60\. Resilience structure

```text
resilience/
├── README.md
├── RESILIENCE-CONTRACT.md
│
├── process/
│   ├── process-failure.md
│   ├── container-failure.md
│   └── restart-exhaustion.md
│
├── database/
│   ├── database-unavailability.md
│   ├── connection-interruption.md
│   └── uncertain-commit-binding.md
│
├── host/
│   ├── power-loss.md
│   ├── host-restart.md
│   ├── storage-failure.md
│   └── host-loss.md
│
├── network/
│   ├── connectivity-loss.md
│   ├── network-partition.md
│   └── external-service-failure.md
│
├── resources/
│   ├── memory-exhaustion.md
│   ├── storage-exhaustion.md
│   └── cpu-contention.md
│
└── verification/
    ├── failure-injection.md
    ├── restart-recovery.md
    └── persistent-state-survival.md
```

### 61\. Failure handling

| Failure                | Required deployment response                       |
| ---------------------- | -------------------------------------------------- |
| Engine crash           | Controlled restart and authoritative recovery      |
| Worker crash           | Resume or reconcile interrupted operations         |
| Sync crash             | Recover through synchronisation contracts          |
| Gateway crash          | Restore access without modifying financial records |
| Database unavailable   | Prevent unsupported persistent operations          |
| Network interruption   | Preserve applicable local state                    |
| Host power failure     | Recover from durable state                         |
| Storage full           | Refuse unsafe writes and expose failure            |
| Memory exhaustion      | Contain failure and recover                        |
| Invalid configuration  | Explicit startup failure                           |
| Invalid credentials    | Refuse unauthorised connectivity                   |
| Corrupted image        | Refuse unverified replacement                      |
| Monitoring unavailable | Preserve application operation where safe          |

A Compose restart policy is not a substitute for transaction recovery or application-level resilience.

### 62\. Financial interruption guarantees

Container, network or host interruption

Committed operation

Preserve durable financial effect

Uncertain operation

Resolve through original operation identity

Authoritative application and database recovery

No blind reposting, duplicate financial effects or history rewriting

Compose shall provide the execution and recovery environment. It must not decide whether a journal transaction committed.

### PART XX — OFFLINE AND AIR-GAPPED OPERATION

### 63\. Offline structure

```text
offline/
├── README.md
├── OFFLINE-DEPLOYMENT-CONTRACT.md
│
├── preparation/
│   ├── image-bundle-binding.md
│   ├── dependency-availability.md
│   ├── local-configuration.md
│   └── offline-trust-material.md
│
├── installation/
│   ├── local-image-loading.md
│   ├── local-registry.md
│   ├── pull-policy.md
│   └── installation-verification.md
│
├── operation/
│   ├── disconnected-operation.md
│   ├── local-database.md
│   ├── local-device-connectivity.md
│   └── external-dependency-classification.md
│
├── updates/
│   ├── offline-update.md
│   ├── offline-release-verification.md
│   └── interrupted-update.md
│
└── recovery/
    ├── missing-image.md
    ├── corrupted-artifact.md
    └── offline-restoration.md
```

### 64\. Offline deployment requirements

An offline installation shall consume previously obtained and verified container images.

It must not require:

* Continuous access to a public image registry.

* Downloading a Rust compiler during startup.

* Downloading a Flutter SDK during startup.

* An externally hosted deployment control plane.

* Mandatory external telemetry connectivity.

* An internet connection for capabilities designed to operate locally.

The Docker infrastructure owns portable image bundle creation.

Compose owns the configuration and execution of those locally available images.

An offline deployment does not imply that externally dependent application capabilities become available without their required external services.

### PART XXI — BACKUP, RESTORATION AND DISASTER RECOVERY

### 65\. Backup structure

```text
backup/
├── README.md
├── BACKUP-DEPLOYMENT-CONTRACT.md
│
├── database/
│   ├── database-backup-binding.md
│   ├── consistent-backup.md
│   └── backup-verification.md
│
├── documents/
│   ├── document-storage-backup.md
│   └── database-content-consistency.md
│
├── configuration/
│   ├── installation-configuration.md
│   ├── release-manifest.md
│   └── configuration-recovery.md
│
├── destinations/
│   ├── local-backup.md
│   ├── external-backup.md
│   └── offline-backup.md
│
└── protection/
    ├── encryption-binding.md
    ├── retention-binding.md
    └── backup-access.md
```

### 66\. Restoration structure

```text
restoration/
├── README.md
├── RESTORATION-CONTRACT.md
│
├── preparation/
│   ├── restoration-authority.md
│   ├── backup-identity.md
│   └── compatibility-verification.md
│
├── execution/
│   ├── isolated-restoration.md
│   ├── database-restoration.md
│   ├── document-restoration.md
│   └── configuration-restoration.md
│
├── verification/
│   ├── database-integrity.md
│   ├── ledger-verification-binding.md
│   ├── document-integrity.md
│   └── application-readiness.md
│
└── activation/
    ├── controlled-cutover.md
    ├── original-installation-fencing.md
    └── restoration-rollback.md
```

### 67\. Recovery structure

```text
recovery/
├── README.md
├── RECOVERY-CONTRACT.md
│
├── container/
│   ├── container-recovery.md
│   └── image-recovery.md
│
├── database/
│   ├── database-recovery.md
│   ├── point-in-time-recovery-binding.md
│   └── transaction-reconciliation-binding.md
│
├── installation/
│   ├── configuration-recovery.md
│   ├── secret-recovery.md
│   └── network-recovery.md
│
├── disaster/
│   ├── complete-host-loss.md
│   ├── replacement-host.md
│   ├── recovery-time-objective.md
│   └── recovery-point-objective.md
│
└── verification/
    ├── restoration-drill.md
    ├── recovery-evidence.md
    └── financial-integrity-verification.md
```

### 68\. Backup responsibility boundaries

Compose shall coordinate approved backup operations and provide appropriate storage destinations.

It must not implement:

* PostgreSQL backup algorithms.

* Ledger reconstruction.

* Financial history modification.

* Book export formats.

* Document retention decisions.

* Encryption algorithms.

The authoritative components shall determine consistent backup and restoration semantics.

A raw copy of a live database volume must not automatically be treated as a valid consistent financial backup.

### 69\. Complete host loss

The design shall support restoration onto a replacement host using independently retained artifacts.

Original host

Unavailable

Independent backups

Verified data, configuration and release artifacts

Replacement host

Restore verified images and authoritative state

Independent verification

Financial integrity · Data completeness · Application readiness

Controlled return to operation

Recovery time and recovery point objectives shall be configurable and established through actual restoration exercises.

### PART XXII — MIGRATION AND MAINTENANCE

### 70\. Migration structure

```text
migration/
├── README.md
├── MIGRATION-CONTRACT.md
│
├── existing_compose/
│   ├── base-manifest-migration.md
│   ├── development-overlay-migration.md
│   ├── test-overlay-migration.md
│   └── observability-overlay-migration.md
│
├── database/
│   ├── neo4j-to-postgresql.md
│   ├── store-move-invocation.md
│   ├── migration-verification.md
│   └── legacy-data-preservation.md
│
├── configuration/
│   ├── legacy-environment-migration.md
│   ├── credential-migration.md
│   └── network-migration.md
│
├── storage/
│   ├── volume-migration.md
│   ├── storage-ownership.md
│   └── persistent-data-verification.md
│
└── deployment/
    ├── installation-migration.md
    ├── cutover.md
    └── rollback.md
```

### 71\. Neo4j retirement procedure

The existing Neo4j service and volume must not simply be removed from installations containing financial records.

The migration procedure shall require:

* Identify the existing installation and authoritative data.

* Establish migration authority.

* Preserve and verify a backup.

* Prepare a compatible PostgreSQL destination.

* Invoke the existing authoritative `vimbai-store-move` utility.

* Reconcile migrated records and applicable ledger evidence.

* Verify application compatibility.

* Perform controlled cutover.

* Prevent unintended concurrent writes to old and new authoritative stores.

* Preserve the legacy source according to approved retention requirements.

Compose shall coordinate the environment. The migration utility shall perform the actual data migration.

### 72\. Maintenance structure

```text
maintenance/
├── README.md
├── MAINTENANCE-CONTRACT.md
│
├── application/
│   ├── controlled-maintenance.md
│   ├── worker-suspension.md
│   └── service-replacement.md
│
├── database/
│   ├── maintenance-binding.md
│   ├── schema-migration-binding.md
│   └── database-upgrade.md
│
├── storage/
│   ├── storage-inspection.md
│   ├── safe-cleanup.md
│   └── capacity-expansion.md
│
├── security/
│   ├── credential-rotation.md
│   ├── certificate-renewal.md
│   └── security-update.md
│
└── verification/
    ├── pre-maintenance-verification.md
    ├── post-maintenance-verification.md
    └── maintenance-evidence.md
```

Maintenance operations must be explicit and independently traceable.

Routine container startup must not silently perform destructive database migrations or financial corrections.

### PART XXIII — OBSERVABILITY

### 73\. Observability structure

```text
observability/
├── README.md
├── OBSERVABILITY-BINDING-CONTRACT.md
│
├── collector/
│   ├── configuration-binding.md
│   ├── network-binding.md
│   └── exporter-compatibility.md
│
├── prometheus/
│   ├── configuration-binding.md
│   ├── scrape-target-binding.md
│   └── alert-rule-binding.md
│
├── grafana/
│   ├── provisioning-binding.md
│   ├── dashboard-binding.md
│   ├── authentication-binding.md
│   └── persistence-binding.md
│
├── logs/
│   ├── logging-driver.md
│   ├── log-rotation.md
│   ├── log-resource-budget.md
│   └── redaction-binding.md
│
└── verification/
    ├── actual-metric-availability.md
    ├── actual-trace-availability.md
    ├── monitoring-path-validation.md
    └── monitoring-failure-isolation.md
```

### 74\. Authoritative monitoring ownership

The following files shall remain owned by `infrastructure/monitoring/`:

```text
prometheus.yml
alert_rules.yml
otel-collector-config.yaml
grafana/dashboards/
grafana/provisioning/
```

Compose shall mount and connect these resources.

It must not create competing copies of dashboards, alert rules or collector pipelines.

### 75\. Required observability capabilities

| Observation                  | Authoritative source               |
| ---------------------------- | ---------------------------------- |
| Container status             | Container runtime                  |
| Process restart              | Container runtime                  |
| CPU consumption              | Host/runtime instrumentation       |
| Memory consumption           | Host/runtime instrumentation       |
| Database availability        | Database-supported observation     |
| Application readiness        | Application                        |
| Worker progress              | Worker/Runtime                     |
| Financial operation failures | Application                        |
| Synchronisation progress     | Sync application                   |
| Application traces           | Actual application instrumentation |
| Infrastructure alerts        | Monitoring                         |

The deployment must not claim that tracing is operational merely because a collector is running.

### PART XXIV — PRIVACY

### 76\. Privacy structure

```text
privacy/
├── README.md
├── DEPLOYMENT-PRIVACY-CONTRACT.md
│
├── data/
│   ├── data-residency.md
│   ├── persistent-data-boundaries.md
│   └── backup-privacy.md
│
├── telemetry/
│   ├── local-observability.md
│   ├── external-telemetry-policy.md
│   └── sensitive-label-exclusion.md
│
├── logs/
│   ├── financial-data-exclusion.md
│   ├── credential-redaction.md
│   └── diagnostic-retention.md
│
└── verification/
    ├── unexpected-external-connectivity.md
    ├── sensitive-log-content.md
    └── cross-installation-disclosure.md
```

Self-hosted installations must be capable of retaining applicable financial data and telemetry within their approved administrative boundaries.

Compose must not introduce mandatory external telemetry transmission.

Application-level privacy enforcement remains the responsibility of the authoritative application and security components.

### PART XXV — RELEASE AND COMPATIBILITY

### 77\. Release structure

```text
release/
├── README.md
├── DEPLOYMENT-RELEASE-CONTRACT.md
│
├── images/
│   ├── release-image-binding.md
│   ├── immutable-digests.md
│   └── local-image-availability.md
│
├── manifests/
│   ├── deployment-release.schema.json
│   ├── image-set-binding.md
│   └── configuration-revision.md
│
├── upgrades/
│   ├── pre-upgrade-verification.md
│   ├── database-compatibility.md
│   ├── service-upgrade-order.md
│   └── post-upgrade-verification.md
│
└── rollback/
    ├── image-rollback.md
    ├── configuration-rollback.md
    ├── database-compatibility.md
    └── rollback-verification.md
```

### 78\. Compatibility structure

```text
compatibility/
├── README.md
├── COMPATIBILITY-CONTRACT.md
│
├── compose/
│   ├── supported-compose-versions.toml
│   ├── compose-specification.md
│   ├── overlay-compatibility.md
│   └── profile-compatibility.md
│
├── runtimes/
│   ├── docker-compose.md
│   ├── alternative-runtime-evaluation.md
│   └── rootless-execution.md
│
├── hosts/
│   ├── linux.md
│   ├── amd64.md
│   ├── arm64.md
│   └── virtualised-hosts.md
│
├── applications/
│   ├── image-compatibility.md
│   ├── database-compatibility.md
│   └── mixed-version-compatibility.md
│
└── verification/
    ├── supported-environment-matrix.md
    └── compatibility-evidence.md
```

Compose portability must be established through actual execution.

Support for alternative container runtimes or host platforms shall not be claimed solely because they implement parts of the Compose specification.

### PART XXVI — PROPOSED MANIFEST IMPLEMENTATION

### 79\. PostgreSQL binding example

The following is an illustrative target fragment, not an existing or tested repository implementation.

```yaml
services:
  engine:
    image: "${VIMBAI_ENGINE_IMAGE:?Approved image required}"
    environment:
      VIMBAI_API_ADDR: "0.0.0.0:8099"
      VIMBAI_POSTGRES_URL: "${VIMBAI_POSTGRES_URL:?Database required}"
    networks:
      - application
      - database

  worker:
    image: "${VIMBAI_WORKER_IMAGE:?Approved image required}"
    environment:
      VIMBAI_POSTGRES_URL: "${VIMBAI_POSTGRES_URL:?Database required}"
      VIMBAI_WORKER_INTERVAL_SECONDS: "${VIMBAI_WORKER_INTERVAL_SECONDS:-30}"
    networks:
      - database

networks:
  application:
  database:
    internal: true
```

The image-reference variables are proposed Compose interpolation inputs, not verified application environment variables.

The final configuration must account for managed versus external PostgreSQL, secret injection, service-specific networking and actual application requirements.

An internal-only database network may require a different connectivity arrangement when using external PostgreSQL.

### 80\. Production hardening example

```yaml
services:
  engine:
    read_only: true

    cap_drop:
      - ALL

    security_opt:
      - no-new-privileges:true

    tmpfs:
      - /tmp

    restart: unless-stopped
```

This is a proposed hardening fragment.

The existing Rust image and application filesystem requirements must be reconciled before these settings can be enforced without breaking functionality.

### 81\. Proposed offline overlay

```yaml
services:
  engine:
    pull_policy: never

  gateway:
    pull_policy: never

  worker:
    pull_policy: never

  sync:
    pull_policy: never

  web:
    pull_policy: never
```

All enabled services, including the selected database and monitoring services, must receive equivalent offline treatment where applicable.

The final offline configuration must also prevent unintended source builds. A pull policy alone does not establish a complete offline deployment contract.

### PART XXVII — OPERATOR WORKFLOWS

### 82\. Proposed deployment commands

The following commands describe the intended operator experience after the expanded manifests have been implemented and verified.

They are not claims that the proposed files currently exist.

### Development

```bash
docker compose \
  -f infrastructure/compose/compose.yaml \
  -f infrastructure/compose/compose.dev.yaml \
  up --build
```

### Production

```bash
docker compose \
  -f infrastructure/compose/compose.yaml \
  -f infrastructure/compose/compose.production.yaml \
  up -d --no-build
```

### Independent self-hosted installation

```bash
docker compose \
  -p vimbai-installation-a \
  -f infrastructure/compose/compose.yaml \
  -f infrastructure/compose/compose.self-hosted.yaml \
  up -d --no-build
```

### Offline installation

```bash
docker compose \
  -f infrastructure/compose/compose.yaml \
  -f infrastructure/compose/compose.self-hosted.yaml \
  -f infrastructure/compose/compose.offline.yaml \
  up -d --no-build --pull never
```

### Validate rendered configuration

```bash
docker compose \
  -f infrastructure/compose/compose.yaml \
  -f infrastructure/compose/compose.production.yaml \
  config --quiet
```

Rendered configuration must be handled carefully because interpolation can expose sensitive values.

### 83\. Safe operational controls

The standard operator workflow should support starting, stopping, restarting, inspecting, updating, backing up, restoring and retiring an installation.

These operations should be coordinated through XTASK or approved operational tooling where automation is required.

Compose must not introduce a second engineering command framework.

### PART XXVIII — INDEPENDENT VERIFICATION

### 84\. Verification structure

```text
verification/
├── README.md
├── VERIFICATION-CONTRACT.md
│
├── static/
│   ├── yaml-validation.md
│   ├── compose-rendering.md
│   ├── overlay-compatibility.md
│   ├── service-reference-validation.md
│   └── mount-path-validation.md
│
├── security/
│   ├── image-verification.md
│   ├── secret-verification.md
│   ├── privilege-verification.md
│   └── network-exposure.md
│
├── execution/
│   ├── startup-verification.md
│   ├── readiness-verification.md
│   ├── shutdown-verification.md
│   └── restart-verification.md
│
├── persistence/
│   ├── database-identity.md
│   ├── volume-persistence.md
│   └── restoration-verification.md
│
├── isolation/
│   ├── project-isolation.md
│   ├── network-isolation.md
│   └── resource-isolation.md
│
└── evidence/
    ├── deployment-verification.schema.json
    ├── security-verification.schema.json
    ├── recovery-verification.schema.json
    └── release-evidence.schema.json
```

### 85\. Tests structure

```text
tests/
├── README.md
├── TEST-CONTRACT.md
│
├── configuration/
│   ├── base-rendering.md
│   ├── development-rendering.md
│   ├── production-rendering.md
│   ├── offline-rendering.md
│   └── incompatible-overlays.md
│
├── deployment/
│   ├── clean-installation.md
│   ├── repeated-installation.md
│   ├── multiple-installations.md
│   └── external-database.md
│
├── security/
│   ├── missing-secret.md
│   ├── insecure-default.md
│   ├── unexpected-public-port.md
│   ├── excessive-privileges.md
│   └── unapproved-image.md
│
├── database/
│   ├── shared-store.md
│   ├── missing-database.md
│   ├── database-restart.md
│   └── incompatible-schema.md
│
├── lifecycle/
│   ├── startup.md
│   ├── shutdown.md
│   ├── worker-replacement.md
│   └── container-recreation.md
│
├── resilience/
│   ├── engine-failure.md
│   ├── worker-failure.md
│   ├── network-interruption.md
│   ├── resource-exhaustion.md
│   └── host-restart.md
│
├── recovery/
│   ├── backup-verification.md
│   ├── isolated-restoration.md
│   ├── replacement-host.md
│   └── incompatible-rollback.md
│
└── offline/
    ├── local-image-installation.md
    ├── registry-unavailability.md
    └── disconnected-operation.md
```

These files specify Compose-specific test scenarios.

Executable engineering automation should be integrated with XTASK and the existing independent Rust test infrastructure where appropriate.

### 86\. Financial verification integration

| Ledger guarantee | Compose verification responsibility                           |
| ---------------- | ------------------------------------------------------------- |
| Atomicity        | Supply interruption scenarios                                 |
| Consistency      | Execute packaged application verification                     |
| Isolation        | Verify deployment does not undermine authority boundaries     |
| Durability       | Replace containers and verify persistent state                |
| Immutability     | Verify deployment operations do not rewrite financial history |
| Determinism      | Verify compatible execution environments                      |
| Idempotency      | Exercise restart and repeated operation scenarios             |
| Traceability     | Record deployment and release identity                        |
| Recoverability   | Supply controlled recovery environments                       |

Compose shall not independently implement the financial assertions.

Those assertions must remain in Ledger Core, authoritative component tests and `rust/tests/`.

### 87\. Test environment separation

The existing test overlay shall be expanded to distinguish:

| Test mode              | Required environment                            |
| ---------------------- | ----------------------------------------------- |
| Stateless calculations | No persistent database when supported           |
| Database conformance   | Isolated PostgreSQL                             |
| Financial integrity    | Authoritative persistent test environment       |
| Worker integration     | Deterministic one-shot or controlled worker     |
| Synchronisation        | Applicable isolated device and server state     |
| Security               | Restricted synthetic identities and credentials |
| Recovery               | Disposable restoration environment              |
| Performance            | Controlled measured environment                 |

Test containers must not accidentally connect to production databases.

### PART XXIX — BENCHMARKS AND FIXTURES

### 88\. Benchmarks structure

```text
benchmarks/
├── README.md
├── BENCHMARK-CONTRACT.md
│
├── startup/
│   ├── cold-start.md
│   ├── warm-start.md
│   └── readiness-time.md
│
├── resources/
│   ├── idle-memory.md
│   ├── workload-memory.md
│   ├── cpu-consumption.md
│   └── storage-consumption.md
│
├── scaling/
│   ├── engine-replicas.md
│   ├── database-connections.md
│   └── concurrent-workloads.md
│
├── resilience/
│   ├── restart-time.md
│   ├── recovery-time.md
│   └── restoration-time.md
│
└── constrained/
    ├── limited-memory.md
    ├── limited-cpu.md
    └── disconnected-operation.md
```

### 89\. Fixtures structure

```text
fixtures/
├── README.md
│
├── configurations/
│   ├── valid/
│   └── invalid/
│
├── environments/
│   ├── development/
│   ├── testing/
│   ├── production/
│   └── offline/
│
├── secrets/
│   └── synthetic-test-material/
│
├── manifests/
│   ├── compatible/
│   └── incompatible/
│
└── recovery/
    ├── synthetic-backups/
    └── restoration-metadata/
```

Fixtures must never contain real production credentials or user financial records.

Synthetic financial fixtures should reference the authoritative independent test fixtures rather than duplicate them.

### PART XXX — SPECIFICATIONS AND CONTRACTS

### 90\. Machine-readable specifications

```text
specifications/
├── deployment/
│   ├── installation.schema.json
│   ├── deployment-profile.schema.json
│   ├── overlay-combination.schema.json
│   └── deployment-state.schema.json
│
├── services/
│   ├── service-descriptor.schema.json
│   ├── service-dependency.schema.json
│   └── service-configuration.schema.json
│
├── infrastructure/
│   ├── network.schema.json
│   ├── storage.schema.json
│   ├── volume.schema.json
│   └── resource-budget.schema.json
│
├── security/
│   ├── secret-binding.schema.json
│   ├── runtime-control.schema.json
│   └── security-exception.schema.json
│
├── recovery/
│   ├── backup-reference.schema.json
│   ├── restoration-plan.schema.json
│   └── recovery-evidence.schema.json
│
└── release/
    ├── deployment-release.schema.json
    ├── compatibility.schema.json
    └── verification-result.schema.json
```

### 91\. Normative contracts

```text
contracts/
├── COMPOSE-BOUNDARY-CONTRACT.md
├── DEPLOYMENT-CONTRACT.md
├── OVERLAY-CONTRACT.md
├── SERVICE-CONTRACT.md
├── CONFIGURATION-CONTRACT.md
├── ENVIRONMENT-CONTRACT.md
├── PROFILE-CONTRACT.md
├── NETWORK-CONTRACT.md
├── INGRESS-CONTRACT.md
├── COMPOSE-SECURITY-CONTRACT.md
├── SECRET-BINDING-CONTRACT.md
├── INSTALLATION-ISOLATION-CONTRACT.md
├── DATABASE-DEPLOYMENT-CONTRACT.md
├── STORAGE-CONTRACT.md
├── VOLUME-CONTRACT.md
├── RESOURCE-CONTRACT.md
├── DEPLOYMENT-CONCURRENCY-CONTRACT.md
├── HEALTH-CONTRACT.md
├── LIFECYCLE-CONTRACT.md
├── RESILIENCE-CONTRACT.md
├── SCALING-CONTRACT.md
├── FEDERATED-DEPLOYMENT-CONTRACT.md
├── OFFLINE-DEPLOYMENT-CONTRACT.md
├── BACKUP-DEPLOYMENT-CONTRACT.md
├── RESTORATION-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── MIGRATION-CONTRACT.md
├── MAINTENANCE-CONTRACT.md
├── OBSERVABILITY-BINDING-CONTRACT.md
├── DEPLOYMENT-PRIVACY-CONTRACT.md
├── COMPATIBILITY-CONTRACT.md
├── DEPLOYMENT-RELEASE-CONTRACT.md
├── VERIFICATION-CONTRACT.md
├── TEST-CONTRACT.md
└── BENCHMARK-CONTRACT.md
```

Each normative contract shall have one authoritative location.

Subsystem-local contract files should reference these authoritative documents rather than maintain duplicate requirements.

### PART XXXI — EXAMPLES AND RUNBOOKS

### 92\. Examples structure

```text
examples/
├── README.md
├── development/
├── testing/
├── production/
├── self-hosted/
├── offline/
├── constrained/
├── external-database/
├── multiple-installations/
├── observability/
└── recovery/
```

Examples should demonstrate how to combine the authoritative manifests and provide configuration.

They must not introduce separate copies of the complete Compose estate.

### 93\. Operational runbooks

```text
runbooks/
├── README.md
│
├── installation/
│   ├── INSTALL_VIMBAI.md
│   ├── INSTALL_OFFLINE.md
│   ├── INSTALL_SELF_HOSTED.md
│   └── INSTALL_MULTIPLE_INSTANCES.md
│
├── operations/
│   ├── START_INSTALLATION.md
│   ├── STOP_INSTALLATION.md
│   ├── RESTART_SERVICE.md
│   ├── INSPECT_HEALTH.md
│   └── EXPAND_CAPACITY.md
│
├── security/
│   ├── ROTATE_CREDENTIALS.md
│   ├── ROTATE_CERTIFICATES.md
│   ├── COMPROMISED_CONTAINER.md
│   └── UNEXPECTED_NETWORK_EXPOSURE.md
│
├── database/
│   ├── DATABASE_UNAVAILABLE.md
│   ├── MIGRATE_LEGACY_NEO4J.md
│   ├── BACKUP_DATABASE.md
│   └── UPGRADE_DATABASE.md
│
├── recovery/
│   ├── RECOVER_ENGINE.md
│   ├── RECOVER_WORKER.md
│   ├── RECOVER_SYNC.md
│   ├── RECOVER_AFTER_POWER_LOSS.md
│   ├── RESTORE_BACKUP.md
│   └── RECOVER_COMPLETE_HOST_LOSS.md
│
└── maintenance/
    ├── UPDATE_INSTALLATION.md
    ├── ROLLBACK_RELEASE.md
    ├── CLEAN_UNUSED_IMAGES.md
    └── RETIRE_INSTALLATION.md
```

Runbooks must identify prerequisites, operator authority, expected effects, destructive operations, verification and recovery procedures.

### PART XXXII — DOCUMENTATION ARCHITECTURE

### 94\. Comprehensive documentation structure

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
│   ├── SINGLE_HOST_ARCHITECTURE.md
│   ├── SERVICE_TOPOLOGY.md
│   ├── MODULAR_MONOLITH.md
│   ├── OVERLAY_ARCHITECTURE.md
│   ├── NON_DUPLICATION.md
│   └── INSTALLATION_ISOLATION.md
│
├── deployment/
│   ├── DEVELOPMENT.md
│   ├── TESTING.md
│   ├── PRODUCTION.md
│   ├── SELF_HOSTING.md
│   ├── OFFLINE.md
│   ├── AIR_GAPPED.md
│   ├── RESOURCE_CONSTRAINED.md
│   └── FEDERATED_INSTALLATIONS.md
│
├── security/
│   ├── CONTAINER_HARDENING.md
│   ├── SECRET_BINDINGS.md
│   ├── NETWORK_SEGMENTATION.md
│   ├── HOST_SECURITY.md
│   └── INSTALLATION_PRIVACY.md
│
├── operations/
│   ├── STARTUP.md
│   ├── SHUTDOWN.md
│   ├── HEALTH_AND_READINESS.md
│   ├── RESOURCE_GOVERNANCE.md
│   ├── SCALING.md
│   ├── MAINTENANCE.md
│   ├── BACKUP.md
│   ├── RESTORATION.md
│   └── DISASTER_RECOVERY.md
│
├── integration/
│   ├── DOCKER_INTEGRATION.md
│   ├── ENGINE_INTEGRATION.md
│   ├── GATEWAY_INTEGRATION.md
│   ├── WORKER_INTEGRATION.md
│   ├── SYNC_INTEGRATION.md
│   ├── DATABASE_INTEGRATION.md
│   ├── RUNTIME_INTEGRATION.md
│   ├── APPLICATION_INTEGRATION.md
│   ├── SECURITY_INTEGRATION.md
│   ├── MONITORING_INTEGRATION.md
│   ├── KUBERNETES_TRANSITION.md
│   ├── XTASK_INTEGRATION.md
│   └── INDEPENDENT_TESTS_INTEGRATION.md
│
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── EXISTING_FILE_MAPPING.md
│   ├── FINDINGS_REGISTER.md
│   ├── DEPLOYMENT_EVIDENCE.md
│   ├── SECURITY_EVIDENCE.md
│   ├── RECOVERY_EVIDENCE.md
│   └── READINESS_EVIDENCE.md
│
└── components/
    └── [Mirror substantive Compose components and files]
```

### 95\. Per-file documentation requirements

Every substantive file shall identify its purpose, ownership, responsibility boundaries, configuration inputs, outputs, dependencies, consumers, applicable security requirements, persistent state, resource requirements, compatibility, failure behaviour, recovery procedure, verification requirements and acceptance criteria.

The documentation must also distinguish implemented behaviour from proposed behaviour.

The inspected root `AGENTS.md` establishes that infrastructure components are subject to Vimbai's repository-wide engineering constitution.

### PART XXXIII — NORMATIVE INVARIANTS

### 96\. Compose infrastructure invariants

| ID      | Binding requirement                                                          |
| ------- | ---------------------------------------------------------------------------- |
| CMP-001 | Compose shall not implement financial logic                                  |
| CMP-002 | Ledger Core shall remain authoritative                                       |
| CMP-003 | Existing application entry points shall remain authoritative                 |
| CMP-004 | One common service topology shall be maintained                              |
| CMP-005 | Existing four manifests shall be expanded rather than unnecessarily replaced |
| CMP-006 | Overlays shall not duplicate the complete estate                             |
| CMP-007 | New financial domains shall not automatically become containers              |
| CMP-008 | Compose shall not duplicate Docker image construction                        |
| CMP-009 | Compose shall not duplicate Kubernetes orchestration                         |
| CMP-010 | Compose shall not duplicate Runtime scheduling                               |
| CMP-011 | Compose shall not duplicate Database transaction semantics                   |
| CMP-012 | Compose shall not duplicate Security policy decisions                        |
| CMP-013 | Compose shall consume authoritative monitoring configurations                |
| CMP-014 | PostgreSQL deployment policy shall be respected                              |
| CMP-015 | Legacy Neo4j data shall be preserved during migration                        |
| CMP-016 | Missing PostgreSQL configuration shall not silently select another store     |
| CMP-017 | Applicable applications shall connect to the intended deployment database    |
| CMP-018 | Database identity shall be traceable                                         |
| CMP-019 | Production secrets shall not have insecure defaults                          |
| CMP-020 | Secret values shall not be committed to the repository                       |
| CMP-021 | Secret access shall be service-specific                                      |
| CMP-022 | Production images shall have approved immutable identities                   |
| CMP-023 | Production startup shall not unexpectedly build source code                  |
| CMP-024 | Offline startup shall not unexpectedly download images                       |
| CMP-025 | Published network interfaces shall be explicitly authorised                  |
| CMP-026 | Database interfaces shall remain private by default                          |
| CMP-027 | Monitoring interfaces shall remain restricted                                |
| CMP-028 | Container privilege shall be minimised                                       |
| CMP-029 | Host filesystem access shall be restricted                                   |
| CMP-030 | Ordinary application containers shall not access the Docker socket           |
| CMP-031 | Persistent data shall survive container replacement                          |
| CMP-032 | Financial data shall not depend solely on ephemeral storage                  |
| CMP-033 | Destructive volume operations shall require explicit authority               |
| CMP-034 | Resource budgets shall be configurable                                       |
| CMP-035 | Resource budgets shall not become arbitrary business limits                  |
| CMP-036 | Resource enforcement shall be independently verified                         |
| CMP-037 | Health shall distinguish liveness from readiness                             |
| CMP-038 | Worker health shall reflect applicable execution progress                    |
| CMP-039 | Dependency failures shall be observable                                      |
| CMP-040 | Startup ordering shall not substitute for runtime resilience                 |
| CMP-041 | Shutdown shall preserve authoritative recovery requirements                  |
| CMP-042 | Restart shall not intentionally duplicate financial effects                  |
| CMP-043 | Worker scaling shall require concurrency verification                        |
| CMP-044 | Application scaling shall respect database capacity                          |
| CMP-045 | Installation identities shall remain independently configurable              |
| CMP-046 | Independent installations shall have appropriate isolation                   |
| CMP-047 | Container isolation shall not replace Book or tenant isolation               |
| CMP-048 | Shared-host failure limitations shall remain documented                      |
| CMP-049 | Offline installations shall support locally available verified artifacts     |
| CMP-050 | Registry availability shall not be a mandatory runtime dependency            |
| CMP-051 | External connectivity shall be explicitly classified                         |
| CMP-052 | External telemetry shall not be mandatory                                    |
| CMP-053 | Monitoring shall not expose unnecessary financial information                |
| CMP-054 | Backup operations shall use authoritative mechanisms                         |
| CMP-055 | Backups shall have independently verifiable integrity                        |
| CMP-056 | Restoration shall be isolated before activation                              |
| CMP-057 | Recovery shall not blindly repost uncertain transactions                     |
| CMP-058 | Restored installations shall be verified before write-enabled cutover        |
| CMP-059 | Image rollback shall respect database compatibility                          |
| CMP-060 | Migration operations shall preserve financial evidence                       |
| CMP-061 | Test environments shall remain isolated from production                      |
| CMP-062 | Test execution shall terminate deterministically                             |
| CMP-063 | Rendered Compose configurations shall be validated                           |
| CMP-064 | Unsupported overlay combinations shall be refused                            |
| CMP-065 | Missing mandatory verification shall block release approval                  |
| CMP-066 | Performance claims shall require measured evidence                           |
| CMP-067 | Compatibility claims shall require execution evidence                        |
| CMP-068 | Operational tooling shall integrate with existing XTASK responsibilities     |
| CMP-069 | Placeholder configuration shall not satisfy production acceptance            |
| CMP-070 | Compose shall remain replaceable without rewriting Vimbai                    |

### PART XXXIV — IMPLEMENTATION ROADMAP

### 97\. Dependency-first implementation sequence

| Phase | Required implementation                             |
| ----- | --------------------------------------------------- |
| 1     | Complete repository-wide Compose consumer inventory |
| 2     | Reconcile applicable AGENTS instructions and ADRs   |
| 3     | Inspect existing CI infrastructure validation       |
| 4     | Establish baseline Compose rendering and execution  |
| 5     | Reconcile PostgreSQL deployment requirements        |
| 6     | Preserve and plan legacy Neo4j migration            |
| 7     | Reconcile application environment variables         |
| 8     | Reconcile shared database identity                  |
| 9     | Establish authoritative service catalogue           |
| 10    | Establish overlay composition contracts             |
| 11    | Separate development builds from release deployment |
| 12    | Establish production image bindings                 |
| 13    | Establish production configuration validation       |
| 14    | Remove insecure production credential defaults      |
| 15    | Establish secret injection requirements             |
| 16    | Establish service network segmentation              |
| 17    | Reconcile gateway upstream connectivity             |
| 18    | Restrict published ports                            |
| 19    | Establish TLS integration requirements              |
| 20    | Establish container hardening                       |
| 21    | Establish persistent volume contracts               |
| 22    | Establish installation identity                     |
| 23    | Establish multiple-installation isolation           |
| 24    | Establish managed PostgreSQL configuration          |
| 25    | Establish external PostgreSQL configuration         |
| 26    | Establish health and readiness contracts            |
| 27    | Establish worker progress observation               |
| 28    | Establish graceful lifecycle management             |
| 29    | Establish resource budgets                          |
| 30    | Establish restart and recovery verification         |
| 31    | Reconcile monitoring mount paths                    |
| 32    | Reconcile retired Prometheus targets                |
| 33    | Reconcile OpenTelemetry dependencies                |
| 34    | Harden Grafana access                               |
| 35    | Establish offline deployment                        |
| 36    | Establish constrained-resource deployment           |
| 37    | Establish backup bindings                           |
| 38    | Establish isolated restoration                      |
| 39    | Establish complete host recovery                    |
| 40    | Establish controlled maintenance                    |
| 41    | Establish release and rollback compatibility        |
| 42    | Establish replica-scaling verification              |
| 43    | Establish independent financial test integration    |
| 44    | Establish XTASK integration                         |
| 45    | Establish Compose-specific CI gates                 |
| 46    | Measure resource and recovery behaviour             |
| 47    | Complete operational runbooks                       |
| 48    | Complete per-file documentation                     |
| 49    | Conduct independent D4 design review                |
| 50    | Establish production deployment acceptance evidence |

### PART XXXV — D4 DESIGN READINESS

### 98\. Design readiness review

### Compose D4 review checklist

0/25

### 0%

Complete repository and Compose consumer inspection

Applicable AGENTS and ADRs reconciled

Existing manifests preserved

PostgreSQL inconsistency resolved

Legacy Neo4j migration specified

Service ownership established

Overlay contracts completed

Configuration contracts completed

Secret bindings completed

Network isolation specified

Container hardening specified

Persistent storage contracts completed

Multiple-installation isolation specified

Health and readiness contracts completed

Worker lifecycle specified

Resource governance specified

Offline deployment specified

Monitoring inconsistencies resolved

Backup and restoration specified

Disaster recovery specified

Release and rollback specified

Independent verification specified

XTASK and CI integration reconciled

Per-file documentation completed

Acceptance evidence traceable

Manual review aid. Completing the checklist does not independently establish D4 certification.

### 99\. Production acceptance scenarios

| Scenario                                 | Required outcome                             |
| ---------------------------------------- | -------------------------------------------- |
| Clean installation                       | Required services become appropriately ready |
| Missing PostgreSQL URL                   | Persistent deployment refused                |
| Invalid database credentials             | Explicit failure                             |
| Legacy Neo4j configuration               | Migration requirement identified             |
| Missing production secret                | Startup or preflight refused                 |
| Development credential in production     | Verification refused                         |
| Unapproved image                         | Deployment refused                           |
| Invalid overlay combination              | Configuration refused                        |
| Unexpected public database port          | Verification failed                          |
| Engine replacement                       | Persistent state preserved                   |
| Worker interruption                      | Authoritative recovery remains possible      |
| Concurrent worker execution              | No prohibited duplicate effects              |
| Database restart                         | Controlled reconnection or failure           |
| Host power loss                          | Recovery from durable state                  |
| Storage exhaustion                       | Unsafe writes prevented                      |
| Multiple installations                   | Appropriate isolation preserved              |
| Monitoring unavailable                   | Core operation remains available where safe  |
| Registry unavailable                     | Supported local deployment remains operable  |
| Offline installation                     | No unintended external downloads             |
| Backup restoration                       | Independently verified state                 |
| Complete host loss                       | Supported replacement-host recovery          |
| Incompatible image rollback              | Refused                                      |
| Test completion                          | Deterministic termination                    |
| Mandatory financial verification failure | Release approval refused                     |

### PART XXXVI — EXISTING FILE MAPPING

### 100\. Existing file expansion

| Existing file                                        | Required treatment                                      |
| ---------------------------------------------------- | ------------------------------------------------------- |
| compose.yaml                                         | Preserve and reconcile authoritative service topology   |
| compose.dev.yaml                                     | Preserve and update development configuration           |
| compose.test.yaml                                    | Preserve and distinguish stateless and persistent tests |
| compose.observability.yaml                           | Preserve and reconcile monitoring integration           |
| infrastructure/README.md                             | Update authoritative deployment documentation           |
| infrastructure/docker/Dockerfile.rust                | Coordinate image and health contracts                   |
| infrastructure/security/README.md                    | Reconcile database and security claims                  |
| infrastructure/monitoring/prometheus.yml             | Remove retired service targets through owning directory |
| infrastructure/monitoring/otel-collector-config.yaml | Reconcile actual telemetry destinations                 |
| rust/crates/adapters/database/src/choose.rs          | Preserve authoritative PostgreSQL selection             |

No existing working interface shall be removed without compatibility and migration consideration.

### PART XXXVII — EXPECTED IMPACT

### 101\. What the expanded Compose infrastructure will enable

Independent self-hosting

Operate Vimbai on privately controlled infrastructure.

Offline operation

Deploy verified local images without unnecessary internet dependency.

Secure deployment

Restricted networks, privileges and secret access.

Persistent financial infrastructure

Authoritative PostgreSQL connectivity and protected storage.

Independent installations

Multiple separately configured Vimbai environments.

Resilience

Controlled restart, replacement and recovery.

Disaster recovery

Verified restoration onto replacement infrastructure.

Resource efficiency

Configurable deployments without unnecessary services.

### 102\. Who could use the same deployment architecture?

| User or institution        | Possible deployment                                  |
| -------------------------- | ---------------------------------------------------- |
| Individual                 | Local computer or embedded application               |
| Household                  | Private local installation                           |
| Sole trader                | Small self-hosted server                             |
| Transport operator         | Office or depot server                               |
| Small enterprise           | Private single-host deployment                       |
| Manufacturing company      | Dedicated operational server                         |
| Community organisation     | Independent shared installation                      |
| University                 | Institutional server                                 |
| Government department      | Independently controlled infrastructure              |
| International organisation | Multiple sovereign installations                     |
| Large multinational        | Cluster deployment through Kubernetes where required |

The business capabilities remain configurable through Vimbai itself.

Compose should not need separate industry-specific implementations.

### PART XXXVIII — REPOSITORY EVIDENCE AND COMPLETION STATUS

### 103\. Verified repository sources

All the following resources were inspected at commit `0baf90e625229af04178b1ec305f4d1d9709a85c`.

| Repository resource            | Inspection status              |
| ------------------------------ | ------------------------------ |
| infrastructure/compose/        | Complete recursive inventory   |
| compose.yaml                   | Completely read                |
| compose.dev.yaml               | Completely read                |
| compose.test.yaml              | Completely read                |
| compose.observability.yaml     | Completely read                |
| Infrastructure README          | Completely read                |
| Database selector              | Completely read                |
| Rust Dockerfile                | Completely read                |
| Kubernetes engine              | Completely read                |
| Kubernetes worker              | Completely read                |
| Infrastructure Security README | Completely read                |
| Monitoring directory           | Complete recursive inventory   |
| Prometheus configuration       | 3,500 of 3,507 characters read |
| OpenTelemetry configuration    | Completely read                |
| Root AGENTS.md                 | Initial 3,500 characters read  |

### 104\. Completion status

Existing Compose files inspected

### 4/4

Repository findings

### 25

Normative invariants

### 70

Implementation phases

### 50

Proposed normative contracts

### 35

Design review gates

### 25

D4 certification

Pending

### Outstanding work and limitations

All four existing Compose files were completely inspected. The PostgreSQL inconsistency was verified directly against the current database selection implementation.

However, the full repository-wide AGENTS instructions, ADR documents, application startup implementations, CI workflows, open pull requests, gateway configuration and all deployment consumers have not been completely audited during this turn.

The new overlays, directory structures, network topology, PostgreSQL service configuration, backup arrangements and resource settings are proposed architectural decisions. They are not existing implemented capabilities.

Supporting documents have been specified but not individually authored. No repository modifications, Compose builds, configuration rendering, deployment execution or recovery tests were performed.

### PART XXXIX — FINAL ARCHITECTURAL PRINCIPLE

### 105\. Vimbai infrastructure separation

| Directory                       | Fundamental responsibility          |
| ------------------------------- | ----------------------------------- |
| rust/crates/kernel/ledger-core/ | Financial recording authority       |
| rust/crates/                    | Authoritative Vimbai functionality  |
| rust/apps/                      | Application execution entry points  |
| rust/tests/                     | Independent verification            |
| rust/xtask/                     | Engineering automation              |
| infrastructure/docker/          | Build, harden and distribute images |
| infrastructure/compose/         | Coordinate single-host deployments  |
| infrastructure/kubernetes/      | Coordinate cluster deployments      |
| infrastructure/security/        | Govern infrastructure security      |
| infrastructure/monitoring/      | Observe infrastructure behaviour    |

Vimbai Compose should become a comprehensive single-host deployment foundation, not another implementation of Vimbai.

An individual, company, community, government or international organisation should be able to deploy an appropriately configured Vimbai installation without rewriting the financial engine, creating industry-specific containers or surrendering control of its financial infrastructure.

The same authoritative Ledger Core must preserve its financial guarantees regardless of whether Vimbai operates directly on a device, through Compose, within Kubernetes or across independently operated federated installations.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns Compose profile lifecycle.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `infrastructure/compose/compose.yaml:16` (`name: vimbai`): The base Compose configuration declares a project name and a service inventory.

Revision 50 source observation at 2187ba166dcc (blob 67f1e08058c462e8610f32de216456e961d7a5b2): Base, development, test and observability profiles are separate files.
Proposed readiness behavior: Describe which profile is supported for deployment and explicitly reject incompatible backend combinations before effects.

Reconciliation rule: Treat project identity and declared service inventory as static design evidence; the same project name cannot prove running instances, health or qualified store readiness.

# Integration

```text
qualified release inputs and intended environment
   ↓
Compose profile lifecycle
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

File-specific proposed acceptance (NotRun): Parse two mock Compose project snapshots with identical project name and different declared service lists; show separate configuration editions and runtime NotRun.

Proposed acceptance IDs DR01, DR03, DR07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
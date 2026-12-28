**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI KUBERNETES INFRASTRUCTURE

### Comprehensive clustered deployment, orchestration, scalability, security, resilience and sovereign infrastructure design

| Property                     | Specification                                                                |
| ---------------------------- | ---------------------------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                                       |
| Target directory             | infrastructure/kubernetes/                                                   |
| Master design document       | KUBERNETES-DESIGN.md                                                         |
| Normative contract           | KUBERNETES-CONTRACT.md                                                       |
| Architectural classification | Infrastructure orchestration                                                 |
| Development strategy         | Expand and reconcile existing implementation                                 |
| Target design readiness      | D4                                                                           |
| Verified repository commit   | 8aad46673180ea86690d8fabef45ff39a4fc2e4a                                     |
| Operating model              | Self-hosted, distributed, federated and sovereign                            |
| Fundamental requirements     | Security, scalability, resilience, portability, isolation and recoverability |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory structure

I accessed the Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of `infrastructure/kubernetes/` at the commit identified above.

The existing directory contains 14 files and five subdirectories.

```text
infrastructure/kubernetes/
├── base/
│   ├── api-gateway.yaml
│   ├── calculation-api.yaml
│   ├── ingress.yaml
│   ├── kustomization.yaml
│   ├── namespace.yaml
│   ├── network-policies.yaml
│   ├── pod-disruption-budgets.yaml
│   ├── sync-server.yaml
│   ├── tracing.yaml
│   └── worker.yaml
├── overlays/
│   ├── development/
│   │   └── kustomization.yaml
│   ├── production/
│   │   └── kustomization.yaml
│   └── staging/
│       └── kustomization.yaml
└── stripped-path-collisions.json
```

### 2\. Existing file inventory

| File                                    | Size         |
| --------------------------------------- | ------------ |
| base/api-gateway.yaml                   | 2,317 bytes  |
| base/calculation-api.yaml               | 1,301 bytes  |
| base/ingress.yaml                       | 735 bytes    |
| base/kustomization.yaml                 | 1,524 bytes  |
| base/namespace.yaml                     | 895 bytes    |
| base/network-policies.yaml              | 1,308 bytes  |
| base/pod-disruption-budgets.yaml        | 758 bytes    |
| base/sync-server.yaml                   | 1,654 bytes  |
| base/tracing.yaml                       | 3,598 bytes  |
| base/worker.yaml                        | 1,046 bytes  |
| overlays/development/kustomization.yaml | 949 bytes    |
| overlays/production/kustomization.yaml  | 763 bytes    |
| overlays/staging/kustomization.yaml     | 428 bytes    |
| stripped-path-collisions.json           | 320 bytes    |
| Total                                   | 18,696 bytes |

This is an infrastructure configuration component, not currently a Rust crate.

It should remain responsible for Kubernetes deployment and orchestration rather than implementing another application runtime, distributed financial engine, database adapter or ledger.

The existing Kustomize base-and-overlay architecture shall be expanded rather than unnecessarily replaced.

### 3\. Verified existing deployment architecture

I have now read all 14 existing files completely, including the three environment overlays.

The existing Kubernetes architecture explicitly follows Vimbai's consolidated engine architecture.

The comments in `base/kustomization.yaml` establish that every logical service previously deployed independently now operates through the consolidated engine.

| Workload                | Existing image suffix    | Base replicas | Port     |
| ----------------------- | ------------------------ | ------------- | -------- |
| API Gateway             | api-gateway:latest       | 3             | 8081     |
| Consolidated engine     | calculation-api:latest   | 2             | 8099     |
| Synchronisation server  | sync:latest              | 2             | 8099     |
| Worker                  | worker:latest            | 1             | None     |
| Jaeger                  | all-in-one:1.53          | 1             | Multiple |
| OpenTelemetry Collector | collector-contrib:0.96.0 | 1             | Multiple |

PostgreSQL is intentionally external to the base deployment. The engine and worker obtain their database connection through `VIMBAI_POSTGRES_URL`.

This architectural decision must be preserved.

Adding another domain crate must not automatically introduce another Kubernetes Deployment, Service, container image or network endpoint.

### 4\. Verified environment configurations

| Workload    | Development | Staging | Production |
| ----------- | ----------- | ------- | ---------- |
| Engine      | 1           | 1       | 3          |
| Gateway     | 1           | 1       | 3          |
| Sync server | 1           | 1       | 3          |
| Worker      | 1           | 1       | 1          |
| Jaeger      | 1           | 1       | 1          |
| Collector   | 1           | 1       | 1          |

These are declared Deployment replica counts. The existing gateway HorizontalPodAutoscaler can override the gateway replica count because its minimum remains three across the inspected overlays.

### 5\. Existing strengths

The existing architecture already establishes several useful foundations:

* Kustomize base-and-overlay configuration.

* Consolidated application deployment rather than one microservice per domain.

* PostgreSQL as an operator-selected deployment database.

* Separate gateway, engine, synchronisation and worker workloads.

* Default-deny network policies.

* Gateway horizontal autoscaling.

* Pod disruption budgets.

* Environment-specific deployment configurations.

* TLS ingress configuration.

* Resource requests and limits for several workloads.

* Single-replica worker with a `Recreate` deployment strategy.

* A route-collision regression register.

These foundations should be corrected, strengthened and expanded.

### 6\. Verified architectural deficiencies

### 6.1 Missing ServiceAccount

Both the synchronisation server and worker specify:

```yaml
serviceAccountName: vimbai-sa
```

No ServiceAccount named `vimbai-sa` exists within the inspected Kubernetes directory.

Unless separately provisioned, these workloads cannot successfully create their Pods.

The expanded architecture must establish explicit workload identities and least-privilege permissions.

### 6.2 Contradictory secret management

The base Kustomization states that secrets are supplied by operators and are not included in the repository.

However, `base/namespace.yaml` contains an actual Secret resource with placeholder values, including:

```yaml
JWT_SECRET: "CHANGE_ME_IN_PRODUCTION"
```

It also includes a placeholder PostgreSQL connection string.

This is not a verified credential leak, but it is an unsafe deployment configuration because placeholder credentials could be applied directly.

Production deployment must fail validation when required secrets are absent, invalid or still contain placeholder values.

### 6.3 Network policies prevent required communication

The current policies deny all ingress and egress by default.

The only general egress exception permits DNS.

There are no explicit egress permissions for:

* Gateway-to-engine communication.

* Gateway-to-sync communication.

* Engine-to-PostgreSQL communication.

* Worker-to-PostgreSQL communication.

* Application-to-collector communication.

* Collector-to-trace-backend communication.

The gateway also lacks an explicit ingress allowance for the ingress controller.

On a cluster that enforces these NetworkPolicies, the declared application topology cannot communicate as intended without additional policies.

Default-deny must be preserved, but all necessary authorised communication paths must be explicitly established.

### 6.4 Retired RabbitMQ policy

The existing `allow-rabbitmq-access` policy references a RabbitMQ workload that does not exist in the inspected deployment.

This must be reconciled against the authoritative application dependency inventory rather than retained automatically.

### 6.5 Retired accounting-service disruption budget

The existing `accounting-service-pdb` selects:

```yaml
app: accounting-service
```

No corresponding Deployment exists in the inspected directory.

This is inconsistent with the consolidated engine architecture.

### 6.6 Shared disruption budget across unrelated workloads

The `core-services-pdb` selects workloads with `tier: backend`.

This includes the engine, worker and synchronisation server.

A combined minimum of two available Pods does not independently protect the availability of each workload.

Separate disruption budgets should be established where appropriate.

### 6.7 Missing engine resource configuration

The consolidated engine has no declared:

* CPU or memory requests.

* CPU or memory limits.

* Startup probe.

* Readiness probe.

* Liveness probe.

* Explicit container security context.

These omissions prevent reliable scheduling, health-aware routing and resource planning.

### 6.8 Mutable application images

The application workloads reference `:latest`.

The gateway and engine additionally specify `imagePullPolicy: Always`.

Production releases should use verified immutable image digests.

A restarted Pod must not silently run a different application release merely because an image tag has changed.

### 6.9 Conflicting ingress and LoadBalancer exposure

The gateway is exposed through both an Ingress and a `LoadBalancer` Service.

Its Service also exposes the metrics port.

This can create an alternative external access path that bypasses ingress-level TLS or traffic controls, depending on the cluster's networking configuration.

The deployment must establish one intentional public entry architecture and keep metrics private.

### 6.10 Hardcoded deployment identity

The base namespace is labelled `environment: production`.

The collector also sets `deployment.environment` to `production`.

The development and staging overlays do not correct these values.

Environment identity must come from the actual installation configuration.

### 6.11 Hardcoded ingress identity

The base Ingress references:

```text
api.vimbai.com
letsencrypt-prod
nginx
```

This prevents the base configuration from being genuinely installation-neutral.

Independent operators must be able to deploy Vimbai under their own domains, certificate authorities and supported ingress implementations.

### 6.12 Hardcoded request-size and traffic settings

The ingress configuration specifies a `10m` proxy body size and rate-related annotations.

The gateway specifies 100 requests per second and a burst of 200.

These are existing infrastructure defaults, not verified universal capacity requirements.

They must become configurable and reconciled with document uploads, streaming, multimodal processing and actual gateway capabilities.

The validity and effectiveness of the ingress annotations must also be verified against the selected ingress controller.

### 6.13 Autoscaling conflicts with environment overlays

Development and staging declare one gateway replica, but the base HPA requires at least three.

The overlays must explicitly reconcile autoscaling configuration.

A development installation should not unexpectedly scale to production-like resource consumption.

### 6.14 Unconsumed generated configuration

The base generates `vimbai-config`, and the overlays change its logging settings.

However, the inspected application Deployments do not reference that ConfigMap.

Consequently, those generated settings are not demonstrated to affect the application workloads.

### 6.15 Collector configuration is not mounted

The tracing manifest defines `otel-collector-config`, but the collector Deployment does not mount that ConfigMap or explicitly select its configuration file.

The configured telemetry pipeline is therefore not demonstrated to be the effective running configuration.

### 6.16 Inconsistent trace export endpoint

The collector references:

```text
jaeger:14250
```

The declared Jaeger Service exposes ports 16686, 4317 and 4318, but not 14250.

The exporter, receiver, Service and collector version must be reconciled.

### 6.17 Unverified collector health endpoint

The collector readiness probe references port 13133.

The supplied collector configuration does not define or activate a health-check extension.

The readiness endpoint must be explicitly established and verified.

### 6.18 Monitoring is unnecessarily mandatory

The base includes `tracing.yaml`, causing Jaeger and the collector to be deployed across all three environments.

Observability infrastructure should be selected according to installation capability and resources.

It must not become a mandatory dependency of core financial operation.

### 6.19 Missing workload security controls

The inspected manifests do not explicitly establish workload-level:

* Non-root execution.

* Linux capability restrictions.

* Seccomp configuration.

* Privilege-escalation restrictions.

* ServiceAccount token mounting restrictions.

* Read-only root filesystems where supported.

* Pod Security admission requirements.

These controls must be reconciled with actual container image compatibility and the Infrastructure Security contract.

### 6.20 Worker replica safety is not independently established

The worker manifest states that its work-claim mechanism is safe and uses `Recreate` to avoid overlapping rollout replicas.

That is a useful deployment precaution.

However, a Kubernetes replica count of one does not independently guarantee exactly-once execution, particularly during node partitions, forced deletion or uncertain process termination.

Worker correctness must remain enforced by the authoritative runtime, automation and persistence mechanisms.

### 6.21 Missing recovery deployment contracts

The inspected directory does not contain explicit backup orchestration, restoration procedures, database migration jobs, persistent-volume recovery requirements or disaster recovery configurations.

The external database architecture means these capabilities require clear operator and infrastructure integration contracts rather than a compulsory database deployment.

### 7\. Findings register

| ID       | Finding                                                 | Priority |
| -------- | ------------------------------------------------------- | -------- |
| K8S-F001 | Missing ServiceAccount declaration                      | Critical |
| K8S-F002 | Deployable placeholder credentials                      | Critical |
| K8S-F003 | Required network communication blocked                  | Critical |
| K8S-F004 | Retired RabbitMQ policy                                 | High     |
| K8S-F005 | Retired accounting-service PDB                          | High     |
| K8S-F006 | Shared disruption budget across workloads               | High     |
| K8S-F007 | Engine probes and resource controls absent              | High     |
| K8S-F008 | Mutable application images                              | High     |
| K8S-F009 | Potential alternative public gateway exposure           | High     |
| K8S-F010 | Metrics exposed through gateway LoadBalancer            | High     |
| K8S-F011 | Incorrect environment identity                          | High     |
| K8S-F012 | Hardcoded public domain and ingress dependencies        | High     |
| K8S-F013 | Fixed traffic settings require reconciliation           | Medium   |
| K8S-F014 | HPA conflicts with environment replicas                 | High     |
| K8S-F015 | Generated ConfigMap not consumed                        | High     |
| K8S-F016 | Collector ConfigMap not mounted                         | High     |
| K8S-F017 | Inconsistent Jaeger export endpoint                     | High     |
| K8S-F018 | Unverified collector health endpoint                    | High     |
| K8S-F019 | Mandatory tracing infrastructure                        | Medium   |
| K8S-F020 | Missing explicit workload hardening                     | High     |
| K8S-F021 | Worker correctness depends on unverified claim contract | High     |
| K8S-F022 | Missing explicit recovery deployment contracts          | High     |

The priorities are proposed engineering assessments. These findings arise from static manifest inspection, not a running-cluster penetration test or deployment exercise.

### 8\. Cross-component repository findings

I also inspected related application source files, database selection, deployment verification tooling and the repository governance document.

### 8.1 Authoritative database selection

The database selector in:

```text
rust/crates/adapters/database/src/choose.rs
```

Explicitly establishes PostgreSQL as the deployment database under ADR-007.

There is no automatic fallback to another database.

Kubernetes must therefore preserve the following architecture:

* PostgreSQL for deployed application workloads.

* SQLite for applicable local-runtime operations.

* Legacy database migration through the authoritative migration tooling.

* Operator-controlled database infrastructure.

The existing Compose configuration still references Neo4j. This is a cross-infrastructure inconsistency requiring reconciliation, not a reason to reintroduce Neo4j into Kubernetes.

### 8.2 Synchronisation server storage

The synchronisation server source contains local store-file configuration, while the Kubernetes manifest declares two or three synchronisation replicas without persistent volumes or an explicit PostgreSQL connection.

The actual persistence path used by the synchronisation handlers requires further verification.

Multiple synchronisation replicas must not maintain divergent authoritative records in independent ephemeral files.

Horizontal scaling of synchronisation shall be conditional on verified shared-state or partitioned-state correctness.

### 8.3 Engine execution capacity

The engine source supports:

```text
VIMBAI_API_ADDR
VIMBAI_API_WORKERS
```

It also loads application execution limits from environment configuration.

Kubernetes resource allocation must be reconciled with these runtime settings.

Increasing Pod replicas without coordinating worker threads, database connections, request concurrency and memory consumption can reduce performance rather than improve it.

### 8.4 Graceful termination

The inspected engine entry point uses `axum::serve` without an explicit graceful-shutdown handler.

Kubernetes termination grace periods alone cannot establish graceful application termination.

The owning application must implement the required shutdown behaviour, while Kubernetes supplies the corresponding lifecycle configuration.

### 8.5 Existing deployment verification

The repository already contains:

```text
rust/xtask/src/deploy.rs
```

This module checks that deployment workflows use the central deployment script rather than restarting only a hardcoded workload.

Its comments establish an existing problem with mutable image tags: applying unchanged Deployment specifications does not necessarily initiate a rollout.

The Kubernetes design must integrate with this existing verification mechanism rather than introduce competing deployment automation.

### 8.6 Repository governance

The inspected opening sections of `AGENTS.md` establish financial correctness, architectural consistency, privacy, security, offline-first operation, explicit ownership, reproducibility, configurable deployment, resource awareness, portability and resilience as fundamental engineering principles.

These requirements govern Kubernetes infrastructure as well as application code.

### PART II — PURPOSE AND RESPONSIBILITY

### 9\. Fundamental purpose

The `infrastructure/kubernetes/` component shall provide Vimbai with a comprehensive, secure, scalable and independently deployable Kubernetes orchestration architecture.

Its responsibilities shall include:

* Workload deployment and lifecycle management.

* Container scheduling and resource allocation.

* Service discovery and network connectivity.

* Infrastructure isolation and workload identities.

* Configuration and secret bindings.

* Horizontal and vertical scaling.

* High availability and disruption management.

* Persistent storage integration.

* Database connectivity.

* Deployment upgrades and compatibility.

* Backup and disaster recovery orchestration.

* Multi-cluster and geographically distributed deployments.

* Monitoring deployment integration.

* Air-gapped and sovereign operation.

* Infrastructure verification and operational evidence.

Kubernetes shall remain optional. Vimbai must not require Kubernetes to operate on a mobile device, desktop computer or independently hosted local installation.

### 10\. Architectural position

Clients and independently operated devices

Mobile · Desktop · Web · External integrations

Authorised ingress and TLS termination

Gateway replicas

Routing and application access boundary

Engine

Application replicas

Sync

Device synchronisation

Worker

Scheduled execution

Authoritative PostgreSQL deployment store

Operator-managed persistence and recovery

Kubernetes orchestration

Optional observability

Infrastructure security

Recovery infrastructure

Target architecture. Synchronisation persistence and routing bindings require source-level reconciliation before deployment.

### 11\. Non-duplication boundaries

| Component               | Authoritative responsibility            | Kubernetes responsibility                 |
| ----------------------- | --------------------------------------- | ----------------------------------------- |
| Ledger Core             | Financial recording integrity           | Deploy workloads containing the ledger    |
| Ledger Services         | Ledger-derived operations               | Provide execution infrastructure          |
| Accounting              | Financial recognition and treatment     | Allocate application resources            |
| Application             | Use-case orchestration                  | Manage application processes              |
| Runtime                 | Execution, scheduling and concurrency   | Schedule and manage containers            |
| Database                | Persistence and transaction correctness | Configure database connectivity           |
| Security                | Application security decisions          | Deploy protected workloads                |
| Identity                | Authentication and identity             | Bind infrastructure workload identities   |
| RBAC and ABAC           | Application access decisions            | Kubernetes API permissions only           |
| Tenancy                 | Organisation and Book isolation         | Infrastructure isolation                  |
| Offline Sync            | Synchronisation semantics               | Deploy synchronisation workloads          |
| Events                  | Application event delivery              | Provide supporting infrastructure         |
| Automation              | Business automation                     | Deploy automation execution workloads     |
| Documents               | Document lifecycle                      | Bind appropriate storage resources        |
| Cache                   | Application caching                     | Deploy optional cache infrastructure      |
| Monitoring              | Telemetry and operational observation   | Deploy monitoring components              |
| Infrastructure Security | Infrastructure protection requirements  | Apply Kubernetes-specific controls        |
| Docker                  | Container image construction            | Consume verified images                   |
| Compose                 | Single-host deployment                  | Clustered deployment                      |
| XTASK                   | Repository verification and automation  | Supply Kubernetes validation inputs       |
| CI/CD                   | Release pipeline execution              | Supply deployment manifests and contracts |

### 12\. Fundamental orchestration principle

Kubernetes shall manage where and how Vimbai executes, not determine whether a financial operation is correct.

Kubernetes replicas, readiness probes, container restarts, leases and rolling updates cannot independently guarantee financial atomicity, isolation, durability, immutability or idempotency.

Those guarantees remain with their authoritative components.

### PART III — COMPREHENSIVE DIRECTORY STRUCTURE

### 13\. Proposed expanded root structure

```text
infrastructure/kubernetes/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── KUBERNETES-DESIGN.md
├── KUBERNETES-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── DEPLOYMENT-ARCHITECTURE.md
├── stripped-path-collisions.json
│
├── base/
├── overlays/
├── components/
├── governance/
├── architecture/
├── capabilities/
├── compatibility/
├── configuration/
├── prerequisites/
├── namespaces/
├── workloads/
├── scheduling/
├── resources/
├── autoscaling/
├── lifecycle/
├── health/
├── availability/
├── disruption/
├── networking/
├── ingress/
├── discovery/
├── identity/
├── access_control/
├── security/
├── secrets/
├── certificates/
├── tenancy/
├── isolation/
├── storage/
├── database/
├── migration/
├── jobs/
├── worker/
├── synchronisation/
├── concurrency/
├── distributed/
├── multi_cluster/
├── federation/
├── edge/
├── offline/
├── air_gapped/
├── sovereignty/
├── observability/
├── performance/
├── capacity/
├── cost/
├── images/
├── supply_chain/
├── release/
├── deployment/
├── upgrades/
├── rollback/
├── backup/
├── restoration/
├── disaster_recovery/
├── continuity/
├── maintenance/
├── diagnostics/
├── incidents/
├── integrations/
├── policies/
├── specifications/
├── contracts/
├── evidence/
├── verification/
├── tests/
├── benchmarks/
├── fixtures/
├── examples/
├── runbooks/
└── docs/
```

The proposed structure separates executable Kubernetes manifests, reusable deployment components, normative specifications and operational documentation.

It must not result in multiple independently maintained definitions of the same Kubernetes resource.

### PART IV — EXISTING BASE EXPANSION

### 14\. Expanded base directory

```text
base/
├── kustomization.yaml
├── namespace.yaml
├── api-gateway.yaml
├── calculation-api.yaml
├── sync-server.yaml
├── worker.yaml
├── ingress.yaml
├── network-policies.yaml
├── pod-disruption-budgets.yaml
├── tracing.yaml
│
├── configuration/
│   ├── kustomization.yaml
│   ├── application-config.yaml
│   └── deployment-identity.yaml
├── identities/
│   ├── kustomization.yaml
│   ├── engine-service-account.yaml
│   ├── gateway-service-account.yaml
│   ├── sync-service-account.yaml
│   └── worker-service-account.yaml
├── networking/
│   ├── kustomization.yaml
│   ├── default-deny.yaml
│   ├── dns-egress.yaml
│   ├── gateway-to-engine.yaml
│   └── gateway-to-sync.yaml
├── availability/
│   ├── kustomization.yaml
│   ├── engine-pdb.yaml
│   ├── gateway-pdb.yaml
│   └── sync-pdb.yaml
└── security/
    ├── kustomization.yaml
    └── namespace-security-labels.yaml
```

The existing combined files shall initially remain in place while their consumers are reconciled.

Where a resource is extracted into a dedicated file, the original definition must be removed from the rendered resource graph.

For example, `network-policies.yaml` and `networking/default-deny.yaml` must not both independently define the same NetworkPolicy.

### 15\. Base deployment responsibilities

The base shall establish the minimum portable application topology.

It shall not require:

* A particular cloud provider.

* A particular public domain.

* A specific certificate authority.

* Mandatory external telemetry.

* A compulsory ingress controller.

* A compulsory PostgreSQL operator.

* Mandatory external secret-management services.

* A particular storage vendor.

Installation-specific capabilities shall be selected through overlays and reusable components.

### PART V — ENVIRONMENT OVERLAYS

### 16\. Expanded existing overlays

```text
overlays/
├── development/
│   ├── kustomization.yaml
│   ├── configuration/
│   │   └── environment.yaml
│   ├── patches/
│   │   ├── replicas.yaml
│   │   ├── resources.yaml
│   │   ├── image-policy.yaml
│   │   └── logging.yaml
│   └── README.md
├── staging/
│   ├── kustomization.yaml
│   ├── configuration/
│   │   └── environment.yaml
│   ├── patches/
│   │   ├── replicas.yaml
│   │   ├── resources.yaml
│   │   └── logging.yaml
│   └── README.md
├── production/
│   ├── kustomization.yaml
│   ├── configuration/
│   │   └── environment.yaml
│   ├── patches/
│   │   ├── replicas.yaml
│   │   ├── resources.yaml
│   │   ├── availability.yaml
│   │   └── security.yaml
│   └── README.md
├── testing/
│   ├── kustomization.yaml
│   └── README.md
├── air-gapped/
│   ├── kustomization.yaml
│   └── README.md
└── constrained/
    ├── kustomization.yaml
    └── README.md
```

### 17\. Overlay composition requirements

| Environment | Primary purpose                                 |
| ----------- | ----------------------------------------------- |
| Development | Local engineering and integration               |
| Testing     | Isolated automated verification                 |
| Staging     | Release compatibility and operational rehearsal |
| Production  | Authorised operational deployment               |
| Air-gapped  | Disconnected infrastructure                     |
| Constrained | Limited compute, memory, storage or energy      |

These are deployment configurations, not business classifications.

A production deployment may be small, and a testing deployment may be large.

Environment names must not determine universal resource limits.

### PART VI — REUSABLE KUSTOMIZE COMPONENTS

### 18\. Components structure

```text
components/
├── ingress/
│   ├── nginx/
│   │   ├── kustomization.yaml
│   │   └── ingress.yaml
│   ├── gateway-api/
│   │   ├── kustomization.yaml
│   │   └── routes.yaml
│   └── private-access/
│       └── kustomization.yaml
├── autoscaling/
│   ├── gateway/
│   │   ├── kustomization.yaml
│   │   └── hpa.yaml
│   ├── engine/
│   │   ├── kustomization.yaml
│   │   └── hpa.yaml
│   └── sync/
│       ├── kustomization.yaml
│       └── hpa.yaml
├── availability/
│   ├── multi-node/
│   │   └── kustomization.yaml
│   └── multi-zone/
│       └── kustomization.yaml
├── database/
│   ├── external-postgresql/
│   │   └── kustomization.yaml
│   └── operator-managed-postgresql/
│       └── kustomization.yaml
├── observability/
│   ├── metrics/
│   │   └── kustomization.yaml
│   ├── tracing/
│   │   └── kustomization.yaml
│   └── logging/
│       └── kustomization.yaml
├── security/
│   ├── restricted-pods/
│   │   └── kustomization.yaml
│   └── network-isolation/
│       └── kustomization.yaml
└── storage/
    ├── persistent-storage/
    │   └── kustomization.yaml
    └── object-storage-binding/
        └── kustomization.yaml
```

Optional components must declare their prerequisites, compatibility and resource requirements.

Their actual manifest ownership shall be canonical: the component must reference or compose the relevant authoritative resources rather than copy them.

### PART VII — GOVERNANCE AND ARCHITECTURE

### 19\. Governance structure

```text
governance/
├── ownership/
│   ├── cluster-ownership.md
│   ├── workload-ownership.md
│   └── deployment-ownership.md
├── authority/
│   ├── cluster-administration.md
│   ├── installation-administration.md
│   └── delegated-operations.md
├── changes/
│   ├── manifest-change.md
│   ├── configuration-change.md
│   └── infrastructure-change.md
└── review/
    ├── deployment-review.md
    ├── security-review.md
    └── architecture-review.md
```

### 20\. Architecture structure

```text
architecture/
├── topology/
│   ├── consolidated-engine.md
│   ├── single-cluster.md
│   ├── multi-cluster.md
│   └── independent-installations.md
├── boundaries/
│   ├── workload-boundaries.md
│   ├── network-boundaries.md
│   ├── persistence-boundaries.md
│   └── financial-boundaries.md
├── deployment/
│   ├── single-node.md
│   ├── multi-node.md
│   ├── multi-zone.md
│   └── disconnected-cluster.md
└── diagrams/
    ├── workload-topology.svg
    ├── network-topology.svg
    └── failure-domains.svg
```

### 21\. Extensibility architecture

Adding another financial or operational domain shall normally follow this process:

```text
New domain crate
       │
       ▼
Authoritative application registration
       │
       ▼
Consolidated engine build
       │
       ▼
Verified immutable container image
       │
       ▼
Existing Kubernetes engine Deployment
       │
       ▼
Existing gateway and application routes
```

A separate Deployment is justified only when an approved architectural decision establishes an independent execution boundary.

### PART VIII — CAPABILITIES AND COMPATIBILITY

### 22\. Capabilities structure

```text
capabilities/
├── cluster/
│   ├── kubernetes-api.md
│   ├── node-capabilities.md
│   └── scheduling-capabilities.md
├── networking/
│   ├── network-policy-support.md
│   ├── ingress-support.md
│   └── dns-support.md
├── storage/
│   ├── persistent-volume-support.md
│   ├── snapshot-support.md
│   └── storage-expansion.md
├── scaling/
│   ├── resource-metrics.md
│   ├── custom-metrics.md
│   └── node-scaling.md
└── verification/
    ├── required-capabilities.md
    ├── optional-capabilities.md
    └── unsupported-capabilities.md
```

### 23\. Compatibility structure

```text
compatibility/
├── kubernetes/
│   ├── supported-versions.toml
│   ├── api-compatibility.md
│   └── deprecated-apis.md
├── kustomize/
│   ├── supported-versions.toml
│   └── rendering-compatibility.md
├── platforms/
│   ├── self-managed.md
│   ├── managed-kubernetes.md
│   ├── lightweight-kubernetes.md
│   └── bare-metal.md
├── architectures/
│   ├── amd64.md
│   ├── arm64.md
│   └── additional-architectures.md
└── providers/
    ├── networking.md
    ├── storage.md
    └── load-balancing.md
```

Supported versions shall be established through actual compatibility testing rather than arbitrary version declarations.

### PART IX — CONFIGURATION AND PREREQUISITES

### 24\. Configuration structure

```text
configuration/
├── defaults/
│   ├── resources.yaml
│   ├── replicas.yaml
│   ├── timeouts.yaml
│   └── lifecycle.yaml
├── installation/
│   ├── installation-identity.md
│   ├── environment-identity.md
│   ├── domain-configuration.md
│   └── cluster-identity.md
├── application/
│   ├── engine-settings.md
│   ├── gateway-settings.md
│   ├── worker-settings.md
│   └── sync-settings.md
├── resolution/
│   ├── configuration-precedence.md
│   ├── effective-configuration.md
│   └── configuration-drift.md
└── validation/
    ├── configuration.schema.json
    ├── required-settings.md
    └── invalid-settings.md
```

Application environment variable definitions shall remain authoritative in their owning application components.

Kubernetes shall bind those settings without creating another application configuration system.

### 25\. Prerequisites structure

```text
prerequisites/
├── cluster/
│   ├── cluster-access.md
│   ├── api-discovery.md
│   └── node-readiness.md
├── networking/
│   ├── network-policy-enforcement.md
│   ├── dns-resolution.md
│   └── external-connectivity.md
├── persistence/
│   ├── database-readiness.md
│   ├── storage-readiness.md
│   └── recovery-readiness.md
├── security/
│   ├── secret-readiness.md
│   ├── certificate-readiness.md
│   └── image-verification.md
└── verification/
    ├── preflight-contract.md
    └── prerequisite-evidence.md
```

Deployment must not proceed when mandatory prerequisites are missing.

Optional capability failures shall be reported separately.

### PART X — NAMESPACES AND WORKLOADS

### 26\. Namespaces structure

```text
namespaces/
├── model/
│   ├── namespace-identity.md
│   ├── installation-namespaces.md
│   └── environment-namespaces.md
├── protection/
│   ├── namespace-security.md
│   ├── namespace-networking.md
│   └── namespace-resource-isolation.md
└── lifecycle/
    ├── namespace-creation.md
    ├── namespace-maintenance.md
    └── namespace-retirement.md
```

A Kubernetes namespace must not automatically be equated with a Vimbai organisation or Book.

Application tenancy and infrastructure tenancy are different boundaries.

### 27\. Workloads structure

```text
workloads/
├── engine/
│   ├── deployment-contract.md
│   ├── resource-contract.md
│   ├── health-contract.md
│   ├── persistence-contract.md
│   └── scaling-contract.md
├── gateway/
│   ├── deployment-contract.md
│   ├── routing-contract.md
│   ├── exposure-contract.md
│   └── scaling-contract.md
├── sync/
│   ├── deployment-contract.md
│   ├── persistence-contract.md
│   ├── connection-contract.md
│   └── scaling-contract.md
├── worker/
│   ├── deployment-contract.md
│   ├── execution-contract.md
│   ├── claim-contract.md
│   └── shutdown-contract.md
└── optional/
    ├── monitoring-workloads.md
    ├── maintenance-workloads.md
    └── migration-workloads.md
```

### 28\. Workload classification

| Workload             | Kubernetes resource                            | Scaling policy                              |
| -------------------- | ---------------------------------------------- | ------------------------------------------- |
| Engine               | Deployment                                     | Conditional horizontal scaling              |
| Gateway              | Deployment                                     | Horizontal scaling                          |
| Sync server          | Deployment                                     | Conditional on persistence correctness      |
| Worker               | Deployment                                     | Singleton initially; verified scaling later |
| Migration operation  | Job                                            | Explicit controlled execution               |
| Backup operation     | Job or CronJob                                 | Operator-authorised scheduling              |
| Host telemetry agent | Optional DaemonSet                             | Node-based                                  |
| Monitoring collector | Optional Deployment or DaemonSet               | Capability-dependent                        |
| Database             | External or optional operator-managed resource | Database-specific                           |

StatefulSets shall be introduced only where stable identity and persistent storage semantics are actually required.

### PART XI — SCHEDULING AND RESOURCE MANAGEMENT

### 29\. Scheduling structure

```text
scheduling/
├── placement/
│   ├── node-selection.md
│   ├── node-affinity.md
│   ├── pod-affinity.md
│   └── pod-anti-affinity.md
├── topology/
│   ├── node-spreading.md
│   ├── zone-spreading.md
│   └── failure-domain-placement.md
├── constraints/
│   ├── taints-and-tolerations.md
│   ├── hardware-capabilities.md
│   └── storage-locality.md
└── priorities/
    ├── workload-priority.md
    ├── preemption-policy.md
    └── critical-workload-protection.md
```

### 30\. Resources structure

```text
resources/
├── compute/
│   ├── cpu-requests.md
│   ├── cpu-limits.md
│   └── cpu-throttling.md
├── memory/
│   ├── memory-requests.md
│   ├── memory-limits.md
│   └── memory-pressure.md
├── storage/
│   ├── ephemeral-storage.md
│   ├── persistent-storage.md
│   └── temporary-storage.md
├── quotas/
│   ├── resource-quota.yaml
│   ├── limit-range.yaml
│   └── quota-applicability.md
└── verification/
    ├── resource-fit.md
    ├── resource-exhaustion.md
    └── resource-isolation.md
```

Infrastructure resource limits are necessary to protect shared systems.

They must be configurable deployment controls, not hardcoded limits on the number of financial records, organisations, Books or transactions that Vimbai can support.

### 31\. Resource-aware deployment estimator

### Engine resource request estimator

Engine replicas

3

CPU requested per replica

500m

Memory requested per replica

512 MiB

Total requested CPU

### 1.50 cores

Total requested memory

### 1.50 GiB

Illustrative engine-only estimate. Excludes gateway, sync, worker, database, monitoring and Kubernetes overhead.

### PART XII — AUTOSCALING

### 32\. Autoscaling structure

```text
autoscaling/
├── horizontal/
│   ├── engine-scaling.md
│   ├── gateway-scaling.md
│   ├── sync-scaling.md
│   └── worker-scaling.md
├── vertical/
│   ├── resource-recommendations.md
│   ├── resize-compatibility.md
│   └── restart-impact.md
├── cluster/
│   ├── node-capacity.md
│   ├── node-expansion.md
│   └── node-contraction.md
├── signals/
│   ├── cpu-utilisation.md
│   ├── memory-utilisation.md
│   ├── request-concurrency.md
│   ├── queue-depth.md
│   └── database-saturation.md
├── policies/
│   ├── scale-up.md
│   ├── scale-down.md
│   ├── stabilisation.md
│   └── capacity-ceilings.md
└── verification/
    ├── scaling-correctness.md
    ├── scaling-stability.md
    └── scaling-under-contention.md
```

### 33\. Scaling safeguards

Autoscaling must consider:

* Actual application throughput.

* Database connection capacity.

* Database contention.

* Request concurrency.

* Available cluster resources.

* Memory pressure.

* Queue age and backlog.

* Workload-specific correctness constraints.

CPU utilisation alone is insufficient to determine whether additional engine replicas are beneficial.

### 34\. Database-aware scaling

For an installation with multiple application workloads, the total configured connection demand must remain within the applicable database connection budget.

C_{\\text{total}} =
\\sum_{i=1}^{n} R_i P_i + C_{\\text{reserved}}

Where is the workload replica count and is its maximum connection pool allocation.

### Database connection capacity

Engine replicas

6

Connections per engine replica

10

Database connection capacity

100

Other workloads and reserved connections

30

Potential connection demand

### 90 / 100

Remaining capacity

### 10

Within the selected connection budget.Illustrative maximum-demand calculation, not a measured Vimbai workload.

Autoscaling shall not be permitted to exhaust the authoritative database merely because additional Kubernetes compute capacity exists.

### PART XIII — LIFECYCLE AND HEALTH

### 35\. Lifecycle structure

```text
lifecycle/
├── startup/
│   ├── initialisation.md
│   ├── dependency-readiness.md
│   └── startup-timeout.md
├── execution/
│   ├── normal-operation.md
│   ├── degraded-operation.md
│   └── workload-replacement.md
├── termination/
│   ├── termination-signal.md
│   ├── request-draining.md
│   ├── worker-draining.md
│   ├── connection-release.md
│   └── termination-grace-period.md
└── verification/
    ├── interrupted-startup.md
    ├── graceful-termination.md
    └── forced-termination.md
```

### 36\. Graceful termination model

Termination requested

Kubernetes begins workload termination

Readiness withdrawn

New requests stop being directed to the terminating Pod

Drain execution

Application completes or safely interrupts accepted work

Resolve outcomes

Authoritative components resolve committed or uncertain operations

Release resources

Close connections and release applicable execution claims

Process termination

Workload exits within its configured termination budget

Forced termination must remain recoverable even when graceful termination cannot complete.

### 37\. Health structure

```text
health/
├── probes/
│   ├── startup-probe.md
│   ├── liveness-probe.md
│   └── readiness-probe.md
├── applications/
│   ├── engine-health.md
│   ├── gateway-health.md
│   ├── sync-health.md
│   └── worker-health.md
├── dependencies/
│   ├── database-readiness.md
│   ├── storage-readiness.md
│   └── network-readiness.md
└── verification/
    ├── false-readiness.md
    ├── restart-loop.md
    └── dependency-interruption.md
```

A database outage should not necessarily cause every application Pod to restart continuously.

Liveness shall identify a process requiring replacement. Readiness shall identify whether it can accept applicable work.

### PART XIV — HIGH AVAILABILITY AND DISRUPTION

### 38\. Availability structure

```text
availability/
├── workloads/
│   ├── engine-availability.md
│   ├── gateway-availability.md
│   ├── sync-availability.md
│   └── worker-availability.md
├── failure_domains/
│   ├── pod-failure.md
│   ├── node-failure.md
│   ├── zone-failure.md
│   └── cluster-failure.md
├── redundancy/
│   ├── replica-distribution.md
│   ├── dependency-redundancy.md
│   └── database-availability.md
└── verification/
    ├── replica-loss.md
    ├── node-loss.md
    └── partial-outage.md
```

### 39\. Disruption structure

```text
disruption/
├── voluntary/
│   ├── pod-disruption-budget.md
│   ├── node-drain.md
│   └── planned-maintenance.md
├── involuntary/
│   ├── node-failure.md
│   ├── resource-eviction.md
│   └── infrastructure-interruption.md
├── workloads/
│   ├── engine-disruption.md
│   ├── gateway-disruption.md
│   ├── sync-disruption.md
│   └── singleton-worker-disruption.md
└── verification/
    ├── disruption-budget-validation.md
    └── maintenance-availability.md
```

### 40\. Multi-node deployment architecture

Authorised cluster ingress

Node A

Gateway

Engine

Sync

Node B

Gateway

Engine

Sync

Node C

Gateway

Engine

Sync

Authoritative database infrastructure

Independent persistence, replication and recovery policies

Illustrative placement across three nodes. Actual placement and redundancy depend on cluster resources and verified workload contracts.

Pod disruption budgets protect against applicable voluntary evictions. They do not guarantee availability during hardware failures, network partitions or every type of deployment disruption.

### PART XV — NETWORKING

### 41\. Networking structure

```text
networking/
├── architecture/
│   ├── network-topology.md
│   ├── communication-boundaries.md
│   └── network-policy-model.md
├── services/
│   ├── internal-services.md
│   ├── external-services.md
│   └── service-port-contract.md
├── policies/
│   ├── default-deny/
│   │   └── default-deny.yaml
│   ├── application/
│   │   ├── gateway-engine.yaml
│   │   └── gateway-sync.yaml
│   ├── database/
│   │   └── authorised-database-egress.yaml
│   ├── infrastructure/
│   │   ├── dns-egress.yaml
│   │   └── ingress-controller-access.yaml
│   └── observability/
│       └── telemetry-access.yaml
├── transport/
│   ├── tcp-connectivity.md
│   ├── http-connectivity.md
│   ├── tls-connectivity.md
│   └── long-lived-connections.md
└── verification/
    ├── authorised-connectivity.md
    ├── prohibited-connectivity.md
    └── network-policy-enforcement.md
```

### 42\. Proposed network communication matrix

| Source                        | Destination                | Policy                                   |
| ----------------------------- | -------------------------- | ---------------------------------------- |
| Authorised ingress controller | Gateway                    | Permit                                   |
| Gateway                       | Engine                     | Permit required routes                   |
| Gateway                       | Sync server                | Permit required routes                   |
| Engine                        | PostgreSQL                 | Permit configured database destination   |
| Worker                        | PostgreSQL                 | Permit configured database destination   |
| Sync server                   | Authoritative persistence  | Conditional on verified storage contract |
| Application workloads         | DNS                        | Permit                                   |
| Application workloads         | Telemetry collector        | Optional                                 |
| Collector                     | Telemetry backend          | Optional                                 |
| Monitoring                    | Approved metrics endpoints | Restricted                               |
| External client               | Internal engine Service    | Deny by default                          |
| External client               | Database                   | Deny by default                          |
| Unauthorised Pod              | Protected workload         | Deny                                     |

NetworkPolicy enforcement must be verified with the actual cluster networking implementation.

Network segmentation is not a substitute for application authentication or authorisation.

### PART XVI — INGRESS AND SERVICE DISCOVERY

### 43\. Ingress structure

```text
ingress/
├── contracts/
│   ├── public-entry-contract.md
│   ├── private-entry-contract.md
│   └── route-preservation.md
├── routing/
│   ├── application-routing.md
│   ├── synchronisation-routing.md
│   ├── streaming-routing.md
│   └── path-preservation.md
├── transport/
│   ├── tls-termination.md
│   ├── request-timeouts.md
│   ├── request-size.md
│   └── connection-lifecycle.md
├── providers/
│   ├── ingress-controller.md
│   ├── gateway-api.md
│   └── private-network-access.md
└── verification/
    ├── route-reachability.md
    ├── direct-access-prevention.md
    └── streaming-compatibility.md
```

Kubernetes ingress must not independently maintain the complete logical application route catalogue.

The authoritative gateway and service registration mechanisms remain responsible for logical routing.

### 44\. Discovery structure

```text
discovery/
├── workloads/
│   ├── workload-registration.md
│   ├── workload-labels.md
│   └── workload-identity.md
├── services/
│   ├── service-discovery.md
│   ├── endpoint-discovery.md
│   └── dns-discovery.md
├── deployment/
│   ├── rendered-inventory.md
│   ├── live-inventory.md
│   └── inventory-reconciliation.md
└── verification/
    ├── missing-service.md
    ├── duplicate-service.md
    └── retired-workload.md
```

### 45\. Existing route collision register

The existing file:

```text
stripped-path-collisions.json
```

Currently contains an empty `collisions` object.

Its documented purpose is to prevent regressions where two logical engine services claim the same stripped path.

It shall be preserved until its existing consumers and regression tests have been identified.

Kubernetes shall not implement a second route collision algorithm.

### PART XVII — INFRASTRUCTURE IDENTITY AND ACCESS CONTROL

### 46\. Identity structure

```text
identity/
├── workloads/
│   ├── engine-identity.md
│   ├── gateway-identity.md
│   ├── sync-identity.md
│   └── worker-identity.md
├── service_accounts/
│   ├── service-account-contract.md
│   ├── token-mounting.md
│   └── workload-credentials.md
├── operators/
│   ├── deployment-operator.md
│   ├── monitoring-operator.md
│   └── recovery-operator.md
└── verification/
    ├── missing-identity.md
    ├── excessive-permissions.md
    └── identity-isolation.md
```

### 47\. Access control structure

```text
access_control/
├── roles/
│   ├── deployment-role.yaml
│   ├── observation-role.yaml
│   └── maintenance-role.yaml
├── bindings/
│   ├── deployment-binding.yaml
│   └── observation-binding.yaml
├── policies/
│   ├── least-privilege.md
│   ├── namespace-scoped-access.md
│   └── privileged-access.md
└── verification/
    ├── permitted-operation.md
    ├── prohibited-operation.md
    └── privilege-escalation.md
```

Kubernetes RBAC governs access to Kubernetes resources.

Vimbai RBAC and ABAC govern access to application resources.

An infrastructure administrator must not automatically receive permission to read an organisation's financial records.

### PART XVIII — SECURITY

### 48\. Security structure

```text
security/
├── pods/
│   ├── pod-security-standards.md
│   ├── non-root-execution.md
│   ├── seccomp.md
│   ├── capability-restrictions.md
│   └── privilege-escalation.md
├── containers/
│   ├── read-only-filesystem.md
│   ├── writable-paths.md
│   ├── privileged-container-policy.md
│   └── host-access-policy.md
├── admission/
│   ├── image-policy.md
│   ├── workload-policy.md
│   ├── resource-policy.md
│   └── exception-policy.md
├── network/
│   ├── default-deny.md
│   ├── restricted-egress.md
│   └── internal-transport-protection.md
├── administration/
│   ├── cluster-access.md
│   ├── emergency-access.md
│   └── administrative-evidence.md
└── verification/
    ├── workload-hardening.md
    ├── admission-enforcement.md
    └── security-boundary-testing.md
```

### 49\. Proposed workload hardening baseline

Subject to actual image compatibility, workloads should establish controls equivalent to:

```yaml
spec:
  automountServiceAccountToken: false
  securityContext:
    runAsNonRoot: true
    seccompProfile:
      type: RuntimeDefault
  containers:
    - name: engine
      securityContext:
        allowPrivilegeEscalation: false
        readOnlyRootFilesystem: true
        capabilities:
          drop:
            - ALL
```

This is a proposed security fragment, not a complete deployment-ready manifest.

Writable directories, image user identity and required runtime permissions must be verified.

### PART XIX — SECRETS AND CERTIFICATES

### 50\. Secrets structure

```text
secrets/
├── contracts/
│   ├── secret-reference.md
│   ├── required-secret.md
│   └── secret-ownership.md
├── provisioning/
│   ├── operator-provisioning.md
│   ├── external-secret-provider.md
│   └── disconnected-provisioning.md
├── lifecycle/
│   ├── secret-creation.md
│   ├── secret-rotation.md
│   ├── secret-revocation.md
│   └── secret-retirement.md
├── protection/
│   ├── encryption-at-rest.md
│   ├── restricted-secret-access.md
│   └── secret-redaction.md
└── verification/
    ├── missing-secret.md
    ├── placeholder-secret.md
    ├── expired-secret.md
    └── secret-rotation.md
```

Production secrets must never be embedded in ordinary committed manifests.

Kubernetes Secret encoding alone does not establish encryption at rest.

### 51\. Certificates structure

```text
certificates/
├── authorities/
│   ├── operator-certificate-authority.md
│   ├── public-certificate-authority.md
│   └── private-certificate-authority.md
├── issuance/
│   ├── certificate-provisioning.md
│   ├── certificate-manager-binding.md
│   └── offline-certificate-provisioning.md
├── lifecycle/
│   ├── certificate-renewal.md
│   ├── certificate-rotation.md
│   └── certificate-revocation.md
└── verification/
    ├── certificate-validity.md
    ├── certificate-chain.md
    └── certificate-expiration.md
```

No installation shall be required to use a particular public certificate authority.

### PART XX — TENANCY AND FAILURE ISOLATION

### 52\. Tenancy structure

```text
tenancy/
├── models/
│   ├── shared-installation.md
│   ├── dedicated-namespace.md
│   ├── dedicated-cluster.md
│   └── independent-installation.md
├── boundaries/
│   ├── compute-boundary.md
│   ├── network-boundary.md
│   ├── storage-boundary.md
│   └── administrative-boundary.md
├── allocation/
│   ├── namespace-allocation.md
│   ├── resource-allocation.md
│   └── dedicated-workload-allocation.md
└── verification/
    ├── infrastructure-isolation.md
    └── cross-tenant-access.md
```

### 53\. Isolation structure

```text
isolation/
├── resources/
│   ├── compute-isolation.md
│   ├── memory-isolation.md
│   ├── storage-isolation.md
│   └── network-isolation.md
├── failures/
│   ├── workload-failure-isolation.md
│   ├── namespace-failure-isolation.md
│   ├── dependency-failure-isolation.md
│   └── installation-failure-isolation.md
└── verification/
    ├── noisy-neighbour.md
    ├── resource-exhaustion.md
    └── cascading-failure.md
```

### 54\. Isolation models

| Model                         | Infrastructure isolation                             |
| ----------------------------- | ---------------------------------------------------- |
| Shared application deployment | Application-enforced tenancy                         |
| Dedicated namespace           | Additional resource and network boundaries           |
| Dedicated node pool           | Additional compute separation                        |
| Dedicated cluster             | Independent orchestration boundary                   |
| Independent installation      | Independent administrative and persistence authority |

A namespace alone is not sufficient to guarantee strong isolation against a compromised cluster administrator or control plane.

Vimbai shall support stronger deployment boundaries where required.

### PART XXI — STORAGE

### 55\. Storage structure

```text
storage/
├── capabilities/
│   ├── storage-class.md
│   ├── access-modes.md
│   ├── volume-expansion.md
│   └── snapshot-capability.md
├── volumes/
│   ├── persistent-volume.md
│   ├── persistent-volume-claim.md
│   ├── ephemeral-volume.md
│   └── temporary-volume.md
├── lifecycle/
│   ├── provisioning.md
│   ├── attachment.md
│   ├── detachment.md
│   ├── expansion.md
│   └── reclamation.md
├── protection/
│   ├── encryption-binding.md
│   ├── access-restrictions.md
│   └── accidental-deletion-protection.md
├── integration/
│   ├── document-storage.md
│   ├── database-storage.md
│   └── monitoring-storage.md
└── verification/
    ├── volume-loss.md
    ├── storage-exhaustion.md
    ├── storage-recovery.md
    └── concurrent-volume-access.md
```

Persistent volume deletion and namespace deletion must not become accidental financial data deletion mechanisms.

Storage reclaim policies must be explicitly established.

Kubernetes volume snapshots alone do not necessarily constitute application-consistent database backups.

### PART XXII — DATABASE INFRASTRUCTURE

### 56\. Database structure

```text
database/
├── contracts/
│   ├── deployment-store.md
│   ├── connection-contract.md
│   ├── database-authority.md
│   └── persistence-boundary.md
├── postgresql/
│   ├── external/
│   │   ├── connectivity.md
│   │   ├── authentication.md
│   │   └── tls-binding.md
│   ├── operator_managed/
│   │   ├── operator-capability.md
│   │   ├── cluster-binding.md
│   │   └── storage-binding.md
│   ├── availability/
│   │   ├── primary-availability.md
│   │   ├── replica-availability.md
│   │   └── failover-binding.md
│   └── recovery/
│       ├── backup-binding.md
│       ├── restoration-binding.md
│       └── recovery-verification.md
├── connections/
│   ├── connection-budget.md
│   ├── connection-pooling.md
│   └── connection-failure.md
└── verification/
    ├── shared-store-verification.md
    ├── database-failover.md
    └── uncertain-commit.md
```

### 57\. Database ownership

Kubernetes shall not implement:

* Financial transaction isolation.

* Database query execution.

* Journal persistence.

* Financial locking.

* Ledger predecessor validation.

* Database replication algorithms.

* Database failover algorithms.

* Monetary serialization.

It may deploy or integrate approved infrastructure that provides these underlying database capabilities.

The authoritative database adapter shall remain responsible for Vimbai's persistence contracts.

### 58\. Database failover principle

A database failover must not cause application workloads to silently connect to unrelated databases or divergent writable replicas.

The operator-managed database infrastructure must establish a valid authoritative write destination.

Application components must resolve uncertain financial commitment outcomes using their existing authoritative mechanisms.

### PART XXIII — MIGRATIONS AND JOBS

### 59\. Migration structure

```text
migration/
├── planning/
│   ├── migration-inventory.md
│   ├── schema-compatibility.md
│   └── migration-prerequisites.md
├── execution/
│   ├── migration-job-contract.md
│   ├── migration-authority.md
│   ├── migration-exclusivity.md
│   └── migration-progress.md
├── compatibility/
│   ├── mixed-version-operation.md
│   ├── backward-compatible-migration.md
│   └── incompatible-migration.md
└── verification/
    ├── migration-interruption.md
    ├── migration-retry.md
    └── migration-recovery.md
```

### 60\. Jobs structure

```text
jobs/
├── maintenance/
│   ├── maintenance-job-contract.md
│   └── maintenance-execution.md
├── migration/
│   ├── migration-job.yaml
│   └── migration-job-policy.md
├── backup/
│   ├── backup-job.yaml
│   └── backup-job-policy.md
├── verification/
│   ├── deployment-verification-job.yaml
│   └── restoration-verification-job.yaml
└── lifecycle/
    ├── job-retry.md
    ├── job-timeout.md
    ├── job-retention.md
    └── job-cancellation.md
```

Executable Job manifests shall be introduced only after their corresponding application commands and image entry points have been verified.

Kubernetes CronJobs must not duplicate the application's business scheduling engine.

### PART XXIV — WORKER AND SYNCHRONISATION

### 61\. Worker structure

```text
worker/
├── deployment/
│   ├── singleton-deployment.md
│   ├── scalable-deployment.md
│   └── workload-placement.md
├── execution/
│   ├── work-claim-binding.md
│   ├── occurrence-identity.md
│   ├── retry-binding.md
│   └── execution-fencing.md
├── lifecycle/
│   ├── worker-startup.md
│   ├── worker-draining.md
│   └── worker-replacement.md
└── verification/
    ├── overlapping-workers.md
    ├── worker-node-loss.md
    └── duplicate-execution-prevention.md
```

The existing singleton worker strategy should remain until multi-worker correctness is independently established.

Kubernetes may subsequently scale the worker workload without implementing another business automation scheduler.

### 62\. Synchronisation structure

```text
synchronisation/
├── deployment/
│   ├── sync-workload.md
│   ├── sync-replica-model.md
│   └── sync-routing.md
├── persistence/
│   ├── shared-state-contract.md
│   ├── durable-state-contract.md
│   └── ephemeral-state-restrictions.md
├── connectivity/
│   ├── intermittent-connectivity.md
│   ├── reconnect-behaviour.md
│   └── long-lived-connections.md
└── verification/
    ├── replica-consistency.md
    ├── interrupted-synchronisation.md
    └── synchronisation-failover.md
```

Kubernetes shall not implement synchronisation conflict resolution, encrypted Book exchange or offline transaction reconciliation.

### PART XXV — CONCURRENCY AND DISTRIBUTED EXECUTION

### 63\. Concurrency structure

```text
concurrency/
├── workloads/
│   ├── concurrent-engine-replicas.md
│   ├── concurrent-sync-replicas.md
│   └── concurrent-worker-replicas.md
├── coordination/
│   ├── application-coordination-binding.md
│   ├── lease-binding.md
│   └── fencing-binding.md
├── resources/
│   ├── connection-contention.md
│   ├── storage-contention.md
│   └── execution-capacity.md
└── verification/
    ├── simultaneous-execution.md
    ├── stale-replica.md
    └── overlapping-rollout.md
```

### 64\. Distributed structure

```text
distributed/
├── nodes/
│   ├── node-identity.md
│   ├── node-placement.md
│   └── node-failure.md
├── partitions/
│   ├── network-partition.md
│   ├── stale-workload.md
│   └── partition-recovery.md
├── authority/
│   ├── authoritative-write-destination.md
│   ├── execution-authority-binding.md
│   └── authority-transfer.md
└── verification/
    ├── distributed-failure.md
    ├── split-brain-prevention.md
    └── distributed-recovery.md
```

Kubernetes control-plane consensus concerns Kubernetes state.

It must not be confused with Vimbai's financial recording authority.

### PART XXVI — MULTI-CLUSTER AND FEDERATION

### 65\. Multi-cluster structure

```text
multi_cluster/
├── topology/
│   ├── independent-clusters.md
│   ├── regional-clusters.md
│   └── recovery-clusters.md
├── connectivity/
│   ├── inter-cluster-networking.md
│   ├── service-reachability.md
│   └── authenticated-connectivity.md
├── placement/
│   ├── workload-placement.md
│   ├── regional-placement.md
│   └── data-locality.md
├── management/
│   ├── independent-deployment.md
│   ├── configuration-distribution.md
│   └── release-coordination.md
└── verification/
    ├── cluster-loss.md
    ├── inter-cluster-partition.md
    └── independent-operation.md
```

### 66\. Federation structure

```text
federation/
├── authority/
│   ├── independent-installation.md
│   ├── administrative-independence.md
│   └── authorised-federation-binding.md
├── connectivity/
│   ├── peer-connectivity.md
│   ├── peer-authentication.md
│   └── federation-network-boundary.md
├── isolation/
│   ├── independent-credentials.md
│   ├── independent-storage.md
│   └── independent-recovery.md
└── verification/
    ├── disconnected-peer.md
    ├── compromised-peer.md
    └── federation-failure-isolation.md
```

### 67\. Sovereign distributed architecture

Installation A

Independent cluster

Application workloads

Authoritative local store

Installation B

Independent cluster

Application workloads

Authoritative local store

Installation C

Independent cluster

Application workloads

Authoritative local store

Installation D

Independent cluster

Application workloads

Authoritative local store

Optional authorised application federation

No mandatory shared control plane or global database

Failure of one independently operated installation must not inherently disable other installations.

Cross-cluster financial operations remain governed by the authoritative application and federation contracts.

### PART XXVII — EDGE, OFFLINE AND AIR-GAPPED INFRASTRUCTURE

### 68\. Edge structure

```text
edge/
├── deployment/
│   ├── lightweight-cluster.md
│   ├── single-node-cluster.md
│   └── remote-installation.md
├── resources/
│   ├── constrained-compute.md
│   ├── constrained-memory.md
│   ├── constrained-storage.md
│   └── constrained-energy.md
├── connectivity/
│   ├── intermittent-network.md
│   └── local-network-operation.md
└── verification/
    ├── intermittent-power.md
    └── constrained-operation.md
```

### 69\. Offline structure

```text
offline/
├── deployment/
│   ├── disconnected-installation.md
│   ├── local-registry.md
│   └── local-dependencies.md
├── operation/
│   ├── independent-cluster-operation.md
│   ├── external-service-unavailability.md
│   └── local-administration.md
└── recovery/
    ├── connectivity-restoration.md
    └── delayed-release-installation.md
```

### 70\. Air-gapped structure

```text
air_gapped/
├── artifacts/
│   ├── image-bundle.md
│   ├── manifest-bundle.md
│   ├── dependency-bundle.md
│   └── checksum-manifest.md
├── installation/
│   ├── offline-image-import.md
│   ├── offline-manifest-validation.md
│   └── offline-deployment.md
├── security/
│   ├── offline-signature-verification.md
│   └── offline-trust-material.md
└── verification/
    ├── disconnected-installation-test.md
    └── external-dependency-detection.md
```

Kubernetes must not be introduced into ordinary offline mobile installations.

These capabilities concern independently operated clusters where Kubernetes is an appropriate infrastructure choice.

### PART XXVIII — SOVEREIGNTY

### 71\. Sovereignty structure

```text
sovereignty/
├── ownership/
│   ├── cluster-ownership.md
│   ├── workload-ownership.md
│   └── data-ownership.md
├── residency/
│   ├── regional-placement.md
│   ├── storage-residency.md
│   └── cross-border-connectivity.md
├── independence/
│   ├── provider-neutrality.md
│   ├── independent-registry.md
│   ├── independent-certificates.md
│   └── independent-administration.md
└── portability/
    ├── cluster-migration.md
    ├── manifest-portability.md
    └── infrastructure-reconstruction.md
```

The operator shall be able to deploy Vimbai without mandatory dependence on a particular commercial cloud, external monitoring provider, hosted container registry or central administrative authority.

### PART XXIX — OBSERVABILITY INTEGRATION

### 72\. Observability structure

```text
observability/
├── deployment/
│   ├── monitoring-component-binding.md
│   ├── collector-deployment.md
│   ├── metrics-deployment.md
│   └── trace-backend-deployment.md
├── discovery/
│   ├── workload-discovery.md
│   ├── metrics-endpoint-discovery.md
│   └── collector-discovery.md
├── configuration/
│   ├── collector-config-binding.md
│   ├── monitoring-config-binding.md
│   └── environment-identity.md
├── protection/
│   ├── private-metrics-access.md
│   ├── restricted-telemetry.md
│   └── monitoring-resource-isolation.md
└── verification/
    ├── telemetry-connectivity.md
    ├── collector-readiness.md
    └── monitoring-independence.md
```

The authoritative monitoring configuration remains under:

```text
infrastructure/monitoring/
```

Kubernetes shall establish deployment resources, configuration mounts, networking and storage bindings.

It shall not maintain competing Prometheus rules, Grafana dashboards or telemetry semantics.

The existing `base/tracing.yaml` shall be reconciled into this optional deployment architecture.

### PART XXX — PERFORMANCE, CAPACITY AND COST

### 73\. Performance structure

```text
performance/
├── workloads/
│   ├── engine-performance.md
│   ├── gateway-performance.md
│   ├── sync-performance.md
│   └── worker-performance.md
├── infrastructure/
│   ├── scheduling-latency.md
│   ├── network-latency.md
│   ├── storage-latency.md
│   └── container-overhead.md
└── verification/
    ├── performance-baseline.md
    ├── scaling-efficiency.md
    └── performance-regression.md
```

### 74\. Capacity structure

```text
capacity/
├── inventory/
│   ├── node-capacity.md
│   ├── allocatable-resources.md
│   └── workload-demand.md
├── planning/
│   ├── compute-planning.md
│   ├── memory-planning.md
│   ├── storage-planning.md
│   ├── network-planning.md
│   └── database-planning.md
└── verification/
    ├── capacity-fit.md
    ├── peak-demand.md
    └── failure-capacity.md
```

### 75\. Cost structure

```text
cost/
├── resources/
│   ├── compute-consumption.md
│   ├── storage-consumption.md
│   ├── network-consumption.md
│   └── energy-consumption.md
├── allocation/
│   ├── workload-resource-attribution.md
│   └── installation-resource-attribution.md
└── optimisation/
    ├── idle-capacity.md
    ├── resource-right-sizing.md
    └── unnecessary-workloads.md
```

Infrastructure resource attribution is permitted.

Financial costing, accounting treatment, invoicing and profitability analysis remain within their authoritative application components.

### PART XXXI — IMAGES AND SUPPLY CHAIN

### 76\. Images structure

```text
images/
├── catalogue/
│   ├── image-references.md
│   ├── workload-image-binding.md
│   └── release-image-inventory.md
├── identity/
│   ├── immutable-digests.md
│   ├── release-identity.md
│   └── architecture-identity.md
├── distribution/
│   ├── registry-binding.md
│   ├── private-registry.md
│   └── offline-registry.md
└── verification/
    ├── image-availability.md
    ├── digest-verification.md
    └── image-architecture.md
```

### 77\. Supply chain structure

```text
supply_chain/
├── provenance/
│   ├── image-provenance.md
│   ├── source-revision.md
│   └── build-evidence.md
├── integrity/
│   ├── image-signature.md
│   ├── manifest-integrity.md
│   └── artifact-integrity.md
├── dependencies/
│   ├── dependency-inventory.md
│   ├── sbom-binding.md
│   └── vulnerability-evidence.md
└── verification/
    ├── untrusted-image.md
    ├── modified-image.md
    └── incompatible-image.md
```

Container construction and image provenance generation remain the responsibility of Docker and release tooling.

Kubernetes shall consume and enforce the approved image identities.

### PART XXXII — RELEASE AND DEPLOYMENT

### 78\. Release structure

```text
release/
├── inventory/
│   ├── release-manifest.schema.json
│   ├── workload-image-digests.md
│   └── compatibility-inventory.md
├── preparation/
│   ├── release-prerequisites.md
│   ├── migration-requirements.md
│   └── deployment-plan.md
├── approval/
│   ├── release-authority.md
│   └── deployment-approval.md
└── evidence/
    ├── rendered-manifest-identity.md
    ├── release-verification.md
    └── deployed-release-identity.md
```

### 79\. Deployment structure

```text
deployment/
├── preparation/
│   ├── cluster-preflight.md
│   ├── manifest-rendering.md
│   ├── manifest-validation.md
│   └── deployment-diff.md
├── execution/
│   ├── deployment-order.md
│   ├── resource-application.md
│   ├── rollout-observation.md
│   └── workload-inventory.md
├── strategies/
│   ├── rolling-update.md
│   ├── recreate.md
│   ├── canary.md
│   └── blue-green.md
└── verification/
    ├── deployed-image-verification.md
    ├── readiness-verification.md
    └── deployment-completeness.md
```

### 80\. Deployment lifecycle

Prepare release

Resolve approved images, configuration and compatibility

Validate

Render manifests and verify prerequisites

Review

Inspect resource changes and obtain applicable authority

Prepare persistence

Verify backup and migration requirements

Deploy

Apply the authorised release

Observe rollout

Verify every intended workload

Verify application

Check health, routing and authoritative operation evidence

Record outcome

Preserve deployed release and verification evidence

The existing central deployment script and XTASK verification shall be expanded where required.

No competing deployment script shall be introduced merely to bypass existing repository controls.

### PART XXXIII — UPGRADES AND ROLLBACK

### 81\. Upgrades structure

```text
upgrades/
├── application/
│   ├── application-upgrade.md
│   ├── mixed-version-operation.md
│   └── protocol-compatibility.md
├── database/
│   ├── schema-upgrade-binding.md
│   ├── migration-order.md
│   └── schema-compatibility.md
├── infrastructure/
│   ├── kubernetes-upgrade.md
│   ├── ingress-upgrade.md
│   ├── storage-upgrade.md
│   └── monitoring-upgrade.md
└── verification/
    ├── interrupted-upgrade.md
    ├── incompatible-upgrade.md
    └── upgrade-recovery.md
```

### 82\. Rollback structure

```text
rollback/
├── application/
│   ├── workload-rollback.md
│   ├── image-rollback.md
│   └── configuration-rollback.md
├── compatibility/
│   ├── rollback-eligibility.md
│   ├── schema-compatibility.md
│   └── irreversible-migration.md
├── protection/
│   ├── financial-state-preservation.md
│   ├── committed-operation-preservation.md
│   └── rollback-authorisation.md
└── verification/
    ├── safe-rollback.md
    ├── blocked-rollback.md
    └── post-rollback-verification.md
```

A Kubernetes Deployment rollback must not automatically roll back financial records.

If a database schema migration is incompatible with the previous application release, an automatic image rollback may be unsafe.

Financial recovery and correction shall remain governed by the authoritative persistence and ledger contracts.

### PART XXXIV — BACKUP AND RESTORATION

### 83\. Backup structure

```text
backup/
├── inventory/
│   ├── database-backup-binding.md
│   ├── persistent-volume-backup.md
│   ├── configuration-backup.md
│   └── protected-secret-backup.md
├── execution/
│   ├── backup-scheduling.md
│   ├── backup-job-binding.md
│   └── backup-completion.md
├── protection/
│   ├── backup-encryption.md
│   ├── backup-access.md
│   ├── backup-retention.md
│   └── independent-backup-location.md
└── verification/
    ├── backup-completeness.md
    ├── backup-integrity.md
    └── backup-restorability.md
```

### 84\. Restoration structure

```text
restoration/
├── preparation/
│   ├── restoration-authority.md
│   ├── restoration-target.md
│   └── restoration-compatibility.md
├── execution/
│   ├── infrastructure-reconstruction.md
│   ├── database-restoration-binding.md
│   ├── volume-restoration.md
│   └── configuration-restoration.md
├── verification/
│   ├── infrastructure-verification.md
│   ├── authoritative-data-verification.md
│   ├── ledger-verification-binding.md
│   └── application-readiness.md
└── activation/
    ├── controlled-traffic-restoration.md
    └── restoration-completion.md
```

A successful backup operation must not be treated as proof of restorability.

Restoration must be exercised and independently verified.

### PART XXXV — DISASTER RECOVERY AND CONTINUITY

### 85\. Disaster recovery structure

```text
disaster_recovery/
├── objectives/
│   ├── recovery-time-objective.md
│   ├── recovery-point-objective.md
│   └── objective-applicability.md
├── scenarios/
│   ├── node-loss.md
│   ├── zone-loss.md
│   ├── cluster-loss.md
│   ├── database-loss.md
│   └── regional-loss.md
├── recovery/
│   ├── replacement-cluster.md
│   ├── recovery-deployment.md
│   ├── authoritative-store-restoration.md
│   └── traffic-restoration.md
└── exercises/
    ├── cluster-recovery-exercise.md
    ├── database-recovery-exercise.md
    └── independent-verification.md
```

### 86\. Recovery objectives

| Objective             | Meaning                                                               |
| --------------------- | --------------------------------------------------------------------- |
| RTO                   | Target time to restore an applicable capability                       |
| RPO                   | Target maximum recoverable data-loss interval for a disaster scenario |
| Recovery verification | Evidence that restored infrastructure and application state are valid |
| Recovery authority    | Permission to activate the restored installation                      |

An infrastructure RPO is not permission to violate financial durability guarantees.

The actual database protection architecture must establish which committed operations survive each declared failure scenario.

### 87\. Continuity structure

```text
continuity/
├── operation/
│   ├── partial-service-operation.md
│   ├── independent-installation-operation.md
│   └── disconnected-operation.md
├── dependencies/
│   ├── registry-unavailability.md
│   ├── monitoring-unavailability.md
│   ├── certificate-provider-unavailability.md
│   └── external-service-unavailability.md
└── exercises/
    ├── infrastructure-outage.md
    ├── dependency-outage.md
    └── prolonged-disconnection.md
```

### PART XXXVI — MAINTENANCE AND DIAGNOSTICS

### 88\. Maintenance structure

```text
maintenance/
├── nodes/
│   ├── node-cordon.md
│   ├── node-drain.md
│   └── node-replacement.md
├── workloads/
│   ├── workload-restart.md
│   ├── workload-rescheduling.md
│   └── workload-retirement.md
├── infrastructure/
│   ├── storage-maintenance.md
│   ├── network-maintenance.md
│   └── control-plane-maintenance.md
└── verification/
    ├── maintenance-readiness.md
    └── post-maintenance-verification.md
```

### 89\. Diagnostics structure

```text
diagnostics/
├── collection/
│   ├── workload-status.md
│   ├── pod-events.md
│   ├── scheduling-status.md
│   ├── service-endpoints.md
│   └── effective-configuration.md
├── investigation/
│   ├── pending-pods.md
│   ├── crash-loop.md
│   ├── image-pull-failure.md
│   ├── readiness-failure.md
│   └── network-failure.md
├── bundles/
│   ├── diagnostic-manifest.schema.json
│   ├── diagnostic-redaction.md
│   └── diagnostic-export.md
└── verification/
    ├── diagnostic-completeness.md
    └── sensitive-data-exclusion.md
```

Diagnostic collection must not export secrets, financial records or customer data merely because they are accessible to an infrastructure operator.

### PART XXXVII — INCIDENTS

### 90\. Incidents structure

```text
incidents/
├── classification/
│   ├── workload-incident.md
│   ├── infrastructure-incident.md
│   ├── dependency-incident.md
│   └── security-incident-binding.md
├── response/
│   ├── incident-isolation.md
│   ├── workload-containment.md
│   ├── authorised-intervention.md
│   └── recovery-coordination.md
├── evidence/
│   ├── incident-timeline.md
│   ├── affected-resources.md
│   └── deployment-revision.md
└── review/
    ├── incident-review.md
    └── corrective-action-verification.md
```

Infrastructure incident response must not bypass the authoritative application security or financial recovery mechanisms.

### PART XXXVIII — INTEGRATIONS

### 91\. Integrations structure

```text
integrations/
├── infrastructure/
│   ├── DOCKER-INTEGRATION.md
│   ├── COMPOSE-INTEGRATION.md
│   ├── MONITORING-INTEGRATION.md
│   └── SECURITY-INTEGRATION.md
├── applications/
│   ├── API-SERVER-INTEGRATION.md
│   ├── SYNC-SERVER-INTEGRATION.md
│   ├── WORKER-INTEGRATION.md
│   └── LOCAL-RUNTIME-BOUNDARY.md
├── kernel/
│   ├── LEDGER-CORE-BOUNDARY.md
│   └── LEDGER-SERVICES-BOUNDARY.md
├── execution/
│   ├── APPLICATION-INTEGRATION.md
│   └── RUNTIME-INTEGRATION.md
├── adapters/
│   ├── DATABASE-INTEGRATION.md
│   ├── GATEWAY-INTEGRATION.md
│   └── WIRE-INTEGRATION.md
├── platform/
│   ├── TENANCY-INTEGRATION.md
│   ├── OFFLINE-SYNC-INTEGRATION.md
│   ├── DOCUMENTS-INTEGRATION.md
│   └── EVENTS-INTEGRATION.md
└── engineering/
    ├── XTASK-INTEGRATION.md
    ├── CI-CD-INTEGRATION.md
    ├── RELEASE-INTEGRATION.md
    └── RUST-TESTS-INTEGRATION.md
```

Contracts for proposed or unpublished components shall remain provisional until their actual interfaces are available.

### PART XXXIX — POLICIES AND SPECIFICATIONS

### 92\. Policies structure

```text
policies/
├── deployment/
│   ├── approved-images.yaml
│   ├── required-labels.yaml
│   └── deployment-constraints.yaml
├── security/
│   ├── workload-security.yaml
│   ├── prohibited-privileges.yaml
│   └── secret-protection.yaml
├── networking/
│   ├── exposure-policy.yaml
│   └── network-isolation.yaml
├── resources/
│   ├── resource-requirements.yaml
│   └── scaling-policy.yaml
└── exceptions/
    ├── exception.schema.json
    └── exception-governance.md
```

Policy enforcement mechanisms shall be selected according to supported Kubernetes capabilities.

The repository must distinguish policy documentation from policies that are actually enforced by an admission controller or verification gate.

### 93\. Specifications structure

```text
specifications/
├── installation/
│   ├── installation.schema.json
│   ├── environment.schema.json
│   └── cluster-capability.schema.json
├── deployment/
│   ├── workload-inventory.schema.json
│   ├── release-manifest.schema.json
│   └── deployment-result.schema.json
├── configuration/
│   ├── deployment-config.schema.json
│   ├── resource-budget.schema.json
│   └── scaling-policy.schema.json
├── security/
│   ├── workload-identity.schema.json
│   └── infrastructure-exception.schema.json
├── recovery/
│   ├── backup-evidence.schema.json
│   └── restoration-evidence.schema.json
└── assurance/
    ├── verification-result.schema.json
    └── deployment-readiness.schema.json
```

Existing Kubernetes API schemas shall be referenced, not recreated.

### PART XL — NORMATIVE CONTRACTS

### 94\. Contracts structure

```text
contracts/
├── KUBERNETES-OWNERSHIP-CONTRACT.md
├── ARCHITECTURE-BOUNDARY-CONTRACT.md
├── CAPABILITY-CONTRACT.md
├── COMPATIBILITY-CONTRACT.md
├── CONFIGURATION-CONTRACT.md
├── PREREQUISITE-CONTRACT.md
├── NAMESPACE-CONTRACT.md
├── WORKLOAD-CONTRACT.md
├── SCHEDULING-CONTRACT.md
├── RESOURCE-CONTRACT.md
├── AUTOSCALING-CONTRACT.md
├── LIFECYCLE-CONTRACT.md
├── HEALTH-CONTRACT.md
├── AVAILABILITY-CONTRACT.md
├── DISRUPTION-CONTRACT.md
├── NETWORKING-CONTRACT.md
├── INGRESS-CONTRACT.md
├── DISCOVERY-CONTRACT.md
├── WORKLOAD-IDENTITY-CONTRACT.md
├── INFRASTRUCTURE-ACCESS-CONTRACT.md
├── WORKLOAD-SECURITY-CONTRACT.md
├── SECRET-CONTRACT.md
├── CERTIFICATE-CONTRACT.md
├── INFRASTRUCTURE-TENANCY-CONTRACT.md
├── FAILURE-ISOLATION-CONTRACT.md
├── STORAGE-CONTRACT.md
├── DATABASE-BINDING-CONTRACT.md
├── MIGRATION-CONTRACT.md
├── JOB-CONTRACT.md
├── WORKER-DEPLOYMENT-CONTRACT.md
├── SYNCHRONISATION-DEPLOYMENT-CONTRACT.md
├── CONCURRENCY-BOUNDARY-CONTRACT.md
├── DISTRIBUTED-DEPLOYMENT-CONTRACT.md
├── MULTI-CLUSTER-CONTRACT.md
├── FEDERATION-BOUNDARY-CONTRACT.md
├── EDGE-DEPLOYMENT-CONTRACT.md
├── OFFLINE-DEPLOYMENT-CONTRACT.md
├── AIR-GAPPED-CONTRACT.md
├── SOVEREIGNTY-CONTRACT.md
├── OBSERVABILITY-BINDING-CONTRACT.md
├── PERFORMANCE-CONTRACT.md
├── CAPACITY-CONTRACT.md
├── RESOURCE-ATTRIBUTION-CONTRACT.md
├── IMAGE-IDENTITY-CONTRACT.md
├── SUPPLY-CHAIN-CONTRACT.md
├── RELEASE-CONTRACT.md
├── DEPLOYMENT-CONTRACT.md
├── UPGRADE-CONTRACT.md
├── ROLLBACK-CONTRACT.md
├── BACKUP-CONTRACT.md
├── RESTORATION-CONTRACT.md
├── DISASTER-RECOVERY-CONTRACT.md
├── CONTINUITY-CONTRACT.md
├── MAINTENANCE-CONTRACT.md
├── DIAGNOSTICS-CONTRACT.md
├── INCIDENT-CONTRACT.md
└── VERIFICATION-CONTRACT.md
```

Each normative requirement shall have one authoritative location.

The master design shall coordinate these contracts without establishing competing definitions.

### PART XLI — EVIDENCE AND VERIFICATION

### 95\. Evidence structure

```text
evidence/
├── provenance/
│   ├── repository-revision.md
│   ├── release-identity.md
│   ├── image-identity.md
│   └── manifest-identity.md
├── deployment/
│   ├── rendered-inventory.md
│   ├── deployed-inventory.md
│   ├── rollout-results.md
│   └── readiness-results.md
├── security/
│   ├── admission-results.md
│   ├── network-isolation-results.md
│   └── workload-security-results.md
└── recovery/
    ├── backup-results.md
    ├── restoration-results.md
    └── authoritative-verification.md
```

### 96\. Verification structure

```text
verification/
├── static/
│   ├── manifest-schema-validation.md
│   ├── kustomize-rendering.md
│   ├── duplicate-resource-detection.md
│   └── reference-validation.md
├── deployment/
│   ├── workload-coverage.md
│   ├── image-identity.md
│   ├── rollout-completeness.md
│   └── configuration-consumption.md
├── networking/
│   ├── authorised-network-paths.md
│   ├── prohibited-network-paths.md
│   └── public-exposure.md
├── security/
│   ├── workload-hardening.md
│   ├── secret-validation.md
│   └── privilege-validation.md
├── resilience/
│   ├── pod-failure.md
│   ├── node-failure.md
│   ├── network-partition.md
│   └── database-interruption.md
└── financial/
    ├── deployment-non-interference.md
    ├── financial-state-preservation.md
    └── authoritative-ledger-evidence.md
```

Verification outcomes shall distinguish:

| Outcome        | Meaning                                        |
| -------------- | ---------------------------------------------- |
| Passed         | Applicable requirement independently satisfied |
| Failed         | Requirement violated                           |
| Blocked        | Necessary prerequisite unavailable             |
| Indeterminate  | Insufficient evidence                          |
| Skipped        | Verification not executed                      |
| Not applicable | Requirement does not apply                     |

Successful manifest rendering does not establish successful deployment.

Successful deployment does not establish financial correctness.

### PART XLII — TESTING AND BENCHMARKS

### 97\. Tests structure

```text
tests/
├── rendering/
│   ├── base-rendering.md
│   ├── development-rendering.md
│   ├── staging-rendering.md
│   └── production-rendering.md
├── configuration/
│   ├── missing-config.md
│   ├── placeholder-secret.md
│   └── invalid-reference.md
├── networking/
│   ├── gateway-engine-connectivity.md
│   ├── database-connectivity.md
│   ├── prohibited-access.md
│   └── dns-connectivity.md
├── scaling/
│   ├── horizontal-scaling.md
│   ├── database-connection-budget.md
│   └── replica-consistency.md
├── lifecycle/
│   ├── graceful-termination.md
│   ├── forced-termination.md
│   └── rolling-update.md
├── resilience/
│   ├── pod-loss.md
│   ├── node-loss.md
│   ├── cluster-loss.md
│   └── database-failover.md
├── security/
│   ├── restricted-pods.md
│   ├── unauthorised-workload.md
│   └── untrusted-image.md
└── recovery/
    ├── backup-restoration.md
    ├── interrupted-migration.md
    └── incompatible-rollback.md
```

Actual repository-wide automated verification should integrate with XTASK and existing test infrastructure.

The listed Markdown files specify test procedures; they are not substitutes for executable tests.

### 98\. Benchmarks structure

```text
benchmarks/
├── deployment/
│   ├── startup-time.md
│   ├── rollout-time.md
│   └── scheduling-time.md
├── scaling/
│   ├── horizontal-scaling-efficiency.md
│   ├── concurrent-replica-throughput.md
│   └── scale-down-impact.md
├── networking/
│   ├── internal-network-latency.md
│   └── ingress-overhead.md
├── resources/
│   ├── memory-overhead.md
│   ├── cpu-overhead.md
│   └── infrastructure-overhead.md
└── recovery/
    ├── pod-recovery-time.md
    ├── node-recovery-time.md
    └── cluster-recovery-time.md
```

### 99\. Fixtures and examples

```text
fixtures/
├── manifests/
│   ├── valid/
│   ├── invalid/
│   └── incompatible/
├── configurations/
│   ├── development/
│   ├── staging/
│   └── production/
├── security/
│   ├── permitted/
│   └── prohibited/
└── failures/
    ├── missing-secret/
    ├── unavailable-database/
    └── invalid-image/

examples/
├── single-node/
│   └── README.md
├── multi-node/
│   └── README.md
├── external-postgresql/
│   └── README.md
├── private-installation/
│   └── README.md
├── air-gapped/
│   └── README.md
└── independent-clusters/
    └── README.md
```

Fixtures shall contain synthetic configuration and non-secret test data.

### PART XLIII — OPERATIONAL RUNBOOKS

### 100\. Runbooks structure

```text
runbooks/
├── installation/
│   ├── PREPARE_CLUSTER.md
│   ├── INSTALL_VIMBAI.md
│   ├── VERIFY_INSTALLATION.md
│   └── INSTALL_OFFLINE.md
├── workloads/
│   ├── ENGINE_UNAVAILABLE.md
│   ├── GATEWAY_UNAVAILABLE.md
│   ├── SYNC_UNAVAILABLE.md
│   └── WORKER_UNAVAILABLE.md
├── networking/
│   ├── NETWORK_POLICY_FAILURE.md
│   ├── DNS_FAILURE.md
│   ├── INGRESS_FAILURE.md
│   └── DATABASE_CONNECTIVITY_FAILURE.md
├── resources/
│   ├── PENDING_PODS.md
│   ├── MEMORY_EXHAUSTION.md
│   ├── CPU_SATURATION.md
│   └── STORAGE_EXHAUSTION.md
├── deployment/
│   ├── DEPLOY_RELEASE.md
│   ├── FAILED_ROLLOUT.md
│   ├── UPGRADE_INSTALLATION.md
│   └── SAFE_ROLLBACK.md
├── security/
│   ├── ROTATE_SECRETS.md
│   ├── ROTATE_CERTIFICATES.md
│   ├── COMPROMISED_WORKLOAD.md
│   └── UNAUTHORISED_ACCESS.md
├── maintenance/
│   ├── DRAIN_NODE.md
│   ├── REPLACE_NODE.md
│   └── UPGRADE_CLUSTER.md
└── recovery/
    ├── BACKUP_INSTALLATION.md
    ├── RESTORE_INSTALLATION.md
    ├── RECOVER_CLUSTER.md
    └── VERIFY_RECOVERY.md
```

Runbooks must preserve financial records and authoritative operation identities throughout infrastructure interventions.

### PART XLIV — DOCUMENTATION ARCHITECTURE

### 101\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── SECURITY_INTEGRATION.md
├── PRIVACY_MODEL.md
├── TENANCY_INTEGRATION.md
├── OFFLINE_INTEGRATION.md
├── IMPLEMENTATION_PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
├── architecture/
│   ├── CONSOLIDATED_ENGINE.md
│   ├── CLUSTER_TOPOLOGY.md
│   ├── NETWORK_ARCHITECTURE.md
│   ├── STORAGE_ARCHITECTURE.md
│   └── NON_DUPLICATION.md
├── deployment/
│   ├── BASE_DEPLOYMENT.md
│   ├── DEVELOPMENT_DEPLOYMENT.md
│   ├── STAGING_DEPLOYMENT.md
│   ├── PRODUCTION_DEPLOYMENT.md
│   └── AIR_GAPPED_DEPLOYMENT.md
├── operations/
│   ├── SCALING.md
│   ├── HIGH_AVAILABILITY.md
│   ├── UPGRADES.md
│   ├── ROLLBACK.md
│   └── DISASTER_RECOVERY.md
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── FINDINGS_REGISTER.md
│   ├── DEPLOYMENT_EVIDENCE.md
│   └── READINESS_EVIDENCE.md
└── components/
    └── [Mirror substantive infrastructure components]
```

### 102\. Per-file documentation standard

Every substantive manifest, configuration, specification and infrastructure component shall document its:

* Purpose, ownership and implementation status.

* Scope and exclusions.

* Dependencies and consumers.

* Supported Kubernetes APIs and compatibility.

* Configuration and resource requirements.

* Security and privacy requirements.

* Availability and failure behaviour.

* Upgrade, rollback and recovery requirements.

* Verification and acceptance criteria.

* Traceability to architectural decisions.

Existing equivalent documentation shall be expanded rather than duplicated.

### PART XLV — NORMATIVE INVARIANTS

### 103\. Fundamental Kubernetes invariants

| ID      | Binding requirement                                                         |
| ------- | --------------------------------------------------------------------------- |
| K8S-001 | Kubernetes shall not implement financial logic                              |
| K8S-002 | Ledger Core shall remain authoritative                                      |
| K8S-003 | Kubernetes shall not become another application runtime                     |
| K8S-004 | Existing working infrastructure shall be expanded                           |
| K8S-005 | Consolidated engine architecture shall be preserved                         |
| K8S-006 | New domains shall not require independent Deployments by default            |
| K8S-007 | Every Kubernetes resource shall have authoritative ownership                |
| K8S-008 | Duplicate resource definitions shall be prohibited                          |
| K8S-009 | Environment overlays shall remain composable                                |
| K8S-010 | Installation identity shall be configurable                                 |
| K8S-011 | Public domain names shall be configurable                                   |
| K8S-012 | Provider-specific dependencies shall be optional where practical            |
| K8S-013 | Required cluster capabilities shall be verified                             |
| K8S-014 | Unsupported capabilities shall be explicitly reported                       |
| K8S-015 | Production images shall have immutable identities                           |
| K8S-016 | Image provenance shall be verifiable                                        |
| K8S-017 | Workload identities shall be explicitly established                         |
| K8S-018 | Kubernetes permissions shall follow least privilege                         |
| K8S-019 | Unnecessary ServiceAccount token mounting shall be prohibited               |
| K8S-020 | Production placeholder secrets shall be prohibited                          |
| K8S-021 | Secrets shall not be committed as ordinary configuration                    |
| K8S-022 | Secret rotation shall be supported                                          |
| K8S-023 | Certificate authorities shall be configurable                               |
| K8S-024 | Network access shall be denied by default where applicable                  |
| K8S-025 | Required communication paths shall be explicitly permitted                  |
| K8S-026 | Network policy enforcement shall be independently verified                  |
| K8S-027 | Internal workloads shall not be unintentionally exposed                     |
| K8S-028 | Metrics endpoints shall be restricted                                       |
| K8S-029 | Workload security contexts shall be explicitly established                  |
| K8S-030 | Unnecessary privileged execution shall be prohibited                        |
| K8S-031 | Resource requests shall be deployment-configurable                          |
| K8S-032 | Resource limits shall be justified and configurable                         |
| K8S-033 | Scaling shall respect database capacity                                     |
| K8S-034 | Autoscaling shall respect workload correctness                              |
| K8S-035 | Replica count shall not establish financial correctness                     |
| K8S-036 | Worker replicas shall preserve authoritative execution claims               |
| K8S-037 | Sync replicas shall preserve authoritative synchronisation state            |
| K8S-038 | Application readiness shall be independently established                    |
| K8S-039 | Liveness shall not be confused with readiness                               |
| K8S-040 | Graceful termination shall be supported where applicable                    |
| K8S-041 | Forced termination shall remain recoverable                                 |
| K8S-042 | Disruption budgets shall be workload-appropriate                            |
| K8S-043 | Failure-domain placement shall be configurable                              |
| K8S-044 | Infrastructure failure shall not erase financial records                    |
| K8S-045 | PostgreSQL deployment authority shall be preserved                          |
| K8S-046 | Database fallback shall not be introduced by orchestration                  |
| K8S-047 | Database credentials shall be protected                                     |
| K8S-048 | Database migration shall use authoritative migration tooling                |
| K8S-049 | Kubernetes Jobs shall not duplicate business automation                     |
| K8S-050 | Financial transaction correctness shall remain application-owned            |
| K8S-051 | Persistent storage ownership shall be explicit                              |
| K8S-052 | Persistent volume reclamation shall be controlled                           |
| K8S-053 | Storage snapshots shall not be assumed application-consistent               |
| K8S-054 | Backups shall be independently verifiable                                   |
| K8S-055 | Restorability shall be exercised                                            |
| K8S-056 | Application rollback shall preserve committed financial state               |
| K8S-057 | Incompatible rollback shall be prevented                                    |
| K8S-058 | Deployment upgrades shall preserve required compatibility                   |
| K8S-059 | Every intended workload rollout shall be verified                           |
| K8S-060 | Deployment scripts shall not maintain stale workload lists                  |
| K8S-061 | Monitoring shall remain optional for core operation                         |
| K8S-062 | Monitoring configuration shall remain authoritative in its owning component |
| K8S-063 | Application tenancy shall not be replaced by namespaces                     |
| K8S-064 | Infrastructure isolation shall be independently verified                    |
| K8S-065 | Resource exhaustion shall be contained where practical                      |
| K8S-066 | Independent installations shall remain independently operable               |
| K8S-067 | Federation shall not require a shared control plane                         |
| K8S-068 | Cross-cluster communication shall be authorised                             |
| K8S-069 | Disconnected installation shall be supported where applicable               |
| K8S-070 | Mandatory external dependencies shall be disclosed                          |
| K8S-071 | Infrastructure diagnostics shall exclude prohibited information             |
| K8S-072 | Deployment evidence shall identify source and release revisions             |
| K8S-073 | Manifest rendering shall be reproducible                                    |
| K8S-074 | Configuration drift shall be observable                                     |
| K8S-075 | Missing evidence shall not become a passing verification                    |
| K8S-076 | Cluster recovery shall preserve authoritative application state             |
| K8S-077 | Infrastructure portability shall be maintained                              |
| K8S-078 | Performance optimisation shall not weaken financial correctness             |
| K8S-079 | Production readiness shall require actual deployment evidence               |
| K8S-080 | Kubernetes shall remain optional for Vimbai's local operation               |

### PART XLVI — IMPLEMENTATION ROADMAP

### 104\. Dependency-first implementation sequence

| Phase | Required work                                          |
| ----- | ------------------------------------------------------ |
| 1     | Complete repository-wide infrastructure discovery      |
| 2     | Reconcile applicable AGENTS and ADRs                   |
| 3     | Establish Kubernetes ownership boundaries              |
| 4     | Expand existing base and overlay documentation         |
| 5     | Verify supported Kubernetes and Kustomize versions     |
| 6     | Establish canonical manifest ownership                 |
| 7     | Reconcile consolidated workload topology               |
| 8     | Reconcile image names with release tooling             |
| 9     | Introduce immutable release image identities           |
| 10    | Correct missing ServiceAccount declarations            |
| 11    | Establish workload-specific identities                 |
| 12    | Remove deployable production placeholder credentials   |
| 13    | Establish operator secret provisioning                 |
| 14    | Reconcile environment identity                         |
| 15    | Reconcile generated ConfigMap consumption              |
| 16    | Correct network communication policies                 |
| 17    | Remove verified retired workload policies              |
| 18    | Reconcile public ingress architecture                  |
| 19    | Restrict metrics endpoint exposure                     |
| 20    | Establish configurable domain and certificate bindings |
| 21    | Reconcile engine resource configuration                |
| 22    | Establish engine startup and readiness contracts       |
| 23    | Establish application graceful-shutdown bindings       |
| 24    | Reconcile worker lifecycle                             |
| 25    | Verify synchronisation persistence                     |
| 26    | Reconcile disruption budgets                           |
| 27    | Establish workload placement policies                  |
| 28    | Reconcile gateway HPA and environment overlays         |
| 29    | Establish database-aware scaling                       |
| 30    | Verify multi-replica engine correctness                |
| 31    | Verify multi-replica sync correctness                  |
| 32    | Establish worker scaling prerequisites                 |
| 33    | Establish Pod security hardening                       |
| 34    | Establish admission policy integration                 |
| 35    | Establish storage protection contracts                 |
| 36    | Establish PostgreSQL connectivity verification         |
| 37    | Reconcile optional database infrastructure             |
| 38    | Establish migration orchestration                      |
| 39    | Reconcile tracing manifests                            |
| 40    | Establish optional monitoring components               |
| 41    | Reconcile collector configuration mounts               |
| 42    | Establish monitoring network bindings                  |
| 43    | Establish backup orchestration                         |
| 44    | Establish restoration orchestration                    |
| 45    | Establish disaster recovery                            |
| 46    | Establish safe upgrade contracts                       |
| 47    | Establish rollback compatibility                       |
| 48    | Reconcile central deployment script                    |
| 49    | Expand XTASK deployment verification                   |
| 50    | Establish infrastructure evidence contracts            |
| 51    | Establish air-gapped installation                      |
| 52    | Establish constrained-cluster deployment               |
| 53    | Establish multi-cluster deployment contracts           |
| 54    | Establish sovereign installation requirements          |
| 55    | Establish infrastructure failure isolation             |
| 56    | Establish operational runbooks                         |
| 57    | Execute static manifest verification                   |
| 58    | Execute isolated cluster deployment tests              |
| 59    | Execute network isolation tests                        |
| 60    | Execute security enforcement tests                     |
| 61    | Execute scaling and performance tests                  |
| 62    | Execute interruption and recovery tests                |
| 63    | Complete per-file documentation                        |
| 64    | Conduct independent D4 design review                   |
| 65    | Establish production acceptance evidence               |

### PART XLVII — D4 DESIGN READINESS

### 105\. Design readiness review

### Kubernetes D4 review

0/27

### 0%

Complete repository discovery

Applicable AGENTS and ADRs reconciled

Canonical manifest ownership

Consolidated workload architecture

Image and release contracts

Workload identity contracts

Secret management contracts

Network policy completeness

Ingress and exposure contracts

Resource management contracts

Autoscaling correctness

Database integration contracts

Synchronisation persistence verified

Worker execution safety

Health and lifecycle contracts

Availability and disruption contracts

Infrastructure security contracts

Storage protection contracts

Migration and upgrade contracts

Backup and restoration contracts

Disaster recovery contracts

Offline and air-gapped contracts

Multi-cluster and sovereignty contracts

Monitoring integration

XTASK and CI/CD integration

Per-file documentation

Independent design approval

Manual review checklist. Checking an item does not independently establish D4 certification.

### 106\. Production acceptance scenarios

| Scenario                                         | Required outcome                                        |
| ------------------------------------------------ | ------------------------------------------------------- |
| Required ServiceAccount missing                  | Deployment validation fails                             |
| Required secret missing                          | Deployment blocked                                      |
| Placeholder production credential                | Deployment rejected                                     |
| Invalid image identity                           | Workload admission or release validation fails          |
| Gateway attempts authorised engine connection    | Connection succeeds                                     |
| Unauthorised workload attempts engine connection | Connection refused                                      |
| External client attempts direct database access  | Connection refused                                      |
| Engine starts before database is ready           | Safe startup or degraded readiness                      |
| Database becomes temporarily unavailable         | Correct readiness behaviour                             |
| Engine Pod terminates during operation           | Authoritative outcome remains recoverable               |
| Gateway Pod terminates                           | Traffic redistributed to ready replicas                 |
| Worker Pod terminates during scheduled work      | Authoritative execution recovery                        |
| Two worker replicas overlap                      | Duplicate financial effects prevented                   |
| Sync replica is replaced                         | Authoritative sync state preserved                      |
| Multiple sync replicas operate                   | No divergent authoritative records                      |
| Database connection budget exhausted             | Scaling constrained appropriately                       |
| Cluster node fails                               | Supported workloads recover on available capacity       |
| Network partition occurs                         | No unauthorised financial write authority               |
| Monitoring becomes unavailable                   | Core operation remains independent                      |
| Development overlay deployed                     | Production HPA does not override intended configuration |
| New domain introduced                            | No unnecessary independent Deployment                   |
| Application upgraded                             | Required compatibility preserved                        |
| Incompatible rollback requested                  | Rollback blocked                                        |
| Database backup restored                         | Authoritative verification executed                     |
| Cluster destroyed                                | Supported reconstruction procedure available            |
| External registry unavailable                    | Approved offline images remain usable                   |
| One independent installation fails               | Other independent installations remain operational      |
| Kubernetes disabled or absent                    | Supported non-Kubernetes operation remains available    |

### PART XLVIII — EXISTING FILE RECONCILIATION

### 107\. Required treatment of existing files

| Existing file                           | Required treatment                                                        |
| --------------------------------------- | ------------------------------------------------------------------------- |
| base/api-gateway.yaml                   | Preserve workload identity; correct exposure, probes, images and scaling  |
| base/calculation-api.yaml               | Expand engine resources, health, security and lifecycle                   |
| base/sync-server.yaml                   | Reconcile identity, persistence and replica correctness                   |
| base/worker.yaml                        | Preserve singleton precaution; expand execution and termination contracts |
| base/namespace.yaml                     | Remove deployable placeholder secrets and reconcile environment identity  |
| base/network-policies.yaml              | Preserve default-deny; establish required communication                   |
| base/pod-disruption-budgets.yaml        | Remove retired selectors and establish workload-specific protection       |
| base/ingress.yaml                       | Make ingress, domain, TLS and traffic configuration portable              |
| base/tracing.yaml                       | Reconcile collector configuration and make tracing optional               |
| base/kustomization.yaml                 | Preserve consolidated architecture; compose canonical resources           |
| overlays/development/kustomization.yaml | Reconcile local images, resource allocation and HPA                       |
| overlays/staging/kustomization.yaml     | Reconcile effective configuration and deployment parity                   |
| overlays/production/kustomization.yaml  | Expand verified production protections                                    |
| stripped-path-collisions.json           | Preserve regression evidence and reconcile consumers                      |

Existing resource names shall not be cosmetically renamed.

Any necessary resource migration must establish compatibility and prevent unintended deletion, replacement or loss of persistent state.

### PART XLIX — EXPECTED CAPABILITIES

### 108\. What the expanded Kubernetes infrastructure will enable

Scalable deployment

Scale consolidated application workloads without creating a microservice for every domain.

Infrastructure security

Protected workloads, restricted networking and least-privilege access.

Distributed execution

Deploy across multiple nodes and supported failure domains.

Durable infrastructure

Integrate authoritative PostgreSQL storage and recovery.

Operational resilience

Recover workloads after interruptions without duplicating financial effects.

Configurable deployment

Compose development, production and independent installation configurations.

Sovereign operation

Operate independent clusters without mandatory central infrastructure.

Disconnected deployment

Support air-gapped installations and offline release artifacts.

Resource-aware scaling

Coordinate application replicas with database and infrastructure capacity.

Disaster recovery

Reconstruct infrastructure and verify authoritative restored state.

Failure isolation

Limit the impact of workload and installation failures.

Independent assurance

Verify actual deployed images, configuration and operational evidence.

### PART L — REPOSITORY EVIDENCE AND COMPLETION STATUS

### 109\. Repository sources inspected

All inspection during this turn was pinned to commit:

```text
8aad46673180ea86690d8fabef45ff39a4fc2e4a
```

| Repository resource           | Inspection status                     |
| ----------------------------- | ------------------------------------- |
| Kubernetes directory          | Complete recursive inventory          |
| Base manifests                | All ten files completely read         |
| Environment overlays          | All three files completely read       |
| Route collision register      | Completely read                       |
| Engine entry point            | Completely read                       |
| Sync server entry point       | First 3,500 characters inspected      |
| Database selector             | First 3,500 characters inspected      |
| Compose deployment            | First 3,500 characters inspected      |
| XTASK deployment verification | First 3,500 characters inspected      |
| Repository AGENTS             | Opening governance sections inspected |

### 110\. Completion status

Existing Kubernetes files inspected

### 14/14

Primary findings

### 22

Normative invariants

### 80

Proposed normative contracts

### 57

Implementation phases

### 65

D4 review gates

### 27

D4 certification

Pending

### 111\. Outstanding work and limitations

The complete existing Kubernetes directory was inspected before establishing the expanded architecture.

However, the complete repository-wide governance document, applicable ADRs, deployment workflows, deployment script, open pull requests, branches, work claims, container image construction, gateway implementation, synchronisation persistence implementation and all configuration consumers have not been fully audited during this turn.

The expanded directory hierarchy, optional Kubernetes components, deployment policies, workload identities, scaling architecture and recovery contracts are proposed design decisions, not claims of existing implementation.

Supporting documents have been specified but not individually authored. No repository files were modified. No Kustomize rendering, Kubernetes deployment, security enforcement test, benchmark or recovery exercise was executed.

Therefore, the existing infrastructure cannot yet be certified as production-ready or D4-complete.

### PART LI — FINAL ARCHITECTURAL PRINCIPLE

### 112\. Vimbai infrastructure separation

| Component               | Fundamental responsibility                            |
| ----------------------- | ----------------------------------------------------- |
| Ledger Core             | Financial recording integrity                         |
| Accounting              | Financial recognition and treatment                   |
| Application             | Business operation orchestration                      |
| Runtime                 | Execution and concurrency                             |
| Database                | Authoritative persistence                             |
| Security                | Application protection                                |
| Infrastructure Security | Infrastructure protection                             |
| Docker                  | Container construction                                |
| Compose                 | Single-host deployment                                |
| Monitoring              | Operational observation                               |
| Kubernetes              | Clustered deployment and infrastructure orchestration |

Vimbai Kubernetes shall become a comprehensive, scalable, resilient, secure, portable and sovereign orchestration foundation without becoming another financial engine, database, security engine or application runtime.

It shall support deployments ranging from a small independently operated cluster to geographically distributed infrastructure serving billions of financial operations, subject to verified application correctness, capacity and operational requirements.

Adding new domains should expand Vimbai's capabilities without requiring fundamental Kubernetes restructuring.

Most importantly, infrastructure failures, workload replacements, scaling operations, software upgrades and cluster recovery must never weaken Vimbai's authoritative financial guarantees.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns cluster composition and deployment evidence.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `infrastructure/kubernetes/base/kustomization.yaml:12` (`kind: Kustomization`): The Kubernetes base configuration is explicitly a Kustomization with a resource inventory.

Revision 50 source observation at 2187ba166dcc (blob 334658adcb71979db735d446d123787b0b16852d): Base uses external PostgreSQL under ADR-007; some deployment references are supplied by operators.
Proposed readiness behavior: Delivery checks must examine rendered dependencies, image IDs and exact owner checks, not YAML syntax or pod readiness alone.

Reconciliation rule: Preserve declared base resource identity and overlay edition separately from observed applied resources; static composition never proves deployment completed.

# Integration

```text
qualified release inputs and intended environment
   ↓
cluster composition and deployment evidence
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

File-specific proposed acceptance (NotRun): Given mock base and overlay inventories with changed labels but no deployment receipt, report declarations and render qualification only, runtime deployment NotRun.

Proposed acceptance IDs DR01, DR02, DR03, DR05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

---

## Revision 50: deployment and recovery qualification

**Release identity.** Freeze commit, role-to-image digests and architecture, rendered overlays and dependency references, target identity, schema generation, storage capability and approval. A static check, build, deployment request, rollout status and owner-effect smoke readback are different phases. Set Pass only after exact evidence ran for that phase. Missing cluster config or unavailable backend is NotRun/Blocked, never a successful rollout. Workloads must resolve the operator-provided ServiceAccount, approved secret references and authorised database routes from the actual pod scope. Preserve ADR-007 and distinguish legacy Neo4j Compose from a qualified hosted profile. Do not execute a fallback database or leak credentials in diagnostics.

**Operate.** Verify actual deployed digest and target namespaces for each rendered workload. Separate liveness, admission/readiness, worker store/lease compatibility, telemetry availability and financial proof. Use controlled synthetic health/read-only fixtures; external effect qualification needs separate scoped owner receipts. Bound queue growth and drain old writers before new epoch. Default-deny policies admit only approved routes, telemetry traces are redacted before export and obsolete dashboards cannot obscure missing signals. Explicitly track configuration generation and platform-specific/runtime prerequisites.

**Recovery.** Take a consistent authorised backup, hash actual bytes and prove isolated reopen from manifest plus exact scoped ledger/control/outbox cuts and receipts. Measure recovered cut and elapsed recovery under declared failure model, not merely archive age or metadata. Keep recovered site read-only until operator approval and writer fences. Roll back code only if old writer preserves current schema and immutable committed effects. Otherwise retain authorised reads, keep old writer fenced and recover forward; never discard receipts or use rollback as compensation. DR01–DR12 are synthetic acceptance fixtures and no deployment or production data mutation is authorised by this design.

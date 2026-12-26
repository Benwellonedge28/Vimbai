**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI INFRASTRUCTURE MONITORING

### Comprehensive observability, operational intelligence, performance, reliability and infrastructure assurance design

| Property                     | Specification                                                                     |
| ---------------------------- | --------------------------------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                                            |
| Target directory             | infrastructure/monitoring/                                                        |
| Master design document       | MONITORING-DESIGN.md                                                              |
| Normative contract           | MONITORING-CONTRACT.md                                                            |
| Architectural classification | Infrastructure observability and operational assurance                            |
| Development strategy         | Expand and reconcile existing implementation                                      |
| Target design readiness      | D4                                                                                |
| Verified repository commit   | effa42686c88d3f07fcc5835bb734d224a5af092                                          |
| Operating model              | Offline-first, self-hosted, distributed, federated and sovereign                  |
| Fundamental requirements     | Scalability, resilience, security, privacy, accuracy and independent verification |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory structure

I accessed the Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of `infrastructure/monitoring/` at the commit identified above.

The existing directory contains eight files and five subdirectories.

```text
infrastructure/monitoring/
├── README.md
├── alert_rules.yml
├── prometheus.yml
├── otel-collector-config.yaml
└── grafana/
    ├── dashboards/
    │   ├── vimbai-overview.json
    │   └── vimbai_overview.json
    └── provisioning/
        ├── dashboards/
        │   └── dashboards.yml
        └── datasources/
            └── prometheus.yml
```

### 2\. Existing file inventory

| File                                            | Size         |
| ----------------------------------------------- | ------------ |
| README.md                                       | 1,723 bytes  |
| alert_rules.yml                                 | 5,766 bytes  |
| prometheus.yml                                  | 3,507 bytes  |
| otel-collector-config.yaml                      | 1,169 bytes  |
| grafana/dashboards/vimbai-overview.json         | 1,854 bytes  |
| grafana/dashboards/vimbai_overview.json         | 19,657 bytes |
| grafana/provisioning/dashboards/dashboards.yml  | 144 bytes    |
| grafana/provisioning/datasources/prometheus.yml | 220 bytes    |
| Total                                           | 34,040 bytes |

This is not currently a Rust crate. It is an infrastructure configuration and operational observability directory.

It should remain an infrastructure component, without introducing a separate financial engine, application runtime, security policy engine or ledger implementation.

The existing Prometheus, Grafana and OpenTelemetry foundations shall be expanded rather than unnecessarily replaced.

### 3\. Verified existing monitoring implementation

The existing monitoring stack establishes the following responsibilities.

| Component                     | Existing responsibility                                      |
| ----------------------------- | ------------------------------------------------------------ |
| Prometheus                    | Metrics collection, time-series storage and alert evaluation |
| Grafana                       | Operational dashboards and visualisation                     |
| OpenTelemetry Collector       | Telemetry reception, processing and export                   |
| Alertmanager                  | Documented optional operational alert routing                |
| Jaeger                        | Configured distributed tracing destination                   |
| Node Exporter                 | Configured host resource metrics                             |
| Compose observability overlay | Deployment of the monitoring stack                           |

However, the existence of configuration for a component does not establish that the component is deployed, receives telemetry or operates correctly.

### 4\. Verified architectural inconsistencies

### 4.1 Monitoring still targets the retired service architecture

The current `prometheus.yml` contains individual scrape targets for:

* Accounting, NPO, banking integration and finance services.

* Fraud detection, reporting and workflow services.

* Automation, multimodal, supply chain and invoicing services.

However, the existing `infrastructure/compose/compose.yaml` explicitly states that the previous multi-service deployment was consolidated into one engine.

The actual Compose application topology contains:

| Workload | Existing deployment responsibility       |
| -------- | ---------------------------------------- |
| engine   | Consolidated application engine          |
| gateway  | Application gateway                      |
| worker   | Scheduled operations                     |
| sync     | Device synchronisation                   |
| neo4j    | Legacy database deployment configuration |
| web      | Optional Flutter web application         |

Monitoring must distinguish between a logical domain service and a physically deployed process.

Adding a new domain crate must not require creating a separate monitoring server, container, port or manually maintained scrape target.

### 4.2 Distributed tracing is not operational end to end

The existing `compose.observability.yaml` explicitly states that no OpenTelemetry exporter is linked into the application binaries and that the overlay does not enable tracing.

This is an important existing limitation.

Although the collector has a trace pipeline configured, there is no basis for claiming that Vimbai currently has end-to-end distributed tracing.

The design must establish instrumentation contracts and require actual application emission evidence before marking tracing operational.

### 4.3 Missing monitoring dependencies

The observability Compose overlay deploys only:

```text
otel-collector
prometheus
grafana
```

However, the monitoring configuration also references:

```text
alertmanager:9093
jaeger:14250
jaeger:14269
jaeger:16686
node-exporter:9100
```

These components are not provisioned by the inspected Compose overlay.

Their availability must be explicitly established, or their corresponding integrations must be disabled.

### 4.4 Incorrect memory utilisation calculation

The existing `HighMemoryUsage` alert uses:

```promql
vimbai_memory_usage_bytes /
(vimbai_memory_usage_bytes + (1 - vimbai_memory_usage_bytes))
> 0.9
```

The denominator mathematically simplifies to `1`.

This does not calculate memory utilisation and mixes incompatible quantities.

The corrected design must distinguish:

* Actual memory consumption in bytes.

* Available or allocated memory in bytes.

* Memory utilisation as a dimensionless ratio.

* Host memory versus process and container memory.

The exact corrected expression must be based on verified metric producers.

### 4.5 Financial inactivity incorrectly treated as an operational condition

The existing alert rules include:

```yaml
alert: NoJournalEntries
expr: increase(vimbai_journal_entries_total[1h]) == 0
for: 2h
```

An absence of journal entries does not necessarily indicate a malfunction.

An individual, household, organisation or government may legitimately have no financial activity for hours, days or longer.

This rule should be retired as a general infrastructure alert.

Monitoring may detect a failed posting pipeline when work is expected, but must not infer infrastructure failure merely from financial inactivity.

### 4.6 Monitoring access security

The existing Compose observability overlay contains:

```yaml
GF_SECURITY_ADMIN_PASSWORD: ${GRAFANA_PASSWORD:-admin}
GF_AUTH_ANONYMOUS_ENABLED: "true"
```

It also publishes Prometheus, Grafana and both OpenTelemetry receiver ports.

These settings require reconciliation with the Infrastructure Security design.

Anonymous dashboard access and default administrative credentials must not be accepted in production.

### 4.7 Environment identity is hardcoded

Prometheus currently establishes:

```yaml
external_labels:
  cluster: 'vimbai'
  environment: 'production'
```

The OpenTelemetry collector also assigns `production` to the deployment environment.

This would incorrectly identify development, testing, local and independently operated installations unless overridden.

Installation, environment, workload and release identities must be derived from authoritative deployment configuration.

### 4.8 Telemetry transport protection

The existing collector configures its Jaeger exporter with:

```yaml
tls:
  insecure: true
```

This is unsuitable as an unconditional production setting.

Transport authentication and encryption must follow the applicable Infrastructure Security contract.

### 4.9 Monitoring persistence and provisioning

The inspected observability overlay does not explicitly provision persistent Prometheus or Grafana storage.

It also does not mount the existing alert rules or Grafana dashboard provisioning directories.

Its Prometheus and collector configuration mounts reference repository-root files rather than the files inside `infrastructure/monitoring/`.

The effective configuration source must therefore be reconciled before this directory can be considered the authoritative deployed monitoring configuration.

### 4.10 Duplicate root-level monitoring configurations

I also inspected the repository-root files:

```text
Vimbai/
├── prometheus.yml
└── otel-collector-config.yaml
```

Both exist independently of the files under `infrastructure/monitoring/`.

The root Prometheus configuration still references retired Python services, Redis, Neo4j and service names that do not match the inspected Compose topology.

There are also conflicting collector metrics ports.

| Configuration                           | Collector metrics destination |
| --------------------------------------- | ----------------------------- |
| Root Prometheus configuration           | otel_collector:8889           |
| Infrastructure Prometheus configuration | otel-collector:8888           |
| Root collector configuration            | 0.0.0.0:8889                  |
| Infrastructure collector configuration  | 0.0.0.0:8888                  |

The two collector configurations also use different Jaeger exporters and processing pipelines.

There must be one authoritative monitoring configuration source. Deployment-specific variations should be derived from that source rather than maintained as unrelated copies.

### 4.11 Duplicate Grafana overview dashboards

Both existing dashboards were inspected.

| Dashboard            | Existing title           |
| -------------------- | ------------------------ |
| vimbai-overview.json | Vimbai Platform Overview |
| vimbai_overview.json | Vimbai Service Overview  |

The first uses metrics such as:

```text
http_server_duration_seconds_count
http_server_duration_seconds_bucket
circuit_breaker_open
```

The second uses:

```text
vimbai_http_requests_total
vimbai_http_request_duration_seconds_bucket
vimbai_db_query_duration_seconds_bucket
vimbai_transactions_total
vimbai_journal_entries_total
vimbai_donations_total
```

Their HTTP metric names and service labels are inconsistent.

The smaller dashboard also uses a nested `dashboard` JSON wrapper, while the larger dashboard uses a direct dashboard model.

Both formats must be reconciled with the actual Grafana provisioning mechanism and verified metric producers.

The existing active-services expression also counts discovered label groups rather than reliably establishing how many services are operational.

### 4.12 PostgreSQL monitoring is missing

I read the complete authoritative database selector:

```text
rust/crates/adapters/database/src/choose.rs
```

It explicitly establishes PostgreSQL as the deployment store under ADR-007, with:

```text
VIMBAI_POSTGRES_URL
```

Neo4j is no longer an ordinary deployment database.

Consequently, the monitoring architecture must support PostgreSQL deployment monitoring and SQLite local-runtime diagnostics, while retaining Neo4j monitoring only where applicable to authorised legacy migration.

### 4.13 Operational telemetry must not become financial reporting

The larger existing Grafana dashboard includes transaction counts, journal entry counts and NPO donation counts.

Such metrics must not become a parallel financial reporting system.

Operational posting throughput and processing failures may be useful infrastructure measurements. Financial balances, donation analysis, financial statements, profitability and other business information must remain within their authoritative application components.

### 5\. Verified findings register

| ID       | Finding                                                                                            | Required resolution                         |
| -------- | -------------------------------------------------------------------------------------------------- | ------------------------------------------- |
| MON-F001 | Retired service scrape targets                                                                     | Reconcile consolidated topology             |
| MON-F002 | No application trace exporter according to deployment documentation                                | Establish actual instrumentation            |
| MON-F003 | Unprovisioned monitoring dependencies                                                              | Explicit capability selection               |
| MON-F004 | Incorrect memory utilisation formula                                                               | Correct dimensional calculation             |
| MON-F005 | Journal inactivity alert                                                                           | Retire general inactivity alert             |
| MON-F006 | Default Grafana password                                                                           | Secure credential provisioning              |
| MON-F007 | Anonymous Grafana access                                                                           | Restrict production access                  |
| MON-F008 | Published telemetry receiver ports                                                                 | Restrict network exposure                   |
| MON-F009 | Hardcoded production environment                                                                   | Derive deployment identity                  |
| MON-F010 | Insecure tracing transport                                                                         | Secure exporter connections                 |
| MON-F011 | No explicit persistent monitoring volumes in overlay                                               | Establish retention and persistence         |
| MON-F012 | Alert rules not mounted by inspected overlay                                                       | Reconcile deployment bindings               |
| MON-F013 | Grafana provisioning not mounted                                                                   | Reconcile dashboard deployment              |
| MON-F014 | Duplicate root configurations                                                                      | Establish single source                     |
| MON-F015 | Conflicting collector endpoints                                                                    | Establish authoritative endpoints           |
| MON-F016 | Duplicate overview dashboards                                                                      | Reconcile dashboard ownership               |
| MON-F017 | Inconsistent metric names and labels                                                               | Establish telemetry contracts               |
| MON-F018 | PostgreSQL monitoring missing from inspected configurations                                        | Add appropriate database observability      |
| MON-F019 | Business and infrastructure metrics mixed                                                          | Establish responsibility boundaries         |
| MON-F020 | Collector filter ignores evaluation errors                                                         | Establish explicit filtering failure policy |
| MON-F021 | Collector health extension referenced without top-level definition in infrastructure configuration | Validate against pinned collector version   |
| MON-F022 | Root collector sampling comment contradicts configuration                                          | Reconcile sampling policy                   |
| MON-F023 | Root Prometheus references unmounted file-discovery targets                                        | Reconcile target discovery                  |
| MON-F024 | Service availability inferred from scrape status                                                   | Separate reachability and readiness         |

These are static inspection findings. Actual runtime effects require deployment and telemetry verification.

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 6\. Fundamental purpose

The `infrastructure/monitoring/` directory shall become Vimbai's authoritative infrastructure observability foundation.

It shall enable operators to understand whether Vimbai is functioning correctly, securely, efficiently and reliably, regardless of deployment size or location.

Its responsibilities shall encompass:

* Metrics, logs, traces, events and diagnostic evidence.

* Infrastructure and application health observation.

* Performance, concurrency and resource monitoring.

* Database and storage observability.

* Distributed and federated infrastructure monitoring.

* Offline and resource-constrained operation.

* Operational alerting and incident investigation.

* Availability, reliability and capacity planning.

* Security observability.

* Backup and recovery verification.

* Monitoring infrastructure self-observation.

* Independent operational assurance.

Monitoring must be optional for core financial operation. An unavailable monitoring system must not prevent an otherwise authorised financial transaction from being recorded.

### 7\. Architectural position

Engine

Gateway

Worker

Sync server

Local runtime

Database

Host infrastructure

Security controls

Authoritative telemetry producers

Metrics · Logs · Traces · Health · Operational evidence

OpenTelemetry and collection infrastructure

Collection · Validation · Redaction · Processing · Routing

Metrics storage

Trace storage

Log storage

Grafana and operational analysis

Dashboards · Reliability · Diagnostics · Capacity

Operational alerting and incident response

### 8\. Non-duplication boundaries

| Component               | Authoritative responsibility             | Monitoring responsibility                 |
| ----------------------- | ---------------------------------------- | ----------------------------------------- |
| Ledger Core             | Financial recording and integrity        | Observe authoritative integrity results   |
| Ledger Services         | Ledger-derived operations                | Observe execution performance             |
| Accounting              | Financial recognition and treatment      | Observe processing outcomes               |
| Reporting               | Financial statements and reports         | Observe report generation performance     |
| Analytics               | Business and financial analysis          | Infrastructure performance analysis only  |
| Intelligence            | Application intelligence                 | Consume permitted operational diagnostics |
| Audit                   | Financial and application audit evidence | Operational telemetry                     |
| Security                | Application security decisions           | Observe security outcomes                 |
| Identity                | Authentication and identity              | Observe authentication infrastructure     |
| RBAC and ABAC           | Application permissions                  | Observe enforcement availability          |
| Tenancy                 | Organisation and Book isolation          | Observe isolation failures                |
| Database                | Persistence and transaction correctness  | Observe database performance              |
| Runtime                 | Scheduling, concurrency and execution    | Observe runtime behaviour                 |
| Events                  | Application event semantics and delivery | Observe delivery performance              |
| Notifications           | Application notifications                | Infrastructure alert delivery bindings    |
| Alerts                  | Application-level alert capabilities     | Infrastructure operational alerts         |
| Offline Sync            | Synchronisation and conflict resolution  | Observe synchronisation health            |
| Cache                   | Application caching                      | Observe cache efficiency                  |
| Integrations            | External system communication            | Observe integration availability          |
| Documents               | Document lifecycle                       | Observe document processing performance   |
| Multimodal              | Content extraction and interpretation    | Observe processing workloads              |
| Docker                  | Container construction                   | Observe container execution               |
| Compose                 | Single-host orchestration                | Supply monitoring configuration           |
| Kubernetes              | Cluster orchestration                    | Supply cluster monitoring configuration   |
| Infrastructure Security | Infrastructure protection requirements   | Observe and report control evidence       |
| XTASK                   | Repository automation                    | Validate monitoring configuration         |
| Rust tests              | Independent application verification     | Consume and verify operational evidence   |

### 9\. Fundamental monitoring principle

Monitoring shall observe Vimbai's behaviour without becoming the authority that determines financial truth.

For example, a Prometheus counter may report that 10,000 journal posting operations completed. It cannot independently establish the authoritative number of committed journal entries.

Only the authoritative ledger and persistence components can establish that financial state.

### PART III — COMPREHENSIVE EXPANDED DIRECTORY STRUCTURE

### 10\. Proposed root structure

```text
infrastructure/monitoring/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── MONITORING-DESIGN.md
├── MONITORING-CONTRACT.md
├── OBSERVABILITY-ARCHITECTURE.md
├── TELEMETRY-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
│
├── prometheus.yml
├── alert_rules.yml
├── otel-collector-config.yaml
│
├── governance/
├── architecture/
├── configuration/
├── capabilities/
├── discovery/
├── telemetry/
├── instrumentation/
├── metrics/
├── logs/
├── traces/
├── profiling/
├── health/
├── collectors/
├── exporters/
├── prometheus/
├── grafana/
├── alertmanager/
├── jaeger/
├── storage/
├── queries/
├── recording_rules/
├── alerting/
├── reliability/
├── availability/
├── performance/
├── capacity/
├── resources/
├── host/
├── containers/
├── network/
├── gateway/
├── applications/
├── runtime/
├── concurrency/
├── database/
├── ledger_observation/
├── domain_observation/
├── platform_observation/
├── security/
├── privacy/
├── tenancy/
├── offline/
├── edge/
├── distributed/
├── federation/
├── sovereignty/
├── integrations/
├── synthetic/
├── diagnostics/
├── incidents/
├── recovery/
├── continuity/
├── self_monitoring/
├── evidence/
├── verification/
├── specifications/
├── contracts/
├── tests/
├── benchmarks/
├── fixtures/
├── runbooks/
└── docs/
```

The existing root configuration files shall be preserved initially as compatibility entry points.

Their long-term role shall be reconciled with the canonical configuration structure. They must not become independent copies of configuration maintained elsewhere.

No directory shall be introduced merely to create the appearance of completeness.

### PART IV — GOVERNANCE AND ARCHITECTURE

### 11\. Governance structure

```text
governance/
├── README.md
├── ownership/
│   ├── monitoring-ownership.md
│   ├── telemetry-ownership.md
│   ├── dashboard-ownership.md
│   └── alert-ownership.md
├── authority/
│   ├── operator-authority.md
│   ├── installation-authority.md
│   └── delegated-observation.md
├── changes/
│   ├── configuration-change.md
│   ├── metric-contract-change.md
│   ├── dashboard-change.md
│   └── alert-change.md
└── review/
    ├── observability-review.md
    ├── operational-review.md
    └── monitoring-cost-review.md
```

Every metric, alert, dashboard and operational signal must have a defined owner, purpose, source, expected consumers and verification requirements.

### 12\. Architecture structure

```text
architecture/
├── README.md
├── models/
│   ├── signal-architecture.md
│   ├── collection-architecture.md
│   ├── storage-architecture.md
│   ├── query-architecture.md
│   └── alerting-architecture.md
├── boundaries/
│   ├── producer-boundary.md
│   ├── collector-boundary.md
│   ├── financial-boundary.md
│   ├── security-boundary.md
│   └── installation-boundary.md
├── deployment/
│   ├── embedded-local.md
│   ├── single-host.md
│   ├── clustered.md
│   ├── distributed.md
│   ├── disconnected.md
│   └── federated.md
└── diagrams/
    ├── telemetry-flow.svg
    ├── collection-topology.svg
    └── failure-boundaries.svg
```

### 13\. Monitoring operating modes

| Mode        | Proposed capability                                   |
| ----------- | ----------------------------------------------------- |
| Disabled    | Core Vimbai operates without external monitoring      |
| Embedded    | Local diagnostics and bounded operational statistics  |
| Lightweight | Minimal host and application monitoring               |
| Standard    | Metrics, dashboards and operational alerts            |
| Extended    | Metrics, logs and distributed tracing                 |
| Clustered   | Multi-node monitoring and high availability           |
| Distributed | Independent collection across deployment boundaries   |
| Federated   | Authorised exchange of selected operational summaries |
| Air-gapped  | Entirely local collection and verification            |

These are infrastructure capability configurations, not customer or business classifications.

### PART V — CONFIGURATION AND CAPABILITY DISCOVERY

### 14\. Configuration structure

```text
configuration/
├── README.md
├── defaults/
│   ├── collection.toml
│   ├── retention.toml
│   ├── sampling.toml
│   └── resource-budgets.toml
├── deployment/
│   ├── local.toml
│   ├── single-host.toml
│   ├── clustered.toml
│   └── disconnected.toml
├── identity/
│   ├── installation-identity.md
│   ├── environment-identity.md
│   ├── workload-identity.md
│   └── release-identity.md
├── resolution/
│   ├── configuration-precedence.md
│   ├── configuration-generation.md
│   └── effective-configuration.md
└── validation/
    ├── configuration-schema.json
    ├── incompatible-capabilities.md
    └── configuration-drift.md
```

### 15\. Capabilities structure

```text
capabilities/
├── README.md
├── signals/
│   ├── metrics.toml
│   ├── logs.toml
│   ├── traces.toml
│   └── profiling.toml
├── providers/
│   ├── prometheus.toml
│   ├── grafana.toml
│   ├── opentelemetry.toml
│   ├── alertmanager.toml
│   └── jaeger.toml
└── verification/
    ├── supported-capability.md
    ├── configured-capability.md
    ├── operational-capability.md
    └── unavailable-capability.md
```

A capability shall have independently represented states:

| State        | Meaning                                |
| ------------ | -------------------------------------- |
| Unsupported  | Required implementation does not exist |
| Disabled     | Explicitly not enabled                 |
| Configured   | Configuration exists                   |
| Initialising | Not yet operational                    |
| Operational  | Verified end-to-end operation          |
| Degraded     | Partially operational                  |
| Unavailable  | Expected capability cannot operate     |
| Unknown      | Insufficient evidence                  |

A configured collector must never be presented as proof that tracing is operational.

### 16\. Discovery structure

```text
discovery/
├── README.md
├── sources/
│   ├── deployment-inventory.md
│   ├── compose-discovery.md
│   ├── kubernetes-discovery.md
│   └── local-discovery.md
├── targets/
│   ├── target-identity.md
│   ├── target-registration.md
│   ├── target-removal.md
│   └── target-capabilities.md
├── topology/
│   ├── physical-workloads.md
│   ├── logical-services.md
│   └── dependency-topology.md
└── verification/
    ├── missing-target.md
    ├── duplicate-target.md
    ├── retired-target.md
    └── unexpected-target.md
```

### 17\. Extensibility requirement

Adding a new domain crate shall not require rewriting the monitoring infrastructure.

The intended flow is:

```text
New domain capability
        │
        ▼
Authoritative service registration
        │
        ▼
Existing application execution surface
        │
        ▼
Standard telemetry contract
        │
        ▼
Existing collector and storage
        │
        ▼
Existing generic dashboards
```

Domain-specific instrumentation may be added where justified, but collection and deployment discovery shall remain generic.

### PART VI — TELEMETRY FOUNDATION

### 18\. Telemetry structure

```text
telemetry/
├── README.md
├── model/
│   ├── signal-identity.md
│   ├── signal-type.md
│   ├── signal-source.md
│   ├── signal-unit.md
│   └── signal-quality.md
├── context/
│   ├── resource-context.md
│   ├── execution-context.md
│   ├── deployment-context.md
│   └── correlation-context.md
├── lifecycle/
│   ├── emission.md
│   ├── reception.md
│   ├── validation.md
│   ├── processing.md
│   ├── export.md
│   └── expiration.md
├── quality/
│   ├── completeness.md
│   ├── freshness.md
│   ├── duplicate-observations.md
│   ├── clock-quality.md
│   └── observation-uncertainty.md
└── compatibility/
    ├── schema-versioning.md
    ├── producer-compatibility.md
    └── consumer-compatibility.md
```

### 19\. Supported operational signals

| Signal                | Purpose                                           |
| --------------------- | ------------------------------------------------- |
| Counter               | Cumulative occurrence measurement                 |
| Gauge                 | Current measured state                            |
| Histogram             | Distribution of observed values                   |
| Log                   | Structured operational record                     |
| Trace                 | Correlated execution path                         |
| Span                  | Individual execution segment                      |
| Profile               | Sampled resource consumption                      |
| Health observation    | Capability or dependency status                   |
| Operational event     | Relevant infrastructure state change              |
| Verification evidence | Result of an authoritative verification procedure |

### 20\. Proposed telemetry identity

Each applicable observation shall carry sufficient context to establish:

```text
Installation identity
Deployment environment
Workload identity
Service identity
Release identity
Signal name
Signal schema version
Observation timestamp
Observation quality
```

High-cardinality or sensitive identifiers must not be automatically attached to metrics.

Correlation identifiers may be used in restricted logs and traces where justified.

### PART VII — APPLICATION INSTRUMENTATION

### 21\. Instrumentation structure

```text
instrumentation/
├── README.md
├── contracts/
│   ├── metric-emission.md
│   ├── structured-logging.md
│   ├── trace-emission.md
│   └── health-emission.md
├── bindings/
│   ├── rust-application.md
│   ├── rust-runtime.md
│   ├── gateway.md
│   ├── flutter.md
│   └── database-adapter.md
├── context/
│   ├── context-propagation.md
│   ├── asynchronous-context.md
│   ├── distributed-context.md
│   └── untrusted-context.md
├── overhead/
│   ├── non-blocking-emission.md
│   ├── bounded-buffering.md
│   ├── disabled-instrumentation.md
│   └── backpressure.md
└── verification/
    ├── actual-signal-emission.md
    ├── correlation-verification.md
    └── instrumentation-overhead.md
```

Actual Rust instrumentation belongs in the owning Rust components or an approved shared instrumentation facility.

This directory establishes the infrastructure contracts and collection requirements.

It shall not introduce another Rust execution runtime.

### 22\. Non-blocking instrumentation

Telemetry emission must not:

* Hold a ledger transaction open while waiting for a collector.

* Block financial commitment on remote telemetry availability.

* Introduce unbounded queues.

* Perform unnecessary network operations on offline devices.

* Leak financial data through diagnostic formatting.

* Change financial calculation results.

* Change transaction ordering or idempotency semantics.

Mandatory security and financial audit records remain governed by their authoritative persistence contracts. They must not be treated as disposable telemetry.

### PART VIII — METRICS

### 23\. Metrics structure

```text
metrics/
├── README.md
├── catalogue/
│   ├── application-metrics.toml
│   ├── runtime-metrics.toml
│   ├── database-metrics.toml
│   ├── infrastructure-metrics.toml
│   └── security-metrics.toml
├── semantics/
│   ├── counters.md
│   ├── gauges.md
│   ├── histograms.md
│   ├── units.md
│   └── aggregation.md
├── labels/
│   ├── approved-labels.toml
│   ├── prohibited-labels.toml
│   ├── cardinality-budget.md
│   └── label-normalisation.md
├── lifecycle/
│   ├── metric-registration.md
│   ├── metric-deprecation.md
│   └── metric-migration.md
└── verification/
    ├── metric-type.md
    ├── metric-unit.md
    ├── counter-reset.md
    ├── histogram-aggregation.md
    └── missing-series.md
```

### 24\. Proposed metric catalogue

The following names are proposed contracts, not claims that the application currently emits them.

| Metric                                       | Type      | Unit           |
| -------------------------------------------- | --------- | -------------- |
| vimbai_http_requests_total                   | Counter   | Requests       |
| vimbai_http_request_duration_seconds         | Histogram | Seconds        |
| vimbai_http_inflight_requests                | Gauge     | Requests       |
| vimbai_operations_total                      | Counter   | Operations     |
| vimbai_operation_duration_seconds            | Histogram | Seconds        |
| vimbai_runtime_tasks_total                   | Counter   | Tasks          |
| vimbai_runtime_queue_depth                   | Gauge     | Tasks          |
| vimbai_runtime_queue_wait_seconds            | Histogram | Seconds        |
| vimbai_db_connections_in_use                 | Gauge     | Connections    |
| vimbai_db_connections_capacity               | Gauge     | Connections    |
| vimbai_db_query_duration_seconds             | Histogram | Seconds        |
| vimbai_db_transactions_total                 | Counter   | Transactions   |
| vimbai_process_memory_bytes                  | Gauge     | Bytes          |
| vimbai_process_cpu_seconds_total             | Counter   | CPU seconds    |
| vimbai_sync_pending_operations               | Gauge     | Operations     |
| vimbai_sync_operations_total                 | Counter   | Operations     |
| vimbai_telemetry_dropped_total               | Counter   | Observations   |
| vimbai_backup_last_success_timestamp_seconds | Gauge     | Unix timestamp |

Existing metric names shall be preserved where their semantics are correct and compatible.

### 25\. Metric correctness requirements

Every metric must establish:

| Property        | Requirement                      |
| --------------- | -------------------------------- |
| Name            | Stable and unambiguous           |
| Type            | Appropriate to measured quantity |
| Unit            | Explicit and consistent          |
| Producer        | Authoritative component          |
| Labels          | Bounded and approved             |
| Aggregation     | Mathematically valid             |
| Missing data    | Explicit interpretation          |
| Reset behaviour | Documented                       |
| Sampling        | Documented                       |
| Privacy         | Reviewed                         |
| Verification    | Independently testable           |

Prometheus floating-point observations must never be used as authoritative monetary values.

### PART IX — LOGGING

### 26\. Logs structure

```text
logs/
├── README.md
├── collection/
│   ├── application-logs.md
│   ├── container-logs.md
│   ├── host-logs.md
│   ├── database-logs.md
│   └── infrastructure-logs.md
├── model/
│   ├── structured-log.schema.json
│   ├── severity.md
│   ├── timestamp.md
│   ├── correlation.md
│   └── error-classification.md
├── processing/
│   ├── parsing.md
│   ├── normalisation.md
│   ├── redaction.md
│   ├── filtering.md
│   └── duplicate-handling.md
├── routing/
│   ├── local-output.md
│   ├── collector-output.md
│   └── optional-log-storage.md
├── lifecycle/
│   ├── rotation.md
│   ├── retention.md
│   └── expiration.md
└── verification/
    ├── sensitive-data-leakage.md
    ├── malformed-log.md
    └── log-storage-exhaustion.md
```

### 27\. Structured operational log example

```json
{
  "schema_version": "1",
  "severity": "WARN",
  "service": "engine",
  "component": "database_adapter",
  "operation": "commit",
  "outcome": "retryable_failure",
  "error_code": "STORE_CONNECTION_UNAVAILABLE",
  "duration_ms": 125,
  "correlation_id": "synthetic-operation-reference"
}
```

This example contains no financial amounts, account names, customer identities or credentials.

Ordinary operational logs shall not become an alternative financial audit trail.

### PART X — DISTRIBUTED TRACING

### 28\. Traces structure

```text
traces/
├── README.md
├── model/
│   ├── trace-identity.md
│   ├── span-identity.md
│   ├── parent-child-relationships.md
│   ├── span-links.md
│   └── span-status.md
├── propagation/
│   ├── http-context.md
│   ├── asynchronous-context.md
│   ├── background-context.md
│   └── cross-installation-context.md
├── sampling/
│   ├── head-sampling.md
│   ├── tail-sampling.md
│   ├── error-sampling.md
│   ├── resource-aware-sampling.md
│   └── sampling-policy.toml
├── processing/
│   ├── span-validation.md
│   ├── attribute-redaction.md
│   ├── span-filtering.md
│   └── incomplete-traces.md
└── verification/
    ├── end-to-end-trace.md
    ├── missing-span.md
    ├── invalid-context.md
    └── sampled-trace.md
```

### 29\. Example financial operation trace

### Illustrative transaction execution trace

Hypothetical timings — not measured Vimbai performance

Gateway request

100 ms

Application orchestration

82 ms

Security verification

15 ms

Accounting preparation

18 ms

Ledger validation

14 ms

Database commitment

22 ms

Response preparation

8 ms

0 ms25 ms50 ms75 ms100 ms

Tracing shall help operators identify execution bottlenecks.

A completed trace does not independently establish that a financial transaction was committed.

### PART XI — PERFORMANCE PROFILING

### 30\. Profiling structure

```text
profiling/
├── README.md
├── cpu/
│   ├── cpu-sampling.md
│   └── execution-hotspots.md
├── memory/
│   ├── allocation-profiling.md
│   ├── memory-growth.md
│   └── allocation-hotspots.md
├── concurrency/
│   ├── lock-contention.md
│   ├── blocked-execution.md
│   └── scheduling-overhead.md
├── io/
│   ├── filesystem-profiling.md
│   ├── database-io.md
│   └── network-io.md
└── protection/
    ├── profiling-authorisation.md
    ├── profiling-overhead.md
    └── sensitive-profile-data.md
```

Profiling should be optional, bounded and authorised.

Continuous profiling must not be enabled indiscriminately on constrained devices or sensitive production workloads.

### PART XII — HEALTH AND READINESS

### 31\. Health structure

```text
health/
├── README.md
├── probes/
│   ├── liveness.md
│   ├── readiness.md
│   ├── startup.md
│   └── dependency-health.md
├── capabilities/
│   ├── engine-health.md
│   ├── gateway-health.md
│   ├── worker-health.md
│   ├── sync-health.md
│   └── local-runtime-health.md
├── dependencies/
│   ├── database-health.md
│   ├── storage-health.md
│   ├── network-health.md
│   └── collector-health.md
└── verification/
    ├── false-positive-health.md
    ├── false-negative-health.md
    ├── stale-health.md
    └── partial-readiness.md
```

### 32\. Health classifications

| Observation           | Meaning                                          |
| --------------------- | ------------------------------------------------ |
| Live                  | Process responds                                 |
| Ready                 | Required dependencies and capabilities are ready |
| Starting              | Initialisation incomplete                        |
| Degraded              | Some capabilities unavailable                    |
| Unavailable           | Required capability cannot operate               |
| Unknown               | Insufficient evidence                            |
| Intentionally stopped | Workload is not expected to operate              |

A successful scrape or HTTP health response must not automatically establish database readiness, financial integrity or security readiness.

The worker shall support an appropriate progress or heartbeat observation mechanism without requiring an unnecessary public HTTP server.

### PART XIII — COLLECTION INFRASTRUCTURE

### 33\. Collectors structure

```text
collectors/
├── README.md
├── opentelemetry/
│   ├── receivers/
│   │   ├── otlp-grpc.yaml
│   │   ├── otlp-http.yaml
│   │   └── host-metrics.yaml
│   ├── processors/
│   │   ├── memory-limiter.yaml
│   │   ├── batching.yaml
│   │   ├── resource-identity.yaml
│   │   ├── redaction.yaml
│   │   └── sampling.yaml
│   ├── pipelines/
│   │   ├── metrics.yaml
│   │   ├── logs.yaml
│   │   └── traces.yaml
│   ├── extensions/
│   │   ├── health-check.yaml
│   │   └── persistent-queue.yaml
│   └── verification/
│       ├── configuration-validation.md
│       └── pipeline-validation.md
├── agents/
│   ├── local-agent.md
│   ├── host-agent.md
│   └── cluster-agent.md
└── gateways/
    ├── collection-gateway.md
    ├── aggregation-gateway.md
    └── federation-gateway.md
```

These are proposed configuration fragments. Their assembly must use a verified mechanism compatible with the pinned collector version.

### 34\. Collector processing lifecycle

Receive

Accept telemetry from authorised producers

Limit

Enforce memory and resource budgets

Validate

Check signal structure and identity

Protect

Redact prohibited information

Process

Normalise, filter and sample

Batch

Prepare bounded export batches

Export

Deliver to configured destinations

Observe

Measure collector failures and dropped data

### 35\. Exporters structure

```text
exporters/
├── README.md
├── metrics/
│   ├── prometheus-export.yaml
│   ├── remote-write.md
│   └── local-metrics.md
├── traces/
│   ├── otlp-export.yaml
│   └── trace-backend-binding.md
├── logs/
│   ├── local-log-export.md
│   └── optional-log-backend.md
├── hosts/
│   ├── node-exporter.md
│   └── platform-specific-exporters.md
├── databases/
│   ├── postgresql-exporter.md
│   └── local-database-observation.md
└── verification/
    ├── exporter-availability.md
    ├── exporter-authentication.md
    └── exporter-failure.md
```

No exporter shall be configured as mandatory unless its destination is provisioned and verified.

### PART XIV — PROMETHEUS

### 36\. Prometheus structure

```text
prometheus/
├── README.md
├── configuration/
│   ├── global.yaml
│   ├── scrape-settings.yaml
│   ├── external-labels.yaml
│   └── storage-settings.md
├── discovery/
│   ├── compose.yaml
│   ├── kubernetes.yaml
│   ├── static-targets.yaml
│   └── file-discovery.yaml
├── targets/
│   ├── applications/
│   │   ├── engine.yaml
│   │   ├── gateway.yaml
│   │   └── sync.yaml
│   ├── infrastructure/
│   │   ├── collector.yaml
│   │   ├── prometheus.yaml
│   │   └── host-exporters.yaml
│   └── databases/
│       └── postgresql.yaml
├── processing/
│   ├── relabeling.yaml
│   ├── metric-filtering.yaml
│   └── cardinality-protection.yaml
├── storage/
│   ├── retention.md
│   ├── persistence.md
│   └── remote-storage.md
└── verification/
    ├── scrape-validation.md
    ├── configuration-validation.md
    └── rule-validation.md
```

### 37\. Prometheus requirements

Prometheus shall scrape verified physical workloads and approved exporters.

Logical domains shall be distinguished using bounded, authoritative labels rather than independent scrape endpoints for every crate.

Scrape intervals, evaluation intervals, timeouts and retention shall be configurable according to deployment capacity.

### PART XV — GRAFANA

### 38\. Expanded existing Grafana structure

```text
grafana/
├── README.md
├── dashboards/
│   ├── vimbai-overview.json
│   ├── vimbai_overview.json
│   ├── overview/
│   │   ├── installation-overview.json
│   │   └── operational-health.json
│   ├── applications/
│   │   ├── engine.json
│   │   ├── gateway.json
│   │   ├── worker.json
│   │   └── sync.json
│   ├── runtime/
│   │   ├── execution.json
│   │   ├── concurrency.json
│   │   └── scheduling.json
│   ├── database/
│   │   ├── postgresql.json
│   │   ├── connections.json
│   │   └── transaction-performance.json
│   ├── infrastructure/
│   │   ├── hosts.json
│   │   ├── containers.json
│   │   ├── network.json
│   │   └── storage.json
│   ├── reliability/
│   │   ├── availability.json
│   │   ├── service-objectives.json
│   │   └── recovery.json
│   ├── security/
│   │   ├── infrastructure-security.json
│   │   └── access-observation.json
│   ├── distributed/
│   │   ├── node-health.json
│   │   ├── replication.json
│   │   └── federation.json
│   └── monitoring/
│       ├── collectors.json
│       ├── telemetry-quality.json
│       └── monitoring-resources.json
├── provisioning/
│   ├── dashboards/
│   │   └── dashboards.yml
│   └── datasources/
│       ├── prometheus.yml
│       └── optional-trace-source.yml
├── access/
│   ├── authentication.md
│   ├── operator-permissions.md
│   └── datasource-isolation.md
├── conventions/
│   ├── dashboard-identifiers.md
│   ├── panel-units.md
│   ├── dashboard-variables.md
│   └── missing-data-display.md
└── verification/
    ├── dashboard-import.md
    ├── query-validation.md
    └── datasource-validation.md
```

The two existing overview dashboards shall be reconciled. Compatible panels should be preserved, corrected and consolidated before retiring redundant definitions.

### 39\. Proposed operational dashboard

### Vimbai · Installation overview

Illustrative data

Application availability

### 99.98%

Requests per second

### 2,480

P95 request latency

### 84 ms

Request error rate

### 0.03%

Request latency — last hour

Workload readiness

Engine

Ready

Gateway

Ready

Worker

Ready

Sync server

Degraded

PostgreSQL

Ready

Collector

Ready

Resource utilisation

CPU

34%

Memory

62%

Storage

47%

Database connection pool

28%

Proposed operator-facing dashboard. Values are synthetic and do not represent a live deployment.

### PART XVI — ALERTMANAGER AND OPERATIONAL ALERTING

### 40\. Alertmanager structure

```text
alertmanager/
├── README.md
├── configuration/
│   ├── routing.yaml
│   ├── grouping.yaml
│   ├── inhibition.yaml
│   └── receivers.yaml
├── templates/
│   ├── operational-alert.tmpl
│   ├── recovery-alert.tmpl
│   └── security-alert.tmpl
├── delivery/
│   ├── local-delivery.md
│   ├── email-binding.md
│   ├── webhook-binding.md
│   └── optional-provider-binding.md
├── lifecycle/
│   ├── acknowledgement.md
│   ├── silencing.md
│   ├── escalation.md
│   └── resolution.md
└── verification/
    ├── duplicate-alert.md
    ├── failed-delivery.md
    └── resolved-alert.md
```

### 41\. Alerting structure

```text
alerting/
├── README.md
├── policies/
│   ├── severity.toml
│   ├── thresholds.toml
│   ├── evaluation-windows.toml
│   └── maintenance-windows.toml
├── rules/
│   ├── availability.yaml
│   ├── latency.yaml
│   ├── errors.yaml
│   ├── saturation.yaml
│   ├── database.yaml
│   ├── runtime.yaml
│   ├── storage.yaml
│   ├── synchronisation.yaml
│   ├── security.yaml
│   ├── recovery.yaml
│   └── telemetry.yaml
├── evaluation/
│   ├── missing-data.md
│   ├── insufficient-samples.md
│   ├── counter-reset.md
│   ├── threshold-evaluation.md
│   └── alert-correlation.md
└── verification/
    ├── alert-firing.md
    ├── alert-resolution.md
    ├── false-positive.md
    └── alert-storm.md
```

### 42\. Alert lifecycle

```text
Inactive
   │
   ▼
Condition observed
   │
   ▼
Pending
   │
   ▼
Firing
   │
   ├── Acknowledged
   ├── Temporarily silenced
   └── Escalated
   │
   ▼
Resolved
```

Acknowledging an alert does not establish that its underlying problem has been resolved.

### 43\. Operational alert catalogue

| Alert                         | Condition                                                |
| ----------------------------- | -------------------------------------------------------- |
| WorkloadUnavailable           | Expected workload unavailable                            |
| ApplicationNotReady           | Required application capability not ready                |
| DatabaseUnavailable           | Authoritative database dependency unavailable            |
| ConnectionPoolSaturated       | Sustained connection pool saturation                     |
| RuntimeQueueSaturated         | Queue approaches configured capacity                     |
| WorkerProgressStalled         | Expected work exists but progress stops                  |
| StorageCapacityLow            | Storage approaches configured safe capacity              |
| MemoryPressure                | Sustained memory pressure                                |
| ExcessiveRequestErrors        | Error rate exceeds applicable operational objective      |
| ExcessiveRequestLatency       | Latency exceeds applicable operational objective         |
| BackupOverdue                 | Required backup objective missed                         |
| RestorationVerificationFailed | Authoritative restoration verification failed            |
| LedgerVerificationFailed      | Authoritative ledger verification reported failure       |
| TelemetryUnavailable          | Expected telemetry no longer received                    |
| CollectorOverloaded           | Collector cannot process configured workload             |
| CertificateExpiryApproaching  | Applicable infrastructure certificate nearing expiration |

Thresholds shall be deployment-configurable.

No financial inactivity, low profitability, insufficient donations or other business performance condition shall become a default infrastructure alert.

### PART XVII — JAEGER AND TRACE STORAGE

### 44\. Jaeger structure

```text
jaeger/
├── README.md
├── configuration/
│   ├── receiver-binding.md
│   ├── storage-binding.md
│   └── query-binding.md
├── deployment/
│   ├── optional-local.md
│   ├── clustered.md
│   └── disconnected.md
├── retention/
│   ├── trace-retention.md
│   └── trace-expiration.md
├── access/
│   ├── trace-query-access.md
│   └── trace-data-protection.md
└── verification/
    ├── trace-ingestion.md
    ├── trace-retrieval.md
    └── unavailable-backend.md
```

Jaeger is retained as a candidate trace backend because the existing repository references it.

Its deployment, supported interfaces and compatibility with the collector must be verified before activation.

### PART XVIII — TELEMETRY STORAGE AND QUERYING

### 45\. Storage structure

```text
storage/
├── README.md
├── metrics/
│   ├── local-time-series.md
│   ├── persistent-time-series.md
│   ├── remote-storage.md
│   └── downsampling.md
├── logs/
│   ├── local-log-storage.md
│   ├── optional-indexed-storage.md
│   └── log-retention.md
├── traces/
│   ├── trace-storage.md
│   ├── trace-indexing.md
│   └── trace-retention.md
├── lifecycle/
│   ├── retention-policy.md
│   ├── compaction.md
│   ├── expiration.md
│   └── authorised-deletion.md
└── verification/
    ├── storage-exhaustion.md
    ├── retention-enforcement.md
    └── storage-recovery.md
```

Telemetry storage shall remain separate from authoritative financial storage.

### 46\. Queries structure

```text
queries/
├── README.md
├── availability/
│   ├── workload-availability.promql
│   └── readiness.promql
├── performance/
│   ├── request-rate.promql
│   ├── error-rate.promql
│   └── latency-percentiles.promql
├── resources/
│   ├── cpu-utilisation.promql
│   ├── memory-utilisation.promql
│   └── storage-utilisation.promql
├── database/
│   ├── connection-utilisation.promql
│   └── transaction-duration.promql
└── verification/
    ├── query-units.md
    ├── aggregation-correctness.md
    └── missing-data.md
```

### 47\. Recording rules structure

```text
recording_rules/
├── README.md
├── application.yaml
├── runtime.yaml
├── database.yaml
├── resources.yaml
├── reliability.yaml
├── telemetry.yaml
└── verification/
    ├── recording-rule-consistency.md
    └── aggregation-equivalence.md
```

Reusable operational calculations should have one authoritative expression where practical.

### 48\. Correct resource utilisation

The proposed memory utilisation formula is:

U_{\\text{memory}}=
\\frac{\\text{memory used in bytes}}
{\\text{applicable memory capacity in bytes}}
\\times100

### Memory utilisation calculator

Illustration of the corrected dimensional calculation

Memory capacity

2 GiB

Memory used

512 MiB

### 25.0%

1,536 MiB remaining. Display colours are illustrative, not normative alert thresholds.

The denominator must represent the applicable host, container or process capacity. Unknown or unlimited capacity must not be silently interpreted as zero.

### PART XIX — RELIABILITY AND AVAILABILITY

### 49\. Reliability structure

```text
reliability/
├── README.md
├── indicators/
│   ├── availability-indicator.md
│   ├── latency-indicator.md
│   ├── successful-operation-indicator.md
│   └── freshness-indicator.md
├── objectives/
│   ├── service-objectives.toml
│   ├── objective-windows.md
│   └── objective-applicability.md
├── budgets/
│   ├── error-budget.md
│   ├── burn-rate.md
│   └── budget-exhaustion.md
└── verification/
    ├── indicator-correctness.md
    └── objective-compliance.md
```

### 50\. Availability structure

```text
availability/
├── README.md
├── workloads/
│   ├── expected-workload.md
│   ├── workload-availability.md
│   └── workload-degradation.md
├── dependencies/
│   ├── dependency-availability.md
│   └── dependency-impact.md
├── measurement/
│   ├── observation-window.md
│   ├── planned-maintenance.md
│   ├── unplanned-interruption.md
│   └── unknown-availability.md
└── verification/
    ├── availability-measurement.md
    └── partial-outage.md
```

### 51\. Configurable service objectives

### Availability objective and downtime budget

Availability objective

99%

99.9%

99.95%

99.99%

99.999%

Measurement window

7 days30 days365 days

Permitted unavailability within selected window

### 43.20 minutes

Illustrative time-based availability budget. Actual service objectives must define eligibility, exclusions and measurement methodology.

No universal availability objective shall be hardcoded across all Vimbai installations.

### PART XX — PERFORMANCE AND CAPACITY

### 52\. Performance structure

```text
performance/
├── README.md
├── latency/
│   ├── request-latency.md
│   ├── operation-latency.md
│   ├── database-latency.md
│   └── queue-latency.md
├── throughput/
│   ├── request-throughput.md
│   ├── operation-throughput.md
│   └── background-throughput.md
├── saturation/
│   ├── cpu-saturation.md
│   ├── memory-saturation.md
│   ├── connection-saturation.md
│   └── queue-saturation.md
└── analysis/
    ├── bottleneck-identification.md
    ├── performance-regression.md
    └── baseline-comparison.md
```

### 53\. Capacity structure

```text
capacity/
├── README.md
├── inventory/
│   ├── compute-capacity.md
│   ├── memory-capacity.md
│   ├── storage-capacity.md
│   └── network-capacity.md
├── utilisation/
│   ├── current-utilisation.md
│   ├── peak-utilisation.md
│   └── sustained-utilisation.md
├── planning/
│   ├── growth-estimation.md
│   ├── capacity-exhaustion.md
│   └── scaling-evidence.md
└── verification/
    ├── capacity-measurement.md
    └── scaling-verification.md
```

Capacity planning shall support infrastructure decisions without implementing another application scheduler or financial forecasting engine.

### PART XXI — INFRASTRUCTURE RESOURCE MONITORING

### 54\. Resources structure

```text
resources/
├── README.md
├── compute/
│   ├── cpu.md
│   ├── threads.md
│   └── processes.md
├── memory/
│   ├── resident-memory.md
│   ├── allocated-memory.md
│   ├── memory-pressure.md
│   └── memory-limits.md
├── storage/
│   ├── filesystem-capacity.md
│   ├── disk-io.md
│   ├── inode-capacity.md
│   └── storage-latency.md
├── network/
│   ├── bandwidth.md
│   ├── connections.md
│   └── packet-loss.md
└── energy/
    ├── power-availability.md
    ├── energy-consumption.md
    └── battery-capability.md
```

Energy and battery observations shall be available only where supported by the actual hardware and operating system.

### 55\. Host structure

```text
host/
├── README.md
├── linux/
│   ├── host-metrics.md
│   ├── filesystem-metrics.md
│   └── kernel-pressure.md
├── other_platforms/
│   ├── supported-capabilities.md
│   └── platform-specific-bindings.md
├── lifecycle/
│   ├── host-startup.md
│   ├── host-restart.md
│   └── host-unavailability.md
└── verification/
    ├── host-observation.md
    └── unsupported-host-metric.md
```

### 56\. Containers structure

```text
containers/
├── README.md
├── lifecycle/
│   ├── container-startup.md
│   ├── container-restart.md
│   ├── container-termination.md
│   └── restart-loop.md
├── resources/
│   ├── cpu-utilisation.md
│   ├── memory-utilisation.md
│   ├── filesystem-utilisation.md
│   └── resource-throttling.md
├── identity/
│   ├── image-identity.md
│   └── workload-identity.md
└── verification/
    ├── container-health.md
    └── container-resource-evidence.md
```

### 57\. Network structure

```text
network/
├── README.md
├── connectivity/
│   ├── internal-connectivity.md
│   ├── external-connectivity.md
│   ├── dns-resolution.md
│   └── dependency-reachability.md
├── performance/
│   ├── connection-latency.md
│   ├── network-throughput.md
│   └── connection-failures.md
├── security/
│   ├── tls-observation.md
│   ├── certificate-validity.md
│   └── network-policy-evidence.md
└── verification/
    ├── network-partition.md
    └── connectivity-restoration.md
```

### PART XXII — APPLICATION AND GATEWAY OBSERVABILITY

### 58\. Gateway structure

```text
gateway/
├── README.md
├── requests/
│   ├── request-rate.md
│   ├── response-status.md
│   ├── request-duration.md
│   └── inflight-requests.md
├── routing/
│   ├── route-resolution.md
│   ├── upstream-availability.md
│   └── upstream-errors.md
├── protection/
│   ├── rejected-requests.md
│   ├── rate-limit-observation.md
│   └── authentication-outcomes.md
└── verification/
    ├── route-metric-coverage.md
    └── sensitive-request-exclusion.md
```

### 59\. Applications structure

```text
applications/
├── README.md
├── engine/
│   ├── engine-readiness.md
│   ├── operation-throughput.md
│   ├── operation-duration.md
│   └── operation-outcomes.md
├── worker/
│   ├── worker-heartbeat.md
│   ├── scheduled-work.md
│   ├── completed-work.md
│   └── failed-work.md
├── sync/
│   ├── connection-health.md
│   ├── synchronisation-progress.md
│   └── synchronisation-errors.md
├── local_runtime/
│   ├── local-health.md
│   ├── local-resource-usage.md
│   └── local-diagnostics.md
├── web/
│   ├── application-delivery.md
│   ├── frontend-availability.md
│   └── optional-client-performance.md
└── maintenance/
    ├── migration-observation.md
    ├── backup-observation.md
    └── restoration-observation.md
```

Frontend telemetry shall be optional and privacy-preserving. It must not introduce behavioural tracking unrelated to operational reliability.

### PART XXIII — RUNTIME AND CONCURRENCY

### 60\. Runtime structure

```text
runtime/
├── README.md
├── execution/
│   ├── active-execution.md
│   ├── completed-execution.md
│   ├── failed-execution.md
│   └── cancelled-execution.md
├── scheduling/
│   ├── scheduled-tasks.md
│   ├── scheduling-delay.md
│   └── missed-schedules.md
├── queues/
│   ├── queue-depth.md
│   ├── queue-capacity.md
│   ├── queue-wait-time.md
│   └── queue-age.md
├── resilience/
│   ├── retry-observation.md
│   ├── timeout-observation.md
│   ├── circuit-breaker-observation.md
│   └── recovery-observation.md
└── verification/
    ├── execution-observation.md
    └── stalled-runtime.md
```

### 61\. Concurrency structure

```text
concurrency/
├── README.md
├── execution/
│   ├── active-tasks.md
│   ├── concurrent-operations.md
│   └── execution-capacity.md
├── contention/
│   ├── lock-wait.md
│   ├── lock-contention.md
│   ├── database-contention.md
│   └── optimistic-conflicts.md
├── coordination/
│   ├── lease-observation.md
│   ├── fencing-observation.md
│   └── authority-conflicts.md
├── protection/
│   ├── backpressure-observation.md
│   ├── starvation-observation.md
│   └── deadlock-observation.md
└── verification/
    ├── contention-metrics.md
    └── concurrency-overhead.md
```

Monitoring shall observe concurrency outcomes. It shall not implement locks, transaction isolation, scheduling, distributed consensus or fencing algorithms.

### PART XXIV — DATABASE OBSERVABILITY

### 62\. Database structure

```text
database/
├── README.md
├── postgresql/
│   ├── connections/
│   │   ├── active-connections.md
│   │   ├── connection-capacity.md
│   │   └── connection-wait.md
│   ├── transactions/
│   │   ├── transaction-rate.md
│   │   ├── transaction-duration.md
│   │   ├── rollback-observation.md
│   │   └── isolation-conflicts.md
│   ├── storage/
│   │   ├── database-size.md
│   │   ├── write-ahead-log.md
│   │   └── temporary-storage.md
│   ├── maintenance/
│   │   ├── vacuum-observation.md
│   │   ├── checkpoint-observation.md
│   │   └── index-observation.md
│   └── replication/
│       ├── replication-health.md
│       └── replication-lag.md
├── sqlite/
│   ├── local-database-health.md
│   ├── transaction-duration.md
│   ├── busy-observation.md
│   ├── wal-observation.md
│   └── local-storage-usage.md
├── legacy/
│   └── neo4j-migration-observation.md
├── protection/
│   ├── restricted-observation-role.md
│   ├── query-text-redaction.md
│   └── financial-data-exclusion.md
└── verification/
    ├── database-metric-correctness.md
    ├── connection-exhaustion.md
    └── database-interruption.md
```

### 63\. Database monitoring restrictions

Database monitoring shall use appropriately restricted observation permissions.

It must not routinely read customer journal lines, account balances, financial statements, document contents or personal information.

Query text and parameter values must be excluded or appropriately sanitised.

Monitoring shall not introduce another database adapter.

### PART XXV — LEDGER OBSERVATION

### 64\. Ledger observation structure

```text
ledger_observation/
├── README.md
├── operations/
│   ├── posting-throughput.md
│   ├── posting-duration.md
│   ├── posting-outcomes.md
│   └── reversal-operation-observation.md
├── integrity/
│   ├── authoritative-verification-binding.md
│   ├── verification-result-observation.md
│   ├── verification-freshness.md
│   └── integrity-failure-observation.md
├── concurrency/
│   ├── posting-contention.md
│   ├── predecessor-conflicts.md
│   └── idempotency-outcomes.md
├── recovery/
│   ├── uncertain-commit-observation.md
│   ├── recovery-progress.md
│   └── restoration-verification.md
└── verification/
    ├── non-duplication.md
    ├── financial-data-exclusion.md
    └── authoritative-evidence-binding.md
```

### 65\. Ledger guarantees and monitoring boundaries

| Guarantee      | Permitted monitoring responsibility                         |
| -------------- | ----------------------------------------------------------- |
| Atomicity      | Observe transaction outcomes and authoritative test results |
| Consistency    | Observe reported invariant violations                       |
| Isolation      | Observe contention and isolation conflicts                  |
| Durability     | Observe persistence and recovery evidence                   |
| Immutability   | Observe authoritative integrity verification                |
| Determinism    | Observe reproducibility verification results                |
| Idempotency    | Observe duplicate and replay outcomes                       |
| Traceability   | Correlate operational execution                             |
| Recoverability | Observe recovery and restoration progress                   |

Monitoring shall not independently implement double-entry validation, account balances, hash chains, journal reversal, financial reconciliation or ledger commitment.

A green dashboard cannot certify financial correctness.

### PART XXVI — DOMAIN AND PLATFORM OBSERVATION

### 66\. Domain observation structure

```text
domain_observation/
├── README.md
├── generic/
│   ├── operation-count.md
│   ├── operation-duration.md
│   ├── operation-outcome.md
│   └── dependency-failure.md
├── financial/
│   ├── accounting-processing.md
│   ├── reporting-processing.md
│   ├── calculation-processing.md
│   └── reconciliation-processing.md
├── automation/
│   ├── scheduled-operation-progress.md
│   └── workflow-execution.md
├── data/
│   ├── import-processing.md
│   ├── export-processing.md
│   └── migration-processing.md
└── multimodal/
    ├── extraction-duration.md
    ├── processing-throughput.md
    └── processing-failures.md
```

Domain observation shall use generic operation contracts wherever possible.

New domains shall be discovered through authoritative registration rather than requiring independent monitoring implementations.

### 67\. Platform observation structure

```text
platform_observation/
├── README.md
├── identity/
│   ├── authentication-availability.md
│   └── authentication-outcomes.md
├── access_control/
│   ├── decision-duration.md
│   └── enforcement-availability.md
├── tenancy/
│   └── isolation-observation.md
├── documents/
│   ├── document-processing.md
│   └── storage-availability.md
├── events/
│   ├── event-delivery.md
│   ├── event-backlog.md
│   └── event-failures.md
├── cache/
│   ├── cache-hits.md
│   ├── cache-misses.md
│   └── cache-evictions.md
├── integrations/
│   ├── integration-availability.md
│   └── integration-failures.md
└── notifications/
    ├── delivery-duration.md
    └── delivery-outcomes.md
```

These observations must be connected to actual authoritative producers before being enabled.

### PART XXVII — SECURITY, PRIVACY AND TENANCY

### 68\. Security structure

```text
security/
├── README.md
├── collection/
│   ├── producer-authentication.md
│   ├── collector-authentication.md
│   └── restricted-receivers.md
├── transport/
│   ├── tls-binding.md
│   └── authenticated-export.md
├── access/
│   ├── dashboard-access.md
│   ├── query-access.md
│   ├── log-access.md
│   └── trace-access.md
├── observation/
│   ├── security-decision-outcomes.md
│   ├── infrastructure-control-evidence.md
│   └── security-incident-signals.md
└── verification/
    ├── unauthorised-telemetry.md
    ├── unauthorised-query.md
    └── credential-exposure.md
```

Infrastructure Security remains authoritative for infrastructure protection requirements.

Monitoring shall provide the associated observation, dashboard and alerting bindings.

### 69\. Privacy structure

```text
privacy/
├── README.md
├── classification/
│   ├── operational-data.md
│   ├── sensitive-operational-data.md
│   └── prohibited-telemetry.md
├── protection/
│   ├── source-redaction.md
│   ├── collector-redaction.md
│   ├── attribute-allowlisting.md
│   └── data-minimisation.md
├── lifecycle/
│   ├── retention.md
│   ├── authorised-disclosure.md
│   └── authorised-expiration.md
└── verification/
    ├── personal-data-leakage.md
    ├── financial-data-leakage.md
    └── secret-leakage.md
```

### 70\. Prohibited ordinary telemetry

| Information                     | Default treatment    |
| ------------------------------- | -------------------- |
| Passwords                       | Never collect        |
| Authentication tokens           | Never collect        |
| Private cryptographic keys      | Never collect        |
| Database credentials            | Never collect        |
| Financial transaction amounts   | Exclude              |
| Account balances                | Exclude              |
| Journal descriptions            | Exclude              |
| Bank account identifiers        | Exclude              |
| Personal identification numbers | Exclude              |
| Document contents               | Exclude              |
| OCR-extracted content           | Exclude              |
| Raw request and response bodies | Exclude              |
| Customer names                  | Exclude              |
| Unbounded customer identifiers  | Exclude from metrics |

Sensitive diagnostic investigations require separate authorisation, narrowly scoped collection and appropriate evidence handling.

### 71\. Tenancy structure

```text
tenancy/
├── README.md
├── boundaries/
│   ├── installation-boundary.md
│   ├── organisation-boundary.md
│   └── book-boundary.md
├── access/
│   ├── operator-observation.md
│   ├── delegated-observation.md
│   └── restricted-diagnostics.md
├── aggregation/
│   ├── privacy-preserving-aggregation.md
│   ├── cross-tenant-aggregation.md
│   └── cardinality-protection.md
└── verification/
    ├── cross-tenant-disclosure.md
    └── unauthorised-diagnostics.md
```

Grafana folders and dashboard variables alone do not establish strong tenant isolation.

Where tenant-specific operational diagnostics are supported, the underlying datasource and query access must enforce the applicable isolation boundary.

### PART XXVIII — OFFLINE AND EDGE MONITORING

### 72\. Offline structure

```text
offline/
├── README.md
├── collection/
│   ├── disconnected-collection.md
│   ├── local-observations.md
│   └── local-health.md
├── buffering/
│   ├── bounded-buffer.md
│   ├── persistent-buffer.md
│   ├── buffer-expiration.md
│   └── buffer-exhaustion.md
├── reconnection/
│   ├── optional-telemetry-export.md
│   ├── duplicate-observations.md
│   ├── delayed-observations.md
│   └── observation-freshness.md
└── verification/
    ├── disconnected-operation.md
    ├── prolonged-disconnection.md
    └── reconnect-after-interruption.md
```

### 73\. Edge structure

```text
edge/
├── README.md
├── devices/
│   ├── mobile-device.md
│   ├── desktop-device.md
│   ├── embedded-host.md
│   └── constrained-server.md
├── resources/
│   ├── memory-budget.md
│   ├── storage-budget.md
│   ├── energy-budget.md
│   └── bandwidth-budget.md
├── collection/
│   ├── adaptive-collection.md
│   ├── reduced-sampling.md
│   └── local-diagnostics.md
└── verification/
    ├── low-memory-operation.md
    ├── intermittent-power.md
    └── limited-connectivity.md
```

### 74\. Resource-constrained monitoring behaviour

Normal resources

Full configured telemetry

Resource pressure

Reduce optional sampling and collection

Severe resource pressure

Suspend expensive optional telemetry

Disconnected

Retain bounded local diagnostics

Recovery

Resume configured monitoring gradually

A small offline mobile device must not be required to run Prometheus, Grafana, Jaeger or a full OpenTelemetry infrastructure stack.

The local runtime shall remain capable of lightweight diagnostics without mandatory cloud connectivity.

### PART XXIX — DISTRIBUTED AND FEDERATED MONITORING

### 75\. Distributed structure

```text
distributed/
├── README.md
├── nodes/
│   ├── node-identity.md
│   ├── node-health.md
│   ├── node-capacity.md
│   └── node-unavailability.md
├── topology/
│   ├── cluster-topology.md
│   ├── workload-placement.md
│   └── dependency-topology.md
├── collection/
│   ├── distributed-collection.md
│   ├── collector-redundancy.md
│   ├── duplicate-scraping.md
│   └── aggregation-boundaries.md
├── partitions/
│   ├── partition-observation.md
│   ├── stale-node-evidence.md
│   └── partition-recovery.md
└── verification/
    ├── partial-failure.md
    ├── collector-failover.md
    └── distributed-observation.md
```

### 76\. Federation structure

```text
federation/
├── README.md
├── authority/
│   ├── independent-monitoring-authority.md
│   ├── authorised-observation-exchange.md
│   └── observation-revocation.md
├── exchange/
│   ├── aggregated-metrics.md
│   ├── operational-status.md
│   ├── restricted-evidence.md
│   └── exchange-freshness.md
├── isolation/
│   ├── independent-storage.md
│   ├── independent-credentials.md
│   └── independent-alerting.md
└── verification/
    ├── disconnected-peer.md
    ├── compromised-peer.md
    └── revoked-observation-access.md
```

### 77\. Federated monitoring architecture

Installation A

Local collection

Local storage

Local dashboards

Installation B

Local collection

Local storage

Local dashboards

Installation C

Local collection

Local storage

Local dashboards

Installation D

Local collection

Local storage

Local dashboards

Optional authorised operational summary exchange

No mandatory central monitoring authority

Each installation shall remain independently observable.

Loss of connectivity to a federation peer shall not automatically disable local monitoring or financial operations.

### PART XXX — SOVEREIGNTY AND INTEGRATIONS

### 78\. Sovereignty structure

```text
sovereignty/
├── README.md
├── ownership/
│   ├── telemetry-ownership.md
│   ├── monitoring-administration.md
│   └── independent-storage.md
├── residency/
│   ├── telemetry-location.md
│   ├── cross-border-export.md
│   └── local-retention.md
├── independence/
│   ├── provider-neutrality.md
│   ├── offline-installation.md
│   └── monitoring-portability.md
└── verification/
    ├── independent-operation.md
    └── external-dependency-disclosure.md
```

### 79\. Integrations structure

```text
integrations/
├── README.md
├── infrastructure/
│   ├── DOCKER-INTEGRATION.md
│   ├── COMPOSE-INTEGRATION.md
│   ├── KUBERNETES-INTEGRATION.md
│   └── SECURITY-INTEGRATION.md
├── kernel/
│   ├── LEDGER-CORE-INTEGRATION.md
│   └── LEDGER-SERVICES-INTEGRATION.md
├── execution/
│   ├── APPLICATION-INTEGRATION.md
│   ├── RUNTIME-INTEGRATION.md
│   ├── WORKER-INTEGRATION.md
│   └── LOCAL-RUNTIME-INTEGRATION.md
├── adapters/
│   ├── DATABASE-INTEGRATION.md
│   ├── GATEWAY-INTEGRATION.md
│   └── WIRE-INTEGRATION.md
├── domains/
│   ├── SECURITY-INTEGRATION.md
│   ├── AUDIT-INTEGRATION.md
│   ├── ACCOUNTING-INTEGRATION.md
│   └── REPORTING-INTEGRATION.md
├── platform/
│   ├── EVENTS-INTEGRATION.md
│   ├── OFFLINE-SYNC-INTEGRATION.md
│   ├── NOTIFICATIONS-INTEGRATION.md
│   ├── TENANCY-INTEGRATION.md
│   └── CACHE-INTEGRATION.md
└── engineering/
    ├── XTASK-INTEGRATION.md
    ├── RUST-TESTS-INTEGRATION.md
    └── CI-INTEGRATION.md
```

Interfaces for proposed or unpublished components shall remain provisional until their actual contracts are available.

### PART XXXI — SYNTHETIC MONITORING AND DIAGNOSTICS

### 80\. Synthetic structure

```text
synthetic/
├── README.md
├── probes/
│   ├── endpoint-availability.md
│   ├── dependency-connectivity.md
│   ├── authentication-availability.md
│   └── telemetry-pipeline.md
├── scenarios/
│   ├── synthetic-request.md
│   ├── synthetic-read-operation.md
│   └── isolated-financial-test.md
├── isolation/
│   ├── synthetic-identities.md
│   ├── synthetic-books.md
│   └── synthetic-environments.md
└── verification/
    ├── probe-correctness.md
    └── production-data-protection.md
```

Synthetic monitoring must never create ordinary financial transactions in a customer's real Book merely to verify that the system is operational.

Financial write probes shall run only in explicitly isolated and authorised test environments.

### 81\. Diagnostics structure

```text
diagnostics/
├── README.md
├── collection/
│   ├── configuration-summary.md
│   ├── dependency-summary.md
│   ├── resource-summary.md
│   └── workload-summary.md
├── correlation/
│   ├── operation-correlation.md
│   ├── error-correlation.md
│   └── incident-correlation.md
├── bundles/
│   ├── diagnostic-manifest.schema.json
│   ├── diagnostic-redaction.md
│   ├── diagnostic-export.md
│   └── diagnostic-integrity.md
└── verification/
    ├── diagnostic-completeness.md
    └── sensitive-diagnostic-exclusion.md
```

Diagnostic bundles shall be locally inspectable and exportable under explicit authority.

External submission must not be mandatory.

### PART XXXII — INCIDENTS, RECOVERY AND CONTINUITY

### 82\. Incidents structure

```text
incidents/
├── README.md
├── detection/
│   ├── operational-failure.md
│   ├── dependency-failure.md
│   └── performance-degradation.md
├── investigation/
│   ├── incident-timeline.md
│   ├── signal-correlation.md
│   └── affected-workloads.md
├── response/
│   ├── incident-notification.md
│   ├── operator-acknowledgement.md
│   └── response-observation.md
└── review/
    ├── incident-report.md
    ├── detection-effectiveness.md
    └── corrective-action-verification.md
```

Security incident response remains governed by Infrastructure Security and the authoritative Security components.

### 83\. Recovery structure

```text
recovery/
├── README.md
├── monitoring/
│   ├── collector-recovery.md
│   ├── metrics-storage-recovery.md
│   ├── dashboard-recovery.md
│   └── alerting-recovery.md
├── application/
│   ├── workload-recovery-observation.md
│   ├── database-recovery-observation.md
│   └── synchronisation-recovery-observation.md
├── financial/
│   ├── ledger-verification-binding.md
│   ├── recovery-outcome-binding.md
│   └── restoration-evidence.md
└── verification/
    ├── recovery-completeness.md
    ├── recovered-telemetry.md
    └── recovery-duration.md
```

### 84\. Continuity structure

```text
continuity/
├── README.md
├── requirements/
│   ├── monitoring-continuity.md
│   ├── independent-operation.md
│   └── degraded-observation.md
├── failures/
│   ├── collector-failure.md
│   ├── storage-failure.md
│   ├── dashboard-failure.md
│   └── alert-delivery-failure.md
└── exercises/
    ├── monitoring-outage.md
    ├── disconnected-installation.md
    └── infrastructure-recovery.md
```

Loss of monitoring history must not be confused with loss of authoritative financial records.

### PART XXXIII — MONITORING THE MONITORING SYSTEM

### 85\. Self-monitoring structure

```text
self_monitoring/
├── README.md
├── collectors/
│   ├── received-signals.md
│   ├── exported-signals.md
│   ├── rejected-signals.md
│   ├── dropped-signals.md
│   └── collector-resources.md
├── prometheus/
│   ├── scrape-health.md
│   ├── active-series.md
│   ├── rule-evaluation.md
│   └── storage-health.md
├── grafana/
│   ├── dashboard-availability.md
│   ├── query-performance.md
│   └── datasource-health.md
├── alertmanager/
│   ├── alert-delivery.md
│   ├── notification-failures.md
│   └── alert-queue.md
└── verification/
    ├── monitoring-blindness.md
    ├── telemetry-loss.md
    └── independent-health-check.md
```

### 86\. Telemetry quality dashboard

### Telemetry pipeline health

Synthetic example

Received

100,000

Exported

98,500

Filtered by policy

1,200

Dropped unexpectedly

300

Unexpected loss

### 0.3%

Policy-filtered

### 1.2%

Illustrates why intentional filtering and unexpected telemetry loss must be measured separately.

Monitoring must explicitly report its own blind spots.

An absence of alerts may mean that the monitoring system itself has failed.

### PART XXXIV — EVIDENCE AND INDEPENDENT VERIFICATION

### 87\. Evidence structure

```text
evidence/
├── README.md
├── provenance/
│   ├── source-identity.md
│   ├── release-identity.md
│   ├── configuration-identity.md
│   └── observation-time.md
├── operational/
│   ├── health-evidence.md
│   ├── performance-evidence.md
│   ├── availability-evidence.md
│   └── recovery-evidence.md
├── verification/
│   ├── verification-result.md
│   ├── evidence-completeness.md
│   └── evidence-freshness.md
└── schemas/
    ├── observation-evidence.schema.json
    └── operational-assurance.schema.json
```

### 88\. Verification structure

```text
verification/
├── README.md
├── static/
│   ├── configuration-validation.md
│   ├── metric-contract-validation.md
│   ├── dashboard-validation.md
│   └── alert-rule-validation.md
├── deployment/
│   ├── rendered-compose.md
│   ├── rendered-kubernetes.md
│   ├── target-discovery.md
│   └── effective-configuration.md
├── end_to_end/
│   ├── metric-emission-to-query.md
│   ├── log-emission-to-query.md
│   ├── trace-emission-to-query.md
│   └── alert-condition-to-delivery.md
├── resilience/
│   ├── collector-interruption.md
│   ├── storage-exhaustion.md
│   ├── monitoring-network-partition.md
│   └── monitoring-recovery.md
├── security/
│   ├── telemetry-redaction.md
│   ├── query-authorisation.md
│   └── cross-installation-isolation.md
└── financial/
    ├── monitoring-independence.md
    ├── ledger-non-interference.md
    └── authoritative-evidence-binding.md
```

Verification outcomes shall distinguish passed, failed, blocked, indeterminate, skipped and not applicable.

A missing telemetry producer must not result in a passing end-to-end monitoring test.

### PART XXXV — MACHINE-READABLE SPECIFICATIONS

### 89\. Specifications structure

```text
specifications/
├── telemetry/
│   ├── signal.schema.json
│   ├── metric.schema.json
│   ├── log.schema.json
│   └── trace-binding.schema.json
├── identity/
│   ├── installation.schema.json
│   ├── workload.schema.json
│   └── observation-context.schema.json
├── discovery/
│   ├── target.schema.json
│   └── capability.schema.json
├── configuration/
│   ├── monitoring-config.schema.json
│   ├── resource-budget.schema.json
│   └── retention-policy.schema.json
├── alerting/
│   ├── operational-alert.schema.json
│   ├── threshold-policy.schema.json
│   └── delivery-result.schema.json
├── reliability/
│   ├── service-indicator.schema.json
│   ├── service-objective.schema.json
│   └── reliability-evidence.schema.json
└── assurance/
    ├── verification-result.schema.json
    └── monitoring-readiness.schema.json
```

Existing authoritative OpenTelemetry, Prometheus and application schemas shall be referenced rather than unnecessarily recreated.

Vimbai-specific schemas shall cover only genuinely required additional contracts.

### PART XXXVI — NORMATIVE CONTRACTS

### 90\. Contracts structure

```text
contracts/
├── MONITORING-OWNERSHIP-CONTRACT.md
├── OBSERVABILITY-BOUNDARY-CONTRACT.md
├── CONFIGURATION-CONTRACT.md
├── CAPABILITY-CONTRACT.md
├── DISCOVERY-CONTRACT.md
├── TELEMETRY-CONTRACT.md
├── INSTRUMENTATION-CONTRACT.md
├── METRIC-CONTRACT.md
├── LOGGING-CONTRACT.md
├── TRACING-CONTRACT.md
├── PROFILING-CONTRACT.md
├── HEALTH-CONTRACT.md
├── COLLECTION-CONTRACT.md
├── EXPORT-CONTRACT.md
├── PROMETHEUS-CONTRACT.md
├── GRAFANA-CONTRACT.md
├── ALERTING-CONTRACT.md
├── TRACE-STORAGE-CONTRACT.md
├── TELEMETRY-STORAGE-CONTRACT.md
├── QUERY-CONTRACT.md
├── RECORDING-RULE-CONTRACT.md
├── RELIABILITY-CONTRACT.md
├── AVAILABILITY-CONTRACT.md
├── PERFORMANCE-CONTRACT.md
├── CAPACITY-CONTRACT.md
├── RESOURCE-OBSERVATION-CONTRACT.md
├── HOST-OBSERVATION-CONTRACT.md
├── CONTAINER-OBSERVATION-CONTRACT.md
├── NETWORK-OBSERVATION-CONTRACT.md
├── GATEWAY-OBSERVATION-CONTRACT.md
├── APPLICATION-OBSERVATION-CONTRACT.md
├── RUNTIME-OBSERVATION-CONTRACT.md
├── CONCURRENCY-OBSERVATION-CONTRACT.md
├── DATABASE-OBSERVATION-CONTRACT.md
├── LEDGER-OBSERVATION-CONTRACT.md
├── DOMAIN-OBSERVATION-CONTRACT.md
├── PLATFORM-OBSERVATION-CONTRACT.md
├── SECURITY-OBSERVATION-CONTRACT.md
├── TELEMETRY-PRIVACY-CONTRACT.md
├── TENANCY-OBSERVATION-CONTRACT.md
├── OFFLINE-MONITORING-CONTRACT.md
├── EDGE-MONITORING-CONTRACT.md
├── DISTRIBUTED-MONITORING-CONTRACT.md
├── FEDERATED-MONITORING-CONTRACT.md
├── SOVEREIGN-MONITORING-CONTRACT.md
├── SYNTHETIC-MONITORING-CONTRACT.md
├── DIAGNOSTICS-CONTRACT.md
├── INCIDENT-OBSERVATION-CONTRACT.md
├── RECOVERY-OBSERVATION-CONTRACT.md
├── CONTINUITY-CONTRACT.md
├── SELF-MONITORING-CONTRACT.md
├── OPERATIONAL-EVIDENCE-CONTRACT.md
└── MONITORING-VERIFICATION-CONTRACT.md
```

Each normative requirement shall have one authoritative location. The master design shall reference these contracts without creating competing definitions.

### PART XXXVII — TESTING AND BENCHMARKS

### 91\. Tests structure

```text
tests/
├── README.md
├── configuration/
│   ├── prometheus-validation.md
│   ├── collector-validation.md
│   ├── grafana-validation.md
│   └── alertmanager-validation.md
├── metrics/
│   ├── counter-reset.md
│   ├── histogram-aggregation.md
│   ├── unit-correctness.md
│   └── missing-series.md
├── rules/
│   ├── availability.test.yml
│   ├── latency.test.yml
│   ├── resources.test.yml
│   └── database.test.yml
├── pipelines/
│   ├── metrics-end-to-end.md
│   ├── logs-end-to-end.md
│   └── traces-end-to-end.md
├── privacy/
│   ├── secret-exclusion.md
│   ├── financial-data-exclusion.md
│   └── tenant-isolation.md
├── resilience/
│   ├── collector-failure.md
│   ├── telemetry-backpressure.md
│   ├── storage-exhaustion.md
│   └── prolonged-disconnection.md
├── compatibility/
│   ├── metric-migration.md
│   ├── dashboard-migration.md
│   └── configuration-upgrade.md
└── financial/
    ├── transaction-non-interference.md
    └── authoritative-verification-binding.md
```

Infrastructure-native executable tests, such as Prometheus rule tests, may belong here.

Cross-crate financial verification shall remain in the authoritative Rust test suites.

### 92\. Benchmarks structure

```text
benchmarks/
├── README.md
├── collection/
│   ├── collection-throughput.md
│   ├── collection-latency.md
│   └── collection-memory.md
├── storage/
│   ├── ingestion-throughput.md
│   ├── query-latency.md
│   └── retention-cost.md
├── instrumentation/
│   ├── disabled-overhead.md
│   ├── metrics-overhead.md
│   ├── tracing-overhead.md
│   └── logging-overhead.md
├── scaling/
│   ├── active-series-growth.md
│   ├── distributed-collection.md
│   └── collector-saturation.md
└── constrained/
    ├── low-memory.md
    ├── limited-bandwidth.md
    └── limited-energy.md
```

### 93\. Fixtures structure

```text
fixtures/
├── README.md
├── metrics/
│   ├── valid/
│   ├── invalid/
│   ├── missing/
│   └── counter-resets/
├── logs/
│   ├── synthetic/
│   └── redaction/
├── traces/
│   ├── complete/
│   ├── incomplete/
│   └── invalid-context/
├── deployments/
│   ├── local/
│   ├── single-host/
│   └── clustered/
└── alerts/
    ├── firing/
    ├── resolved/
    └── insufficient-evidence/
```

Fixtures must contain synthetic data, never production financial records or credentials.

### PART XXXVIII — SCALABILITY AND RESOURCE EFFICIENCY

### 94\. Monitoring scalability model

Vimbai's monitoring shall scale according to infrastructure capacity and actual observation requirements.

| Deployment                      | Monitoring architecture                                          |
| ------------------------------- | ---------------------------------------------------------------- |
| Individual mobile device        | Bounded local diagnostics                                        |
| Household computer              | Optional lightweight collection                                  |
| Small independent server        | Local metrics and dashboards                                     |
| Organisation server             | Metrics, alerts and optional logs                                |
| Large organisational deployment | Distributed collection and tracing                               |
| National-scale infrastructure   | Partitioned and redundant observation                            |
| International federation        | Independent monitoring authorities and optional summary exchange |

These are illustrative deployment sizes, not hardcoded organisation categories.

### 95\. Telemetry volume estimation

### Metrics ingestion capacity estimator

Scrape targets

20

Active series per target

500

Scrape interval

15 seconds

Retention

30 days

Active series

### 10,000

Samples per second

### 667

Samples per day

### 57.60M

Retained samples

### 1728.00M

Estimates raw sample counts assuming continuous successful scraping. Actual disk usage depends on compression, labels, indexes, churn, WAL and storage implementation.

### 96\. Cardinality protection

Metrics must not use transaction IDs, journal IDs, arbitrary URLs, customer names, document IDs or other unbounded identifiers as ordinary labels.

For example, 1,000,000 transaction identifiers attached to 20 metrics could produce 20,000,000 distinct time series before considering additional labels.

This can exhaust monitoring resources without increasing the correctness of financial recording.

Resource budgets shall be configurable, measurable and enforced without imposing arbitrary limits on Vimbai's underlying financial capabilities.

### PART XXXIX — OPERATIONAL RUNBOOKS

### 97\. Runbooks structure

```text
runbooks/
├── README.md
├── deployment/
│   ├── DEPLOY_MONITORING.md
│   ├── VERIFY_MONITORING.md
│   └── DISABLE_OPTIONAL_MONITORING.md
├── collection/
│   ├── MISSING_METRICS.md
│   ├── MISSING_LOGS.md
│   ├── MISSING_TRACES.md
│   └── COLLECTOR_OVERLOAD.md
├── applications/
│   ├── ENGINE_UNAVAILABLE.md
│   ├── GATEWAY_UNAVAILABLE.md
│   ├── WORKER_STALLED.md
│   └── SYNC_DEGRADED.md
├── database/
│   ├── DATABASE_UNAVAILABLE.md
│   ├── CONNECTION_POOL_EXHAUSTION.md
│   ├── DATABASE_CONTENTION.md
│   └── REPLICATION_LAG.md
├── resources/
│   ├── HIGH_CPU_USAGE.md
│   ├── MEMORY_PRESSURE.md
│   ├── STORAGE_EXHAUSTION.md
│   └── NETWORK_DEGRADATION.md
├── alerting/
│   ├── ALERT_DELIVERY_FAILURE.md
│   ├── ALERT_STORM.md
│   └── FALSE_POSITIVE_ALERT.md
├── security/
│   ├── TELEMETRY_DATA_EXPOSURE.md
│   └── UNAUTHORISED_MONITORING_ACCESS.md
└── recovery/
    ├── RESTORE_MONITORING.md
    ├── VERIFY_RECOVERED_TELEMETRY.md
    └── VERIFY_APPLICATION_RECOVERY.md
```

Runbooks shall distinguish observation, diagnosis, authorised intervention and verification.

They must not instruct operators to bypass financial or security invariants merely to restore a green dashboard.

### PART XL — DOCUMENTATION ARCHITECTURE

### 98\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── SECURITY_INTEGRATION.md
├── PRIVACY_MODEL.md
├── OFFLINE_INTEGRATION.md
├── IMPLEMENTATION_PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
├── architecture/
│   ├── SIGNAL_ARCHITECTURE.md
│   ├── COLLECTION_ARCHITECTURE.md
│   ├── STORAGE_ARCHITECTURE.md
│   ├── DISTRIBUTED_ARCHITECTURE.md
│   └── NON_DUPLICATION.md
├── signals/
│   ├── METRICS.md
│   ├── LOGS.md
│   ├── TRACES.md
│   ├── PROFILING.md
│   └── HEALTH.md
├── deployment/
│   ├── LOCAL_MONITORING.md
│   ├── COMPOSE_MONITORING.md
│   ├── KUBERNETES_MONITORING.md
│   ├── OFFLINE_MONITORING.md
│   └── FEDERATED_MONITORING.md
├── operations/
│   ├── DASHBOARD_MANAGEMENT.md
│   ├── ALERT_MANAGEMENT.md
│   ├── CAPACITY_PLANNING.md
│   ├── INCIDENT_INVESTIGATION.md
│   └── MONITORING_RECOVERY.md
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── FINDINGS_REGISTER.md
│   ├── METRIC_COVERAGE.md
│   ├── VERIFICATION_EVIDENCE.md
│   └── READINESS_EVIDENCE.md
└── components/
    └── [Mirror substantive monitoring components]
```

### 99\. Per-file documentation requirements

Every substantive monitoring file shall document its purpose, ownership, status, scope, exclusions, dependencies, consumers, configuration, security, privacy, failure behaviour, recovery, resource consumption, compatibility, verification and acceptance criteria.

Metric definitions must additionally document their type, unit, labels, aggregation and missing-data semantics.

Alert rules must document their triggering condition, applicability, threshold source, expected operator action and resolution criteria.

### PART XLI — NORMATIVE MONITORING INVARIANTS

### 100\. Fundamental invariants

| ID      | Binding requirement                                                      |
| ------- | ------------------------------------------------------------------------ |
| MON-001 | Monitoring shall not implement financial logic                           |
| MON-002 | Ledger Core shall remain authoritative                                   |
| MON-003 | Monitoring shall not become financial reporting                          |
| MON-004 | Monitoring shall not become an application runtime                       |
| MON-005 | Existing working components shall be expanded                            |
| MON-006 | Configuration shall have one authoritative source                        |
| MON-007 | Physical workloads shall be distinguished from logical domains           |
| MON-008 | New domains shall not require monitoring architecture rewrites           |
| MON-009 | Retired services shall not remain active scrape targets                  |
| MON-010 | Telemetry producers shall be explicitly identified                       |
| MON-011 | Metric names shall be stable and documented                              |
| MON-012 | Metric units shall be dimensionally correct                              |
| MON-013 | Metric types shall match their semantics                                 |
| MON-014 | Aggregations shall be mathematically valid                               |
| MON-015 | Missing data shall not silently become zero                              |
| MON-016 | Counter resets shall be handled correctly                                |
| MON-017 | Observation freshness shall be explicit                                  |
| MON-018 | Observation uncertainty shall be represented                             |
| MON-019 | High-cardinality labels shall be restricted                              |
| MON-020 | Financial amounts shall not become ordinary telemetry                    |
| MON-021 | Secrets shall not appear in telemetry                                    |
| MON-022 | Personal data collection shall be minimised                              |
| MON-023 | Telemetry shall be redacted before inappropriate disclosure              |
| MON-024 | Telemetry access shall be authorised                                     |
| MON-025 | Monitoring storage shall remain separate from financial storage          |
| MON-026 | Production monitoring shall not use insecure default credentials         |
| MON-027 | Production dashboard access shall not be anonymously exposed             |
| MON-028 | Collector connectivity shall be restricted                               |
| MON-029 | Transport authentication shall be verified                               |
| MON-030 | Environment identity shall not be falsely hardcoded                      |
| MON-031 | Installation identities shall remain distinguishable                     |
| MON-032 | Release identity shall be traceable                                      |
| MON-033 | Process liveness shall not establish readiness                           |
| MON-034 | Scrape availability shall not establish financial correctness            |
| MON-035 | Configured tracing shall not be represented as operational tracing       |
| MON-036 | Unsupported capabilities shall be explicitly represented                 |
| MON-037 | Optional monitoring failures shall not block financial commitment        |
| MON-038 | Telemetry queues shall be bounded                                        |
| MON-039 | Monitoring resource budgets shall be configurable                        |
| MON-040 | Sampling policies shall be explicit                                      |
| MON-041 | Unexpected telemetry loss shall be observable                            |
| MON-042 | Intentional filtering shall be distinguishable from unexpected loss      |
| MON-043 | Offline operation shall not require external monitoring                  |
| MON-044 | Disconnected telemetry buffering shall be bounded                        |
| MON-045 | Delayed observations shall preserve applicable timestamps                |
| MON-046 | Distributed observations shall identify their source                     |
| MON-047 | Duplicate collection shall be accounted for                              |
| MON-048 | Independent installations shall remain independently observable          |
| MON-049 | Federation telemetry exchange shall be authorised                        |
| MON-050 | External telemetry export shall be optional                              |
| MON-051 | Monitoring shall support sovereign operation                             |
| MON-052 | Database observation shall use appropriate permissions                   |
| MON-053 | PostgreSQL deployment architecture shall be respected                    |
| MON-054 | SQLite diagnostics shall respect local resource constraints              |
| MON-055 | Legacy database observation shall remain migration-specific              |
| MON-056 | Monitoring shall not modify financial records                            |
| MON-057 | Synthetic financial writes shall be isolated                             |
| MON-058 | Financial inactivity shall not establish infrastructure failure          |
| MON-059 | Operational thresholds shall be configurable                             |
| MON-060 | Alert acknowledgement shall not establish resolution                     |
| MON-061 | Alert delivery failures shall be observable                              |
| MON-062 | Alert storms shall be controlled                                         |
| MON-063 | Dashboards shall distinguish unavailable and zero values                 |
| MON-064 | Dashboard queries shall reference verified metric contracts              |
| MON-065 | Monitoring shall observe its own health                                  |
| MON-066 | Monitoring retention shall be configurable                               |
| MON-067 | Telemetry expiration shall not delete financial audit evidence           |
| MON-068 | Recovery observations shall reference authoritative verification         |
| MON-069 | Monitoring shall not independently certify ledger integrity              |
| MON-070 | Operational evidence shall identify applicable release and configuration |
| MON-071 | Security observation shall not replace security enforcement              |
| MON-072 | Performance optimisation shall not weaken financial correctness          |
| MON-073 | Monitoring shall remain independently testable                           |
| MON-074 | Monitoring overhead shall be measurable                                  |
| MON-075 | Production readiness shall require actual operational evidence           |
| MON-076 | Monitoring shall remain portable and provider-independent                |

### PART XLII — IMPLEMENTATION ROADMAP

### 101\. Dependency-first implementation sequence

| Phase | Required work                                          |
| ----- | ------------------------------------------------------ |
| 1     | Complete repository-wide monitoring discovery          |
| 2     | Reconcile applicable AGENTS and ADRs                   |
| 3     | Expand existing monitoring README                      |
| 4     | Establish responsibility boundaries                    |
| 5     | Reconcile root and infrastructure configurations       |
| 6     | Establish canonical configuration ownership            |
| 7     | Reconcile consolidated workload topology               |
| 8     | Remove retired scrape targets                          |
| 9     | Reconcile PostgreSQL deployment monitoring             |
| 10    | Establish SQLite observation contracts                 |
| 11    | Establish deployment identity                          |
| 12    | Establish capability discovery                         |
| 13    | Establish authoritative telemetry catalogue            |
| 14    | Verify existing metric producers                       |
| 15    | Reconcile metric names and labels                      |
| 16    | Correct invalid memory utilisation                     |
| 17    | Correct availability and readiness semantics           |
| 18    | Establish instrumentation contracts                    |
| 19    | Implement missing instrumentation in owning components |
| 20    | Establish structured logging                           |
| 21    | Establish actual trace emission                        |
| 22    | Reconcile OpenTelemetry configuration                  |
| 23    | Verify collector compatibility                         |
| 24    | Establish collector resource protection                |
| 25    | Establish telemetry redaction                          |
| 26    | Reconcile Prometheus configuration                     |
| 27    | Establish recording rules                              |
| 28    | Reconcile existing alert rules                         |
| 29    | Retire inappropriate financial inactivity alerts       |
| 30    | Reconcile duplicate Grafana dashboards                 |
| 31    | Establish dashboard provisioning                       |
| 32    | Establish monitoring persistence                       |
| 33    | Reconcile optional Alertmanager deployment             |
| 34    | Reconcile optional trace backend                       |
| 35    | Establish secure monitoring access                     |
| 36    | Establish restricted database observation              |
| 37    | Establish runtime monitoring                           |
| 38    | Establish concurrency monitoring                       |
| 39    | Establish ledger observation bindings                  |
| 40    | Establish generic domain observation                   |
| 41    | Establish platform observation                         |
| 42    | Establish operational reliability indicators           |
| 43    | Establish configurable service objectives              |
| 44    | Establish capacity planning                            |
| 45    | Establish offline monitoring                           |
| 46    | Establish constrained-device monitoring                |
| 47    | Establish distributed monitoring                       |
| 48    | Establish federation observation                       |
| 49    | Establish sovereignty and privacy requirements         |
| 50    | Establish synthetic monitoring                         |
| 51    | Establish diagnostic bundles                           |
| 52    | Establish incident observation                         |
| 53    | Establish recovery observation                         |
| 54    | Establish monitoring self-observation                  |
| 55    | Establish operational evidence contracts               |
| 56    | Expand CI and XTASK validation                         |
| 57    | Execute end-to-end telemetry tests                     |
| 58    | Execute failure and isolation tests                    |
| 59    | Measure monitoring overhead                            |
| 60    | Complete operational runbooks                          |
| 61    | Complete per-file design documentation                 |
| 62    | Conduct independent D4 review                          |
| 63    | Establish production acceptance evidence               |

### PART XLIII — D4 DESIGN READINESS

### 102\. Design readiness review

### Monitoring D4 review

0/26

### 0%

Repository discovery completed

Applicable AGENTS and ADRs reconciled

Canonical configuration ownership established

Retired targets reconciled

PostgreSQL monitoring reconciled

Metric producers verified

Telemetry contracts completed

Instrumentation contracts completed

Collector architecture completed

Dashboard duplication reconciled

Alerting contracts completed

Health and readiness semantics completed

Database observation specified

Runtime and concurrency observation specified

Ledger non-duplication verified

Security and privacy requirements completed

Resource budgets specified

Offline monitoring specified

Distributed monitoring specified

Federation monitoring specified

Reliability objectives specified

Recovery observation specified

Self-monitoring specified

CI and XTASK integration reconciled

Per-file documentation completed

Independent design approval

Manual design review checklist. Completion does not independently certify D4 readiness.

### 103\. Production acceptance scenarios

| Scenario                                         | Required outcome                                      |
| ------------------------------------------------ | ----------------------------------------------------- |
| Engine becomes unavailable                       | Operational failure detected                          |
| Engine responds but database unavailable         | Readiness failure distinguished from liveness         |
| Worker has no scheduled work                     | No false stalled-worker alert                         |
| Expected worker progress stops                   | Applicable operational alert                          |
| No journal entries for several days              | No general infrastructure failure inferred            |
| Database connection pool saturated               | Saturation correctly measured                         |
| Memory consumption increases                     | Dimensionally correct utilisation                     |
| Metric producer disappears                       | Missing data explicitly represented                   |
| Counter resets after restart                     | Rate calculation remains valid                        |
| Collector becomes unavailable                    | Core financial operations remain independent          |
| Telemetry queue fills                            | Bounded handling and loss evidence                    |
| Trace backend unavailable                        | Tracing degraded without financial failure            |
| Prometheus storage exhausted                     | Monitoring failure detected                           |
| Grafana unavailable                              | Financial operations unaffected                       |
| Alert delivery fails                             | Delivery failure observable                           |
| Invalid telemetry credentials                    | Connection refused                                    |
| Sensitive financial data emitted                 | Prohibited export prevented and investigated          |
| Unauthorised dashboard access                    | Refused                                               |
| Cross-installation telemetry query               | Refused unless explicitly authorised                  |
| Device disconnects                               | Supported local diagnostics continue                  |
| Device reconnects                                | Delayed observations handled appropriately            |
| Monitoring workload consumes excessive resources | Configured resource protection applies                |
| Ledger verification fails                        | Authoritative failure observed                        |
| Financial restoration completes                  | Authoritative verification evidence displayed         |
| New domain is introduced                         | Existing generic monitoring remains functional        |
| Monitoring is disabled                           | Supported core Vimbai capabilities remain operational |

### PART XLIV — EXISTING FILE RECONCILIATION

### 104\. Required treatment of existing files

| Existing file                                        | Required treatment                                       |
| ---------------------------------------------------- | -------------------------------------------------------- |
| infrastructure/monitoring/README.md                  | Preserve and comprehensively expand                      |
| infrastructure/monitoring/prometheus.yml             | Reconcile targets and canonical configuration            |
| infrastructure/monitoring/alert_rules.yml            | Correct rules and establish configurable policies        |
| infrastructure/monitoring/otel-collector-config.yaml | Reconcile supported components and pipelines             |
| grafana/dashboards/vimbai-overview.json              | Preserve applicable panels and reconcile format          |
| grafana/dashboards/vimbai_overview.json              | Preserve applicable panels and reconcile metrics         |
| grafana/provisioning/dashboards/dashboards.yml       | Preserve and expand provisioning                         |
| grafana/provisioning/datasources/prometheus.yml      | Reconcile optional datasource availability               |
| Root prometheus.yml                                  | Migrate consumers to canonical configuration             |
| Root otel-collector-config.yaml                      | Migrate consumers to canonical configuration             |
| infrastructure/compose/compose.observability.yaml    | Reconcile mounts, dependencies, security and persistence |
| infrastructure/compose/compose.yaml                  | Reconcile monitoring topology and database architecture  |
| rust/crates/adapters/database/src/choose.rs          | Preserve authoritative database selection                |

The root-level duplicate configurations shall not be deleted until all consumers have been discovered, migrated and independently verified.

### PART XLV — EXPECTED CAPABILITIES

### 105\. What the expanded monitoring infrastructure will enable

End-to-end observability

Observe application execution from gateway through persistence.

Performance analysis

Identify latency, throughput and resource bottlenecks.

Concurrency visibility

Observe contention, queues and distributed execution.

Database observability

Observe PostgreSQL and local database behaviour.

Security observation

Observe infrastructure controls and security outcomes.

Operational reliability

Measure availability, readiness and recovery.

Offline diagnostics

Observe independently without mandatory connectivity.

Resource efficiency

Support constrained hardware and limited energy.

Sovereign monitoring

Operate independent monitoring infrastructure.

Federated observation

Exchange explicitly authorised operational summaries.

Recovery assurance

Observe trusted restoration and authoritative verification.

Independent evidence

Trace observations to actual workloads and releases.

### PART XLVI — REPOSITORY EVIDENCE AND COMPLETION STATUS

### 106\. Verified repository sources

All the following files were inspected at commit `effa42686c88d3f07fcc5835bb734d224a5af092`.

| Repository resource             | Inspection status               |
| ------------------------------- | ------------------------------- |
| Monitoring directory            | Complete recursive inventory    |
| Monitoring README               | Completely read                 |
| Prometheus configuration        | Completely read                 |
| Alert rules                     | Completely read                 |
| Collector configuration         | Completely read                 |
| Platform overview dashboard     | Completely read                 |
| Service overview dashboard      | Retrieved completely and parsed |
| Dashboard provisioning          | Completely read                 |
| Datasource provisioning         | Completely read                 |
| Root Prometheus configuration   | Completely read                 |
| Root collector configuration    | Completely read                 |
| Compose observability overlay   | Completely read                 |
| Compose base configuration      | Completely read                 |
| Authoritative database selector | Completely read                 |

### 107\. Completion status

Existing target files inspected

### 8/8

Repository findings

### 24

Normative invariants

### 76

Proposed normative contracts

### 53

Implementation phases

### 63

Design review gates

### 26

D4 certification

Pending

### 108\. Outstanding work and limitations

The complete existing monitoring directory and the related files listed above were inspected.

The repository-wide AGENTS instructions, ADRs, open pull requests, branches, work claims, Kubernetes monitoring manifests, actual Rust and gateway metric producers, instrumentation dependencies and all configuration consumers have not been completely audited during this turn.

The expanded directory structure, telemetry catalogue, optional backends, deployment modes, dashboard designs and operational contracts are proposed architectural decisions. They are not representations of already implemented capabilities.

The supporting documents have been specified but not individually authored. No repository files were modified, and no monitoring deployment, configuration validation, benchmark or end-to-end telemetry test was executed.

Consequently, D4 certification and production readiness remain pending.

### PART XLVII — FINAL ARCHITECTURAL PRINCIPLE

### 109\. Vimbai monitoring separation

| Component               | Fundamental responsibility                                      |
| ----------------------- | --------------------------------------------------------------- |
| Ledger Core             | Establish financial recording integrity                         |
| Accounting              | Establish financial recognition and treatment                   |
| Reporting               | Produce authoritative financial reports                         |
| Security                | Establish application security decisions                        |
| Database                | Establish durable persistence                                   |
| Runtime                 | Govern execution and concurrency                                |
| Infrastructure Security | Establish infrastructure protection                             |
| Docker                  | Construct application images                                    |
| Compose                 | Govern single-host deployment                                   |
| Kubernetes              | Govern clustered deployment                                     |
| Monitoring              | Observe, measure and independently expose operational behaviour |

Vimbai Monitoring shall become a comprehensive, scalable, resilient, privacy-preserving and sovereign observability foundation without becoming another financial engine, security engine, database or runtime.

It should allow an operator to understand what is happening throughout Vimbai, where execution is slowing down, which dependencies are failing, whether recovery is progressing and whether operational objectives are being achieved.

From a single offline device to billions of financial operations across independently administered infrastructure, monitoring shall scale according to available resources and authorised observation requirements.

Most importantly, Vimbai must remain financially correct, secure and operationally independent even when its monitoring infrastructure is unavailable.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns observability proof and operational health.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `infrastructure/monitoring/grafana/dashboards/vimbai-overview.json:3` (`"title": "Vimbai Platform Overview",`): The dashboard file declares a platform overview title and panel definitions separate from actual observed metrics.

Revision 50 source observation at 2187ba166dcc (blob 5977721fd85451a36a75acc85b852f95f4606dfe): Monitoring configuration spans Prometheus, dashboards, alerts and collector pipeline.
Proposed readiness behavior: Monitor presence/freshness, readiness and data recovery separately; no identifiers or secret values in general telemetry.

Reconciliation rule: Keep dashboard definition edition, measurement data cut and observed query outcome independently, including explicit unavailable observations.

# Integration

```text
qualified release inputs and intended environment
   ↓
observability proof and operational health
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

File-specific proposed acceptance (NotRun): Load mock dashboard metadata with three panel definitions but no returned samples; display configuration, no verified observed time series and no health conclusion.

Proposed acceptance IDs DR08, DR09, DR10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
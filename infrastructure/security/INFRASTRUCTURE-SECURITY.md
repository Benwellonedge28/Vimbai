**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI INFRASTRUCTURE SECURITY

### Comprehensive infrastructure protection, zero-trust deployment, sovereign security, resilience and operational assurance design

| Property                     | Specification                                                                                       |
| ---------------------------- | --------------------------------------------------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                                                              |
| Target directory             | infrastructure/security/                                                                            |
| Master design document       | INFRASTRUCTURE-SECURITY-DESIGN.md                                                                   |
| Normative contract           | INFRASTRUCTURE-SECURITY-CONTRACT.md                                                                 |
| Architectural classification | Infrastructure security and operational assurance                                                   |
| Development strategy         | Expand existing structure                                                                           |
| Target design readiness      | D4                                                                                                  |
| Verified repository commit   | 445c77b7ea08eaa446a4388a54075acdd71a598c                                                            |
| Security philosophy          | Zero-trust, defence in depth, least privilege, privacy-first, offline-first and sovereign operation |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory structure

I accessed the Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of `infrastructure/security/` at the current repository commit identified above.

The directory currently contains one file.

```text
infrastructure/security/
└── README.md
```

| Existing file | Verified size |
| ------------- | ------------- |
| README.md     | 2,972 bytes   |

This directory is not currently a Rust crate. It is an infrastructure security directory and should remain so.

It shall govern the security of Vimbai's deployment environments, hosts, containers, networks, databases, operational identities, infrastructure credentials, release artifacts and recovery environments.

It must not become a second implementation of the existing Security domain crate, Identity, RBAC, ABAC, Database, Runtime or Ledger Core.

### 2\. Existing infrastructure security responsibilities

I read the existing `infrastructure/security/README.md` completely. It currently establishes three principal responsibilities.

| Responsibility                 | Existing implementation location                                           |
| ------------------------------ | -------------------------------------------------------------------------- |
| Network security               | infrastructure/kubernetes/base/network-policies.yaml                       |
| Secrets management             | Deployment manifests and externally provisioned secrets                    |
| Software supply-chain security | Rust dependency gates, CI workflows, dependency policies and Docker builds |

The existing README establishes an important architectural principle: security configuration should remain beside the infrastructure it governs, while this directory establishes the security requirements and provides a unified review location.

That principle shall be preserved.

For example, Kubernetes network policies should remain under `infrastructure/kubernetes/`, rather than being independently implemented in two directories.

### 3\. Verified existing application security crate

I also inspected:

```text
rust/crates/domains/security/
├── Cargo.toml
└── src/
    └── lib.rs
```

The existing package is:

```toml
[package]
name = "vimbai_service_security"
```

Its declared dependencies are:

```toml
[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing library exposes:

```rust
#![forbid(unsafe_code)]

pub mod zero_trust;
```

Its documented responsibilities include Book-scoped access policies and recording access decisions.

Consequently, infrastructure security must complement this crate, not reproduce its policy evaluation or financial resource authorisation functionality.

### 4\. Verified inconsistencies requiring correction

### 4.1 Database security documentation

The existing infrastructure security README describes Neo4j connectivity, credentials and backup operations.

However, the authoritative database selector explicitly establishes PostgreSQL as the deployment database under ADR-007.

```text
VIMBAI_POSTGRES_URL
```

The current Kubernetes calculation API manifest already consumes this setting through a Kubernetes Secret.

The infrastructure security documentation must therefore be reconciled with PostgreSQL, including database connectivity, credentials, TLS, backup security and network restrictions.

### 4.2 Container image security

The existing security README states that cluster images avoid the `latest` tag.

However, the inspected Kubernetes calculation API manifest contains:

```yaml
image: ghcr.io/benwellonedge28/vimbai/calculation-api:latest
imagePullPolicy: Always
```

This is a verified contradiction between the security documentation and deployment configuration.

Production image verification must ultimately use approved immutable image digests, rather than relying solely on version tags.

### 4.3 Container execution privileges

The existing shared Rust Dockerfile uses:

```dockerfile
FROM rust:1-slim AS build
```

and:

```dockerfile
FROM debian:bookworm-slim AS runtime
```

It correctly uses:

```dockerfile
RUN cargo build --release --locked
```

However, the inspected Dockerfile does not declare a non-root `USER`, and the inspected calculation API Kubernetes manifest does not establish a container security context.

These require coordinated hardening through the Docker and Kubernetes directories.

### 4.4 Development credentials

The existing Compose manifest contains fallback development database credentials and a fallback JWT signing secret.

These defaults must not be accepted in production or independently operated production-equivalent installations.

### 4.5 Health versus security readiness

The Dockerfile explicitly documents that the engine and sync server health endpoints can respond without a configured database.

A healthy process does not establish that:

* Its database connection is authenticated.

* Its storage is secure.

* Its secrets are correctly provisioned.

* Its financial capabilities are ready.

* Its deployment satisfies infrastructure security requirements.

Security readiness requires separate, independently verifiable evidence.

### 5\. Verified network security implementation

I read the complete existing:

```text
infrastructure/kubernetes/base/network-policies.yaml
```

It contains four network policies.

| Existing policy           | Responsibility                                 |
| ------------------------- | ---------------------------------------------- |
| default-deny-all          | Default-deny ingress and egress                |
| allow-api-gateway-ingress | Allows selected traffic into backend workloads |
| allow-rabbitmq-access     | Allows backend access to RabbitMQ              |
| allow-dns-egress          | Allows DNS traffic into the system namespace   |

The existing implementation requires substantial reconciliation.

The gateway ingress policy selects workloads labelled `tier: backend` without restricting destination ports. It also permits traffic from a selected ingress namespace without narrowing that permission to the intended gateway workload.

The default-deny egress policy is not accompanied by all the explicit application, database and observability connectivity rules described in the security README.

The RabbitMQ policy also requires reconciliation with the consolidated deployment architecture.

A default-deny policy is an important foundation, but it does not independently establish a functional zero-trust network.

### 6\. Verified security-related CI implementation

I read both existing workflows completely.

```text
.github/workflows/
├── iac-validate.yml
└── library-ci.yml
```

### Infrastructure validation

The existing `iac-validate.yml` performs:

* Kubernetes base and overlay rendering.

* Compose base configuration validation.

* Development overlay validation.

* Test overlay validation.

* Observability overlay validation.

It does not currently establish that the rendered deployments satisfy all security requirements.

### Rust library validation

The existing `library-ci.yml` performs:

* Safe Rust verification through `cargo run -p xtask -- safety`.

* Formatting verification.

* Clippy verification.

* Application binary construction.

* Workspace tests.

* PostgreSQL-backed testing.

It provisions PostgreSQL 16 for applicable integration tests.

The infrastructure security README references `cargo audit` as part of this workflow. However, the inspected workflow does not contain that command.

This does not establish that dependency auditing is absent everywhere in the repository, but it establishes that the documented workflow reference is inaccurate.

### 7\. Existing findings register

| ID        | Verified finding                                            | Required resolution                          |
| --------- | ----------------------------------------------------------- | -------------------------------------------- |
| ISEC-F001 | Infrastructure security contains only one README            | Establish comprehensive security contracts   |
| ISEC-F002 | Security documentation references Neo4j                     | Reconcile PostgreSQL requirements            |
| ISEC-F003 | Compose uses legacy database configuration                  | Coordinate deployment correction             |
| ISEC-F004 | Kubernetes consumes PostgreSQL configuration                | Establish consistent secret bindings         |
| ISEC-F005 | README prohibits latest, but calculation API uses it        | Enforce immutable release identities         |
| ISEC-F006 | Rust Dockerfile uses mutable base image tags                | Establish verified build inputs              |
| ISEC-F007 | Rust Dockerfile does not declare a non-root user            | Reconcile container hardening                |
| ISEC-F008 | Calculation API lacks explicit security context             | Establish workload security controls         |
| ISEC-F009 | Compose supplies development credential defaults            | Prohibit production fallback credentials     |
| ISEC-F010 | Gateway ingress policy has broad backend selection          | Restrict destination workloads               |
| ISEC-F011 | Gateway ingress policy lacks destination port restrictions  | Establish explicit connectivity contracts    |
| ISEC-F012 | Default-deny egress lacks documented application flows      | Reconcile effective connectivity             |
| ISEC-F013 | RabbitMQ network policy remains                             | Verify continued architectural applicability |
| ISEC-F014 | Infrastructure CI primarily validates rendering             | Introduce semantic security verification     |
| ISEC-F015 | Documented dependency audit absent from referenced workflow | Reconcile supply-chain verification          |
| ISEC-F016 | Process health does not establish database readiness        | Establish independent readiness evidence     |
| ISEC-F017 | No infrastructure threat model in target directory          | Establish threat modelling                   |
| ISEC-F018 | No infrastructure incident response runbooks                | Establish operational response               |
| ISEC-F019 | No infrastructure recovery contracts                        | Establish secure restoration                 |
| ISEC-F020 | No infrastructure security evidence schema                  | Establish traceable assurance                |

These findings are based on the inspected files. They are not claims that every corresponding deployment vulnerability has been demonstrated through execution.

### PART II — PURPOSE AND ARCHITECTURAL BOUNDARIES

### 8\. Fundamental purpose

The `infrastructure/security/` directory shall become the authoritative infrastructure security governance and assurance layer for Vimbai.

Its responsibilities shall encompass:

* Infrastructure security architecture.

* Threat modelling.

* Host and operating system security.

* Container security.

* Network security.

* Workload isolation.

* Infrastructure identities.

* Administrative access.

* Secrets management.

* Cryptographic infrastructure.

* Certificate management.

* Database deployment security.

* Storage security.

* Software supply-chain security.

* Build and release security.

* Deployment admission.

* Vulnerability management.

* Operational security.

* Incident response.

* Disaster recovery.

* Offline security.

* Distributed infrastructure security.

* Federated infrastructure security.

* Privacy and data sovereignty.

* Independent security verification.

* Security evidence and assurance.

### 9\. Architectural position

Vimbai engineering constitution

Repository governance · Architectural decisions · Security invariants

### Infrastructure Security

Requirements · Controls · Assurance · Operational protection

Docker

Compose

Kubernetes

Monitoring

CI/CD

Host infrastructure

Database deployment

Recovery infrastructure

Protected Vimbai applications

Application · Runtime · Domains · Platform · Ledger Core

### 10\. Non-duplication boundaries

| Component       | Authoritative responsibility                     | Infrastructure Security responsibility               |
| --------------- | ------------------------------------------------ | ---------------------------------------------------- |
| Ledger Core     | Financial integrity and recording invariants     | Protect its execution environment                    |
| Ledger Services | Ledger-derived operations                        | Protect service infrastructure                       |
| Security domain | Application security policies and decisions      | Infrastructure security controls                     |
| RBAC            | Application role permissions                     | Infrastructure operator access bindings              |
| ABAC            | Application attribute-based decisions            | Infrastructure attribute enforcement where supported |
| Identity        | Application identity and authentication          | Workload and infrastructure identities               |
| Tenancy         | Organisation and Book isolation                  | Host, installation and workload isolation            |
| Books           | Book lifecycle and protection semantics          | Storage and deployment protection                    |
| Database        | Transactions, persistence and recovery semantics | Database infrastructure protection                   |
| Common          | Shared primitives and cryptographic utilities    | Approved infrastructure usage                        |
| Runtime         | Execution and concurrency                        | Secure process environment                           |
| Application     | Business operation orchestration                 | Protect execution boundaries                         |
| Offline Sync    | Synchronisation and conflict resolution          | Secure connectivity and disconnected infrastructure  |
| Documents       | Document lifecycle and content protection        | Storage infrastructure security                      |
| Audit           | Authoritative business audit capabilities        | Infrastructure audit evidence                        |
| Compliance      | Business and regulatory compliance               | Infrastructure control evidence                      |
| Docker          | Image construction                               | Image security requirements                          |
| Compose         | Single-host orchestration                        | Single-host security requirements                    |
| Kubernetes      | Cluster orchestration                            | Cluster security requirements                        |
| Monitoring      | Metrics, dashboards and alert delivery           | Security monitoring requirements                     |
| XTASK           | Engineering automation                           | Security verification contracts                      |

### 11\. Fundamental ownership principle

Infrastructure security shall establish what must be protected, which controls are required, how controls are verified and what evidence establishes their effectiveness.

The owning infrastructure component shall implement those controls.

For example:

| Security requirement                   | Implementation owner                          |
| -------------------------------------- | --------------------------------------------- |
| Default-deny Kubernetes network policy | Kubernetes                                    |
| Non-root container image               | Docker                                        |
| Restricted published ports             | Compose                                       |
| Vulnerability scanning workflow        | CI                                            |
| Database connection encryption         | Database adapter and deployment configuration |
| Security event dashboards              | Monitoring                                    |
| Book access decision                   | Security domain                               |
| Journal integrity verification         | Ledger Core                                   |

There must be one authoritative implementation of each control.

### PART III — COMPREHENSIVE EXPANDED DIRECTORY STRUCTURE

### 12\. Proposed root structure

```text
infrastructure/security/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── INFRASTRUCTURE-SECURITY-DESIGN.md
├── INFRASTRUCTURE-SECURITY-CONTRACT.md
├── SECURITY-BASELINE.md
├── THREAT-MODEL.md
├── CONTROL-CATALOGUE.md
├── RESPONSIBILITY-BOUNDARIES.md
│
├── governance/
├── architecture/
├── threat_model/
├── risk/
├── controls/
├── policies/
├── trust/
├── identity/
├── access/
├── privileged_access/
├── host/
├── operating_system/
├── hardware/
├── container/
├── workload/
├── network/
├── ingress/
├── egress/
├── transport/
├── isolation/
├── secrets/
├── credentials/
├── cryptography/
├── keys/
├── certificates/
├── database/
├── storage/
├── data_protection/
├── privacy/
├── sovereignty/
├── supply_chain/
├── dependencies/
├── build/
├── artifacts/
├── release/
├── admission/
├── configuration/
├── vulnerability/
├── hardening/
├── resource_protection/
├── availability/
├── runtime_protection/
├── distributed/
├── federation/
├── offline/
├── edge/
├── observability/
├── detection/
├── incident_response/
├── quarantine/
├── forensics/
├── backup/
├── restoration/
├── recovery/
├── continuity/
├── compliance/
├── assurance/
├── exceptions/
├── integrations/
├── verification/
├── tests/
├── benchmarks/
├── fixtures/
├── specifications/
├── contracts/
├── runbooks/
└── docs/
```

The existing `README.md` shall be preserved and expanded.

All additional directories are proposed. They shall be introduced according to substantive requirements, not created as empty placeholders.

### PART IV — SECURITY GOVERNANCE

### 13\. Governance structure

```text
governance/
├── README.md
├── SECURITY-GOVERNANCE.md
├── authority/
│   ├── infrastructure-authority.md
│   ├── deployment-authority.md
│   ├── security-ownership.md
│   └── delegated-authority.md
├── accountability/
│   ├── responsibility-matrix.md
│   ├── control-ownership.md
│   ├── operator-accountability.md
│   └── review-accountability.md
├── approvals/
│   ├── deployment-approval.md
│   ├── privileged-change-approval.md
│   ├── emergency-approval.md
│   └── security-exception-approval.md
├── change_management/
│   ├── security-change-lifecycle.md
│   ├── change-impact-assessment.md
│   ├── change-verification.md
│   └── change-rollback.md
└── review/
    ├── independent-review.md
    ├── periodic-control-review.md
    └── architecture-reconciliation.md
```

Every security control shall have an accountable owner, defined enforcement location, verification procedure and applicable evidence requirements.

No security control shall exist merely as an undocumented assumption.

### 14\. Security architecture structure

```text
architecture/
├── README.md
├── SECURITY-ARCHITECTURE.md
├── boundaries/
│   ├── host-boundary.md
│   ├── workload-boundary.md
│   ├── network-boundary.md
│   ├── database-boundary.md
│   ├── installation-boundary.md
│   └── administrative-boundary.md
├── models/
│   ├── zero-trust.md
│   ├── defence-in-depth.md
│   ├── least-privilege.md
│   ├── secure-by-default.md
│   ├── fail-secure.md
│   └── sovereign-infrastructure.md
├── deployment/
│   ├── single-host.md
│   ├── clustered.md
│   ├── self-hosted.md
│   ├── offline.md
│   └── federated.md
└── diagrams/
    ├── trust-boundaries.svg
    ├── security-layers.svg
    └── administrative-boundaries.svg
```

### 15\. Defence-in-depth architecture

Layer 1

Physical and hardware protection

Layer 2

Host and operating system protection

Layer 3

Network and transport protection

Layer 4

Container and workload isolation

Layer 5

Infrastructure identity and credentials

Layer 6

Application security and authorisation

Layer 7

Organisation and Book isolation

Layer 8

Database and storage protection

Layer 9

Ledger Core financial integrity

Each layer provides distinct protection. No single layer replaces the others.

A valid network connection must never be treated as sufficient proof of application authorisation.

### PART V — THREAT MODELLING AND RISK

### 16\. Threat model structure

```text
threat_model/
├── README.md
├── assets/
│   ├── infrastructure-assets.md
│   ├── financial-data-assets.md
│   ├── credential-assets.md
│   ├── release-assets.md
│   └── recovery-assets.md
├── actors/
│   ├── external-threats.md
│   ├── compromised-workloads.md
│   ├── malicious-insiders.md
│   ├── compromised-administrators.md
│   └── supply-chain-threats.md
├── surfaces/
│   ├── network-surface.md
│   ├── application-ingress.md
│   ├── administrative-surface.md
│   ├── build-surface.md
│   ├── storage-surface.md
│   └── recovery-surface.md
├── scenarios/
│   ├── credential-compromise.md
│   ├── workload-compromise.md
│   ├── database-compromise.md
│   ├── malicious-artifact.md
│   ├── ransomware.md
│   ├── resource-exhaustion.md
│   ├── insider-abuse.md
│   └── physical-host-loss.md
└── evaluation/
    ├── threat-classification.md
    ├── control-mapping.md
    ├── residual-risk.md
    └── threat-model-review.md
```

### 17\. Infrastructure threat coverage

| Threat                       | Required protection                                    |
| ---------------------------- | ------------------------------------------------------ |
| Unauthorised network access  | Network restrictions and authenticated communication   |
| Stolen credentials           | Credential revocation and rotation                     |
| Compromised container        | Least privilege and workload isolation                 |
| Malicious dependency         | Dependency verification and release admission          |
| Modified image               | Digest and provenance verification                     |
| Database compromise          | Restricted access, encryption and independent evidence |
| Insider abuse                | Separation of duties and administrative auditing       |
| Ransomware                   | Protected independent backups                          |
| Physical theft               | Storage protection and key management                  |
| Resource exhaustion          | Configurable infrastructure budgets                    |
| Cross-installation intrusion | Installation isolation                                 |
| Compromised federation peer  | Independent authority and restricted connectivity      |
| Backup manipulation          | Integrity and authenticity verification                |
| Monitoring compromise        | Restricted telemetry access                            |
| Host failure                 | Verified recovery infrastructure                       |

### 18\. Risk structure

```text
risk/
├── README.md
├── assessment/
│   ├── infrastructure-risk-assessment.md
│   ├── likelihood-assessment.md
│   ├── impact-assessment.md
│   └── exposure-assessment.md
├── treatment/
│   ├── mitigation.md
│   ├── avoidance.md
│   ├── residual-risk.md
│   └── risk-acceptance.md
├── registers/
│   ├── infrastructure-risk.schema.json
│   └── control-gap.schema.json
└── review/
    ├── risk-review.md
    └── remediation-verification.md
```

This directory governs engineering and operational infrastructure risks. It must not implement Vimbai's financial risk management domain.

### PART VI — SECURITY CONTROLS AND POLICIES

### 19\. Control catalogue structure

```text
controls/
├── README.md
├── catalogue/
│   ├── identity-controls.toml
│   ├── access-controls.toml
│   ├── host-controls.toml
│   ├── network-controls.toml
│   ├── container-controls.toml
│   ├── database-controls.toml
│   ├── storage-controls.toml
│   ├── supply-chain-controls.toml
│   ├── recovery-controls.toml
│   └── operational-controls.toml
├── mappings/
│   ├── docker.toml
│   ├── compose.toml
│   ├── kubernetes.toml
│   ├── monitoring.toml
│   └── ci.toml
└── evidence/
    ├── control-evidence.schema.json
    ├── control-result.schema.json
    └── control-coverage.md
```

### 20\. Policy structure

```text
policies/
├── README.md
├── deployment/
│   ├── production-security.toml
│   ├── development-security.toml
│   ├── testing-security.toml
│   ├── offline-security.toml
│   └── self-hosted-security.toml
├── access/
│   ├── administrative-access.toml
│   ├── workload-access.toml
│   └── emergency-access.toml
├── artifacts/
│   ├── image-admission.toml
│   ├── dependency-admission.toml
│   └── release-admission.toml
└── protection/
    ├── secret-protection.toml
    ├── network-protection.toml
    ├── storage-protection.toml
    └── backup-protection.toml
```

These proposed policy files describe infrastructure control requirements.

They shall not become another application-level policy language or evaluation engine.

### 21\. Control lifecycle

Define

Establish requirement and ownership

Implement

Apply control in the owning component

Verify

Independently test effective behaviour

Record

Preserve control evidence

Operate

Observe continued effectiveness

Reassess

Review changes, exceptions and failures

### PART VII — ZERO-TRUST INFRASTRUCTURE

### 22\. Trust structure

```text
trust/
├── README.md
├── foundations/
│   ├── explicit-trust.md
│   ├── trust-establishment.md
│   ├── trust-boundaries.md
│   └── trust-expiration.md
├── evidence/
│   ├── workload-evidence.md
│   ├── host-evidence.md
│   ├── artifact-evidence.md
│   └── certificate-evidence.md
├── verification/
│   ├── peer-verification.md
│   ├── deployment-verification.md
│   └── continuous-reassessment.md
└── revocation/
    ├── workload-revocation.md
    ├── credential-revocation.md
    └── trust-anchor-revocation.md
```

### 23\. Infrastructure zero-trust requirements

Infrastructure shall not automatically trust a workload merely because it:

* Runs inside the same Kubernetes cluster.

* Shares a Docker network.

* Runs on the same host.

* Uses an internal IP address.

* Belongs to the same installation.

* Possesses a valid but insufficiently scoped credential.

* Was previously trusted.

* Comes from a recognised federation peer.

Trust must be explicitly established for the applicable communication, identity, resource and operation.

### PART VIII — INFRASTRUCTURE IDENTITY AND ACCESS

### 24\. Infrastructure identity structure

```text
identity/
├── README.md
├── workloads/
│   ├── workload-identity.md
│   ├── service-account-binding.md
│   ├── workload-identity-lifecycle.md
│   └── workload-identity-revocation.md
├── operators/
│   ├── operator-identity.md
│   ├── administrator-identity.md
│   └── emergency-identity.md
├── machines/
│   ├── host-identity.md
│   ├── node-identity.md
│   └── installation-identity.md
├── federation/
│   ├── peer-infrastructure-identity.md
│   └── independent-trust-domains.md
└── verification/
    ├── identity-uniqueness.md
    ├── identity-expiration.md
    └── impersonation-resistance.md
```

Infrastructure identities shall be distinct from customer, employee, household, organisation and Book identities.

### 25\. Access structure

```text
access/
├── README.md
├── administrative/
│   ├── host-access.md
│   ├── cluster-access.md
│   ├── container-runtime-access.md
│   └── database-administration.md
├── workloads/
│   ├── workload-permissions.md
│   ├── service-account-permissions.md
│   └── resource-access.md
├── lifecycle/
│   ├── access-provisioning.md
│   ├── access-review.md
│   ├── access-expiration.md
│   └── access-revocation.md
└── verification/
    ├── excessive-permissions.md
    ├── unauthorised-access.md
    └── revoked-access.md
```

### 26\. Privileged access structure

```text
privileged_access/
├── README.md
├── controls/
│   ├── separation-of-duties.md
│   ├── temporary-privilege.md
│   ├── strong-authentication.md
│   └── privileged-session-evidence.md
├── emergency/
│   ├── break-glass-access.md
│   ├── emergency-authorisation.md
│   ├── emergency-expiration.md
│   └── post-emergency-review.md
└── verification/
    ├── privilege-escalation.md
    ├── privilege-expiration.md
    └── emergency-access-verification.md
```

Infrastructure administrators must not automatically become authorised users of every Book.

However, administrators controlling the host or database may possess technical access to underlying data. This risk must be addressed through encryption, separation of duties, restricted key custody and independent auditing.

Application permissions alone cannot eliminate the power of a fully privileged infrastructure administrator.

### PART IX — HOST, OPERATING SYSTEM AND HARDWARE SECURITY

### 27\. Host structure

```text
host/
├── README.md
├── baseline/
│   ├── host-security-baseline.md
│   ├── supported-hosts.md
│   └── host-preflight.md
├── access/
│   ├── remote-administration.md
│   ├── local-administration.md
│   └── administrative-interface.md
├── services/
│   ├── unnecessary-services.md
│   ├── service-isolation.md
│   └── service-permissions.md
├── protection/
│   ├── host-firewall.md
│   ├── filesystem-protection.md
│   ├── process-protection.md
│   └── container-runtime-protection.md
└── verification/
    ├── host-baseline-verification.md
    ├── exposed-services.md
    └── host-integrity.md
```

### 28\. Operating system structure

```text
operating_system/
├── README.md
├── linux/
│   ├── kernel-security.md
│   ├── filesystem-permissions.md
│   ├── namespaces.md
│   ├── cgroups.md
│   ├── seccomp.md
│   ├── apparmor.md
│   └── selinux.md
├── updates/
│   ├── operating-system-updates.md
│   ├── kernel-updates.md
│   └── security-patch-verification.md
├── accounts/
│   ├── system-accounts.md
│   ├── service-accounts.md
│   └── administrator-accounts.md
└── verification/
    ├── supported-security-features.md
    └── effective-host-controls.md
```

Operating system controls must be selected according to actual host capabilities. Unsupported security mechanisms must not be reported as active.

### 29\. Hardware structure

```text
hardware/
├── README.md
├── physical/
│   ├── physical-access.md
│   ├── equipment-protection.md
│   ├── removable-media.md
│   └── equipment-retirement.md
├── trust/
│   ├── secure-boot.md
│   ├── measured-boot.md
│   ├── trusted-platform-module.md
│   └── hardware-backed-key-storage.md
├── resilience/
│   ├── power-interruption.md
│   ├── storage-device-failure.md
│   └── hardware-replacement.md
└── verification/
    ├── hardware-capability-evidence.md
    └── hardware-trust-verification.md
```

Hardware-backed security should be supported where available, but must not become an unnecessary universal dependency that prevents resource-constrained self-hosting.

### PART X — CONTAINER AND WORKLOAD SECURITY

### 30\. Container structure

```text
container/
├── README.md
├── execution/
│   ├── non-root.md
│   ├── rootless-runtime.md
│   ├── user-namespaces.md
│   ├── capability-restrictions.md
│   └── privilege-escalation.md
├── filesystem/
│   ├── read-only-root.md
│   ├── writable-paths.md
│   ├── mount-restrictions.md
│   └── temporary-storage.md
├── isolation/
│   ├── process-isolation.md
│   ├── network-isolation.md
│   ├── host-namespace-restrictions.md
│   └── runtime-socket-restrictions.md
├── profiles/
│   ├── seccomp-binding.md
│   ├── mandatory-access-control.md
│   └── workload-security-context.md
└── verification/
    ├── effective-user.md
    ├── effective-capabilities.md
    ├── filesystem-protection.md
    └── container-isolation.md
```

### 31\. Workload structure

```text
workload/
├── README.md
├── engine/
│   ├── engine-security.md
│   └── engine-permissions.md
├── gateway/
│   ├── gateway-security.md
│   └── gateway-permissions.md
├── worker/
│   ├── worker-security.md
│   └── worker-permissions.md
├── sync/
│   ├── sync-security.md
│   └── sync-permissions.md
├── web/
│   ├── web-security.md
│   └── web-permissions.md
├── database/
│   ├── database-workload-security.md
│   └── database-workload-permissions.md
└── maintenance/
    ├── migration-workload-security.md
    ├── backup-workload-security.md
    └── restoration-workload-security.md
```

### 32\. Mandatory container baseline

| Control               | Target requirement                              |
| --------------------- | ----------------------------------------------- |
| Privileged containers | Prohibited for ordinary workloads               |
| Root execution        | Prohibited unless explicitly justified          |
| Linux capabilities    | Drop unnecessary capabilities                   |
| Privilege escalation  | Prevent                                         |
| Host PID namespace    | Prohibited by default                           |
| Host IPC namespace    | Prohibited by default                           |
| Host networking       | Prohibited by default                           |
| Runtime socket        | Restricted to authorised infrastructure tooling |
| Root filesystem       | Read-only where compatible                      |
| Writable directories  | Explicitly declared                             |
| Process limits        | Configurable                                    |
| Memory limits         | Configurable                                    |
| Image identity        | Immutable and verified                          |
| Security profiles     | Enforced where supported                        |

### Illustrative Kubernetes security context

The following is a proposed configuration, not an existing verified implementation.

```yaml
securityContext:
  runAsNonRoot: true
  allowPrivilegeEscalation: false
  readOnlyRootFilesystem: true
  capabilities:
    drop:
      - ALL
  seccompProfile:
    type: RuntimeDefault
```

The Docker image, application filesystem requirements and Kubernetes configuration must be reconciled before enforcement.

### PART XI — NETWORK SECURITY

### 33\. Network structure

```text
network/
├── README.md
├── architecture/
│   ├── network-trust-boundaries.md
│   ├── network-segmentation.md
│   └── network-topology.md
├── policies/
│   ├── default-deny.md
│   ├── permitted-flows.toml
│   ├── prohibited-flows.toml
│   └── policy-ownership.md
├── segmentation/
│   ├── ingress-segment.md
│   ├── application-segment.md
│   ├── database-segment.md
│   ├── observability-segment.md
│   └── administration-segment.md
├── discovery/
│   ├── dns-security.md
│   ├── service-discovery.md
│   └── endpoint-verification.md
├── protection/
│   ├── lateral-movement-resistance.md
│   ├── unexpected-exposure.md
│   ├── network-spoofing.md
│   └── network-resource-protection.md
└── verification/
    ├── permitted-connectivity.md
    ├── prohibited-connectivity.md
    ├── network-policy-enforcement.md
    └── cross-installation-connectivity.md
```

### 34\. Proposed secure network architecture

External users and devices

Approved ingress boundary

TLS · Connection controls · Restricted exposure

API Gateway

Engine

Sync server

Restricted persistence boundary

PostgreSQL

Worker

Separate restricted administration and observability networks

### 35\. Proposed connectivity contract

| Source                  | Destination                  | Permission                    |
| ----------------------- | ---------------------------- | ----------------------------- |
| Approved ingress        | Gateway                      | Explicitly permitted          |
| Gateway                 | Engine                       | Applicable API traffic        |
| Gateway                 | Sync server                  | Applicable device traffic     |
| Engine                  | PostgreSQL                   | Authenticated database access |
| Worker                  | PostgreSQL                   | Authorised database access    |
| Sync server             | PostgreSQL                   | Applicable authorised access  |
| Approved workloads      | Collector                    | Restricted telemetry          |
| Prometheus              | Approved metrics endpoints   | Read-only observation         |
| Backup workload         | PostgreSQL                   | Restricted backup access      |
| Restoration workload    | Isolated recovery database   | Explicitly authorised         |
| Ordinary workloads      | Administrative interfaces    | Denied by default             |
| External users          | PostgreSQL                   | Denied by default             |
| Unrelated installations | Private application networks | Denied by default             |

The final permitted-flow catalogue must be reconciled with actual application communication requirements.

Kubernetes network policy enforcement must also be verified against the installed networking implementation.

### PART XII — INGRESS, EGRESS AND TRANSPORT SECURITY

### 36\. Ingress structure

```text
ingress/
├── README.md
├── exposure/
│   ├── public-interface.md
│   ├── private-interface.md
│   └── administrative-interface.md
├── gateway/
│   ├── gateway-trust-boundary.md
│   ├── trusted-proxy.md
│   └── forwarded-header-protection.md
├── protection/
│   ├── connection-budget.md
│   ├── request-size-binding.md
│   ├── timeout-binding.md
│   └── denial-of-service-resistance.md
└── verification/
    ├── ingress-exposure.md
    └── gateway-bypass-resistance.md
```

### 37\. Egress structure

```text
egress/
├── README.md
├── policies/
│   ├── default-deny-egress.md
│   ├── approved-destinations.toml
│   └── external-connectivity.md
├── services/
│   ├── dns-egress.md
│   ├── telemetry-egress.md
│   ├── integration-egress.md
│   └── federation-egress.md
├── offline/
│   ├── disconnected-egress.md
│   └── air-gapped-egress.md
└── verification/
    ├── unexpected-egress.md
    └── data-exfiltration-resistance.md
```

### 38\. Transport structure

```text
transport/
├── README.md
├── tls/
│   ├── tls-baseline.md
│   ├── server-authentication.md
│   ├── mutual-authentication.md
│   ├── protocol-configuration.md
│   └── certificate-validation.md
├── internal/
│   ├── service-communication.md
│   ├── database-communication.md
│   └── telemetry-communication.md
├── external/
│   ├── client-communication.md
│   ├── integration-communication.md
│   └── federation-communication.md
└── verification/
    ├── invalid-certificate.md
    ├── expired-certificate.md
    ├── hostname-verification.md
    └── insecure-transport.md
```

Transport security must use established, reviewed cryptographic implementations.

Infrastructure Security shall not implement its own TLS protocol.

### PART XIII — INSTALLATION AND WORKLOAD ISOLATION

### 39\. Isolation structure

```text
isolation/
├── README.md
├── installations/
│   ├── installation-boundary.md
│   ├── independent-credentials.md
│   ├── independent-networks.md
│   └── independent-storage.md
├── hosts/
│   ├── shared-host-isolation.md
│   ├── dedicated-host-isolation.md
│   └── virtual-machine-isolation.md
├── clusters/
│   ├── namespace-isolation.md
│   ├── node-isolation.md
│   ├── workload-isolation.md
│   └── administrative-isolation.md
├── environments/
│   ├── development-isolation.md
│   ├── testing-isolation.md
│   ├── staging-isolation.md
│   ├── production-isolation.md
│   └── recovery-isolation.md
└── verification/
    ├── cross-installation-access.md
    ├── cross-environment-access.md
    └── isolation-failure.md
```

### 40\. Independent failure and security boundaries

Installation A

Independent workloads

Independent database

Independent credentials

Compromised — isolate and recover

Installation B

Independent workloads

Independent database

Independent credentials

Designed to remain independently operational

Installation C

Independent workloads

Independent database

Independent credentials

Designed to remain independently operational

Installation D

Independent workloads

Independent database

Independent credentials

Designed to remain independently operational

A compromised installation should not automatically compromise every other Vimbai installation.

This requires independent credentials, trust domains, storage, network boundaries and administrative authority.

Shared hosts and shared infrastructure providers remain common failure domains and must be explicitly documented.

### PART XIV — SECRETS AND CREDENTIALS

### 41\. Secrets structure

```text
secrets/
├── README.md
├── inventory/
│   ├── secret-catalogue.toml
│   ├── secret-consumers.toml
│   └── secret-classification.toml
├── provisioning/
│   ├── operator-provisioning.md
│   ├── external-secret-manager.md
│   ├── local-secret-files.md
│   └── kubernetes-secret-binding.md
├── distribution/
│   ├── service-specific-access.md
│   ├── secret-mounts.md
│   ├── environment-binding.md
│   └── secret-delivery-verification.md
├── lifecycle/
│   ├── creation.md
│   ├── activation.md
│   ├── rotation.md
│   ├── revocation.md
│   ├── expiration.md
│   └── destruction.md
├── protection/
│   ├── secret-at-rest.md
│   ├── secret-in-transit.md
│   ├── secret-in-memory.md
│   └── secret-redaction.md
└── verification/
    ├── missing-secret.md
    ├── default-secret.md
    ├── secret-leakage.md
    └── secret-access-scope.md
```

### 42\. Existing secret bindings

| Secret or setting        | Repository evidence                       | Required treatment                                        |
| ------------------------ | ----------------------------------------- | --------------------------------------------------------- |
| jwt-secret               | Documented in security README             | Verify actual consumers and rotation                      |
| JWT_SECRET               | Existing Compose manifest                 | Secure injection; no production fallback                  |
| neo4j-password           | Legacy security documentation             | Restrict to applicable legacy migration                   |
| VIMBAI_POSTGRES_URL      | Database selector and Kubernetes manifest | Protect database credentials and connection configuration |
| encryption-key           | Documented in existing README             | Verify actual encryption implementation and consumers     |
| On-device signing secret | Documented in existing README             | Verify local-runtime protection and lifecycle             |

The presence of an encryption-key reference in documentation does not independently prove that all stored financial data is encrypted.

### 43\. Credentials structure

```text
credentials/
├── README.md
├── workload/
│   ├── workload-credentials.md
│   ├── service-credentials.md
│   └── short-lived-credentials.md
├── administrative/
│   ├── operator-credentials.md
│   ├── database-administrator-credentials.md
│   └── emergency-credentials.md
├── lifecycle/
│   ├── issuance.md
│   ├── renewal.md
│   ├── rotation.md
│   └── revocation.md
└── verification/
    ├── credential-reuse.md
    ├── credential-expiration.md
    └── compromised-credential.md
```

### 44\. Secret rotation lifecycle

Prepare

Establish replacement credential and affected consumers

Distribute

Deliver securely to authorised consumers

Activate

Begin using the replacement

Verify

Confirm authentication and service continuity

Retire

Revoke the previous credential when safe

Record

Preserve rotation evidence

Rotation must account for actual application capabilities, active connections, token validity, offline devices and interrupted rotation.

### PART XV — CRYPTOGRAPHIC INFRASTRUCTURE

### 45\. Cryptography structure

```text
cryptography/
├── README.md
├── governance/
│   ├── approved-cryptography.md
│   ├── cryptographic-agility.md
│   ├── algorithm-deprecation.md
│   └── cryptographic-inventory.md
├── protection/
│   ├── authenticated-encryption.md
│   ├── digital-signature-binding.md
│   ├── integrity-verification.md
│   └── secure-randomness-binding.md
├── providers/
│   ├── software-provider.md
│   ├── hardware-provider.md
│   └── external-provider.md
├── transition/
│   ├── algorithm-transition.md
│   ├── historical-verification.md
│   └── post-quantum-transition.md
└── verification/
    ├── cryptographic-configuration.md
    ├── provider-verification.md
    └── deprecated-algorithm.md
```

### 46\. Cryptographic agility

Vimbai should be capable of evolving its infrastructure cryptography without requiring a redesign of its financial architecture.

Cryptographic agility shall encompass algorithm identifiers, provider compatibility, key versions, migration procedures, historical signature verification and future algorithm transitions.

It must not permit arbitrary unreviewed cryptographic algorithms.

Post-quantum readiness shall be treated as a controlled compatibility and migration objective, not a claim that current infrastructure is already quantum-resistant.

### 47\. Keys structure

```text
keys/
├── README.md
├── hierarchy/
│   ├── infrastructure-root-keys.md
│   ├── installation-keys.md
│   ├── workload-keys.md
│   ├── storage-keys.md
│   └── backup-keys.md
├── custody/
│   ├── software-key-storage.md
│   ├── hardware-backed-storage.md
│   ├── external-key-management.md
│   └── independent-key-custody.md
├── lifecycle/
│   ├── generation.md
│   ├── activation.md
│   ├── rotation.md
│   ├── retirement.md
│   ├── revocation.md
│   └── destruction.md
├── recovery/
│   ├── key-backup.md
│   ├── key-restoration.md
│   ├── lost-key.md
│   └── compromised-key.md
└── verification/
    ├── key-separation.md
    ├── key-access.md
    └── key-lifecycle-evidence.md
```

### 48\. Key separation

| Key purpose             | Required separation                                       |
| ----------------------- | --------------------------------------------------------- |
| Workload authentication | Separate from storage encryption                          |
| Release signing         | Separate from application authentication                  |
| Database encryption     | Separate from ordinary administrative credentials         |
| Backup encryption       | Independently recoverable                                 |
| Federation trust        | Scoped to applicable trust domain                         |
| Application signing     | Governed by authoritative application contracts           |
| Ledger evidence         | Governed by Ledger Core and applicable security contracts |

Infrastructure Security must not invent another ledger hashing or signing mechanism.

### 49\. Certificates structure

```text
certificates/
├── README.md
├── authorities/
│   ├── public-certificate-authority.md
│   ├── private-certificate-authority.md
│   └── sovereign-trust-authority.md
├── issuance/
│   ├── server-certificates.md
│   ├── workload-certificates.md
│   └── federation-certificates.md
├── lifecycle/
│   ├── certificate-renewal.md
│   ├── certificate-expiration.md
│   ├── certificate-revocation.md
│   └── trust-anchor-rotation.md
├── offline/
│   ├── offline-certificate-validation.md
│   ├── offline-renewal.md
│   └── revocation-freshness.md
└── verification/
    ├── certificate-chain.md
    ├── certificate-identity.md
    └── certificate-expiration.md
```

### PART XVI — DATABASE AND STORAGE SECURITY

### 50\. Database structure

```text
database/
├── README.md
├── postgresql/
│   ├── deployment-security.md
│   ├── authentication.md
│   ├── connection-encryption.md
│   ├── database-roles.md
│   ├── network-restrictions.md
│   └── configuration-baseline.md
├── permissions/
│   ├── application-access.md
│   ├── migration-access.md
│   ├── backup-access.md
│   ├── monitoring-access.md
│   └── administrative-access.md
├── protection/
│   ├── database-at-rest.md
│   ├── transaction-log-protection.md
│   ├── replication-protection.md
│   └── database-audit-evidence.md
├── legacy/
│   ├── neo4j-migration-security.md
│   ├── legacy-credential-retirement.md
│   └── legacy-volume-protection.md
└── verification/
    ├── database-exposure.md
    ├── database-identity.md
    ├── database-permissions.md
    ├── database-tls.md
    └── database-backup-security.md
```

### 51\. Database security requirements

PostgreSQL deployment shall require authenticated connections, restricted network exposure, explicit database identity, least-privilege roles, protected credentials, compatible encryption, independently verified backups and appropriate administrative auditing.

Where the existing Database adapter requires broader permissions than desired, the actual requirements must be established and reconciled rather than silently assigning unrestricted superuser privileges.

Database transaction semantics shall remain owned by the Database adapter and Ledger Core.

### 52\. Storage structure

```text
storage/
├── README.md
├── persistent/
│   ├── database-storage.md
│   ├── document-storage.md
│   ├── configuration-storage.md
│   └── recovery-storage.md
├── encryption/
│   ├── filesystem-encryption.md
│   ├── volume-encryption.md
│   ├── object-storage-encryption.md
│   └── removable-media-encryption.md
├── permissions/
│   ├── storage-ownership.md
│   ├── mount-permissions.md
│   └── cross-workload-access.md
├── lifecycle/
│   ├── storage-provisioning.md
│   ├── storage-replacement.md
│   ├── storage-retirement.md
│   └── authorised-sanitisation.md
└── verification/
    ├── storage-encryption.md
    ├── storage-access.md
    ├── storage-integrity.md
    └── storage-recovery.md
```

### 53\. Data protection structure

```text
data_protection/
├── README.md
├── states/
│   ├── data-at-rest.md
│   ├── data-in-transit.md
│   ├── data-in-use.md
│   └── data-in-backup.md
├── infrastructure/
│   ├── temporary-data.md
│   ├── crash-dump-protection.md
│   ├── swap-protection.md
│   └── diagnostic-data.md
├── lifecycle/
│   ├── infrastructure-retention.md
│   ├── authorised-disposal.md
│   └── legal-hold-binding.md
└── verification/
    ├── unintended-data-exposure.md
    ├── residual-data.md
    └── protection-coverage.md
```

Infrastructure storage deletion must respect authoritative financial retention and immutability requirements.

### PART XVII — PRIVACY AND DATA SOVEREIGNTY

### 54\. Privacy structure

```text
privacy/
├── README.md
├── collection/
│   ├── infrastructure-data-minimisation.md
│   ├── diagnostic-minimisation.md
│   └── telemetry-minimisation.md
├── disclosure/
│   ├── administrative-disclosure.md
│   ├── external-provider-disclosure.md
│   └── cross-installation-disclosure.md
├── protection/
│   ├── sensitive-log-redaction.md
│   ├── credential-redaction.md
│   └── financial-data-exclusion.md
└── verification/
    ├── privacy-control-verification.md
    └── unintended-disclosure.md
```

### 55\. Sovereignty structure

```text
sovereignty/
├── README.md
├── ownership/
│   ├── infrastructure-ownership.md
│   ├── independent-administration.md
│   └── independent-key-custody.md
├── residency/
│   ├── data-location.md
│   ├── backup-location.md
│   ├── telemetry-location.md
│   └── cross-border-infrastructure.md
├── independence/
│   ├── provider-independence.md
│   ├── self-hosting.md
│   ├── local-trust-authority.md
│   └── infrastructure-portability.md
└── verification/
    ├── residency-evidence.md
    ├── external-dependency-evidence.md
    └── sovereign-operation.md
```

### 56\. Sovereign security principle

An independently operated Vimbai installation should be capable of controlling its infrastructure, data, backups, credentials, trust authorities and approved external connectivity.

No mandatory central security control plane should unnecessarily prevent independently authorised local operation.

Sovereignty does not remove the need for secure updates, certificate management, vulnerability remediation or recovery planning.

### PART XVIII — SOFTWARE SUPPLY-CHAIN SECURITY

### 57\. Supply-chain structure

```text
supply_chain/
├── README.md
├── provenance/
│   ├── source-provenance.md
│   ├── dependency-provenance.md
│   ├── build-provenance.md
│   └── artifact-provenance.md
├── trust/
│   ├── trusted-source-repositories.md
│   ├── trusted-builders.md
│   ├── trusted-registries.md
│   └── trusted-signers.md
├── inventory/
│   ├── software-bill-of-materials.md
│   ├── dependency-inventory.md
│   └── artifact-inventory.md
├── protection/
│   ├── dependency-substitution.md
│   ├── compromised-builder.md
│   ├── registry-compromise.md
│   └── signing-key-compromise.md
└── verification/
    ├── provenance-verification.md
    ├── signature-verification.md
    └── supply-chain-evidence.md
```

### 58\. Dependencies structure

```text
dependencies/
├── README.md
├── rust/
│   ├── cargo-lock.md
│   ├── cargo-audit-binding.md
│   ├── cargo-deny-binding.md
│   └── safe-rust-verification.md
├── native/
│   ├── native-library-inventory.md
│   ├── operating-system-packages.md
│   └── native-dependency-risk.md
├── gateway/
│   ├── gateway-dependencies.md
│   └── gateway-dependency-verification.md
├── frontend/
│   ├── flutter-dependencies.md
│   └── frontend-dependency-verification.md
└── verification/
    ├── dependency-integrity.md
    ├── dependency-advisories.md
    └── dependency-policy.md
```

The existing Safe Rust verification shall be preserved.

Safe Rust requirements for Vimbai-owned Rust code do not independently establish memory safety throughout operating systems, native dependencies, external databases or third-party infrastructure components.

### 59\. Build structure

```text
build/
├── README.md
├── environment/
│   ├── trusted-build-environment.md
│   ├── isolated-build-environment.md
│   └── build-network-access.md
├── inputs/
│   ├── source-commit.md
│   ├── locked-dependencies.md
│   ├── pinned-toolchain.md
│   └── pinned-base-images.md
├── execution/
│   ├── build-secret-protection.md
│   ├── build-permissions.md
│   └── reproducible-build-binding.md
└── verification/
    ├── build-input-verification.md
    ├── build-output-verification.md
    └── build-provenance.md
```

### 60\. Artifacts structure

```text
artifacts/
├── README.md
├── images/
│   ├── image-digest.md
│   ├── image-signature.md
│   ├── image-provenance.md
│   └── image-vulnerability-evidence.md
├── binaries/
│   ├── binary-integrity.md
│   ├── binary-signature.md
│   └── binary-provenance.md
├── bundles/
│   ├── offline-bundle-integrity.md
│   ├── bundle-manifest.md
│   └── bundle-authenticity.md
└── verification/
    ├── modified-artifact.md
    ├── unapproved-artifact.md
    └── artifact-verification.md
```

### 61\. Secure release chain

Verified source

Pinned repository commit

Verified dependencies

Lockfiles and dependency evidence

Controlled build

Approved builder and build inputs

Artifact inventory

Software bill of materials and provenance

Security verification

Vulnerability and policy checks

Release authorisation

Approved artifact signatures and digests

Deployment admission

Verify exact approved artifact

Runtime assurance

Observe actual deployed identity

A successful image build shall not automatically constitute release authorisation.

### PART XIX — RELEASE SECURITY AND DEPLOYMENT ADMISSION

### 62\. Release structure

```text
release/
├── README.md
├── approval/
│   ├── release-security-review.md
│   ├── release-approval.md
│   └── release-authority.md
├── manifests/
│   ├── security-release.schema.json
│   ├── approved-artifacts.schema.json
│   └── release-evidence.schema.json
├── distribution/
│   ├── registry-security.md
│   ├── offline-distribution.md
│   └── release-integrity.md
├── revocation/
│   ├── compromised-release.md
│   ├── release-withdrawal.md
│   └── replacement-release.md
└── verification/
    ├── release-authenticity.md
    ├── release-completeness.md
    └── release-admission.md
```

### 63\. Admission structure

```text
admission/
├── README.md
├── requirements/
│   ├── artifact-requirements.toml
│   ├── workload-requirements.toml
│   ├── network-requirements.toml
│   ├── secret-requirements.toml
│   └── storage-requirements.toml
├── bindings/
│   ├── compose-preflight.md
│   ├── kubernetes-admission.md
│   ├── docker-verification.md
│   └── offline-admission.md
└── verification/
    ├── rejected-deployment.md
    ├── approved-deployment.md
    └── admission-evidence.md
```

Deployment admission must verify effective configuration, not merely the existence of configuration files.

### 64\. Admission decisions

| Condition                                         | Proposed decision                               |
| ------------------------------------------------- | ----------------------------------------------- |
| Verified artifact and required controls satisfied | Admit                                           |
| Unknown artifact identity                         | Refuse                                          |
| Missing mandatory secret                          | Refuse                                          |
| Insecure production credential                    | Refuse                                          |
| Prohibited privileged execution                   | Refuse                                          |
| Unexpected database exposure                      | Refuse                                          |
| Required evidence unavailable                     | Indeterminate; do not admit affected deployment |
| Valid scoped exception                            | Conditional admission                           |
| Revoked artifact                                  | Refuse                                          |
| Unsupported infrastructure capability             | Refuse affected security claim or deployment    |

These are infrastructure deployment decisions. They are not another implementation of the Security domain's application authorisation decisions.

### PART XX — CONFIGURATION AND HARDENING

### 65\. Configuration structure

```text
configuration/
├── README.md
├── baselines/
│   ├── production-baseline.toml
│   ├── self-hosted-baseline.toml
│   ├── development-baseline.toml
│   ├── testing-baseline.toml
│   └── offline-baseline.toml
├── validation/
│   ├── mandatory-controls.md
│   ├── prohibited-settings.md
│   ├── incompatible-settings.md
│   └── rendered-configuration.md
├── drift/
│   ├── configuration-fingerprint.md
│   ├── configuration-drift.md
│   └── drift-remediation.md
└── evidence/
    ├── configuration-evidence.schema.json
    └── configuration-change.schema.json
```

### 66\. Hardening structure

```text
hardening/
├── README.md
├── hosts/
│   ├── host-hardening.md
│   └── operating-system-hardening.md
├── containers/
│   ├── image-hardening.md
│   └── runtime-hardening.md
├── networks/
│   ├── network-hardening.md
│   └── ingress-hardening.md
├── databases/
│   ├── postgresql-hardening.md
│   └── database-access-hardening.md
├── administration/
│   ├── operator-hardening.md
│   └── management-interface-hardening.md
└── verification/
    ├── baseline-compliance.md
    └── effective-hardening.md
```

Hardening requirements shall reference the authoritative implementation under Docker, Compose, Kubernetes or the relevant application.

There shall be no competing production manifest estate under this directory.

### PART XXI — VULNERABILITY MANAGEMENT

### 67\. Vulnerability structure

```text
vulnerability/
├── README.md
├── discovery/
│   ├── dependency-advisories.md
│   ├── image-vulnerabilities.md
│   ├── host-vulnerabilities.md
│   └── configuration-vulnerabilities.md
├── assessment/
│   ├── applicability.md
│   ├── exploitability.md
│   ├── exposure.md
│   └── severity.md
├── remediation/
│   ├── dependency-updates.md
│   ├── image-rebuilds.md
│   ├── host-patching.md
│   ├── temporary-mitigation.md
│   └── remediation-verification.md
├── disclosure/
│   ├── vulnerability-reporting.md
│   ├── coordinated-disclosure.md
│   └── security-advisories.md
└── evidence/
    ├── vulnerability-record.schema.json
    ├── remediation-record.schema.json
    └── vulnerability-review.md
```

### 68\. Vulnerability management lifecycle

Discovery must be followed by applicability assessment, exposure analysis, remediation planning, implementation, independent verification and documented closure.

Vulnerability severity alone shall not replace assessment of the affected deployment.

Exceptions must be explicit, time-bounded and supported by appropriate mitigating controls.

### PART XXII — RESOURCE PROTECTION AND AVAILABILITY

### 69\. Resource protection structure

```text
resource_protection/
├── README.md
├── compute/
│   ├── cpu-protection.md
│   ├── memory-protection.md
│   └── process-protection.md
├── storage/
│   ├── disk-exhaustion.md
│   ├── temporary-storage.md
│   └── log-exhaustion.md
├── network/
│   ├── connection-exhaustion.md
│   ├── bandwidth-protection.md
│   └── connection-budget.md
├── database/
│   ├── connection-pool-binding.md
│   ├── workload-contention.md
│   └── database-resource-protection.md
└── verification/
    ├── resource-exhaustion.md
    ├── resource-isolation.md
    └── recovery-after-exhaustion.md
```

### 70\. Availability structure

```text
availability/
├── README.md
├── failures/
│   ├── workload-failure.md
│   ├── host-failure.md
│   ├── network-failure.md
│   └── database-failure.md
├── protection/
│   ├── failure-containment.md
│   ├── dependency-isolation.md
│   ├── denial-of-service-protection.md
│   └── restart-storm-protection.md
└── verification/
    ├── partial-failure.md
    ├── degraded-operation.md
    └── independent-installation-availability.md
```

Infrastructure resource protection must not introduce arbitrary permanent limits on the number of financial transactions, organisations, Books, users or supported business activities.

Resource budgets shall be configurable and based on measured deployment capacity.

### PART XXIII — RUNTIME PROTECTION

### 71\. Runtime protection structure

```text
runtime_protection/
├── README.md
├── processes/
│   ├── process-identity.md
│   ├── process-privileges.md
│   ├── unexpected-process.md
│   └── process-isolation.md
├── integrity/
│   ├── runtime-artifact-identity.md
│   ├── filesystem-integrity.md
│   └── configuration-integrity.md
├── execution/
│   ├── execution-boundaries.md
│   ├── maintenance-execution.md
│   └── restricted-execution.md
└── verification/
    ├── runtime-integrity.md
    ├── privilege-change.md
    └── unexpected-execution.md
```

Runtime Protection shall observe and enforce infrastructure execution restrictions.

It shall not implement the Vimbai Runtime's scheduling, concurrency, task execution or distributed coordination algorithms.

### PART XXIV — DISTRIBUTED AND FEDERATED SECURITY

### 72\. Distributed structure

```text
distributed/
├── README.md
├── nodes/
│   ├── node-identity.md
│   ├── node-admission.md
│   ├── node-revocation.md
│   └── compromised-node.md
├── communication/
│   ├── authenticated-node-communication.md
│   ├── communication-boundaries.md
│   └── partition-security.md
├── authority/
│   ├── distributed-authority-binding.md
│   ├── fencing-binding.md
│   └── authority-revocation.md
├── failure/
│   ├── partial-compromise.md
│   ├── isolated-node.md
│   └── distributed-recovery.md
└── verification/
    ├── node-authentication.md
    ├── stale-authority.md
    └── partition-isolation.md
```

### 73\. Federation structure

```text
federation/
├── README.md
├── trust_domains/
│   ├── independent-trust-domain.md
│   ├── trust-domain-identity.md
│   └── trust-domain-boundary.md
├── peers/
│   ├── peer-admission.md
│   ├── peer-authentication.md
│   ├── peer-restrictions.md
│   └── peer-revocation.md
├── exchange/
│   ├── authenticated-exchange.md
│   ├── transport-protection.md
│   └── exchange-evidence.md
├── sovereignty/
│   ├── independent-key-authority.md
│   ├── independent-administration.md
│   └── cross-border-boundaries.md
└── verification/
    ├── compromised-peer.md
    ├── revoked-peer.md
    └── federation-isolation.md
```

### 74\. Federated security architecture

Trust domain A

Independent authority and keys

Trust domain B

Independent authority and keys

Explicitly authenticated and authorised exchange

Limited trust · Scoped permissions · Revocable connectivity

Trust domain C

Independent financial infrastructure

Trust domain D

Independent financial infrastructure

Trust established between installations must not automatically grant access to every organisation, Book or resource within either installation.

### PART XXV — OFFLINE AND EDGE SECURITY

### 75\. Offline structure

```text
offline/
├── README.md
├── trust/
│   ├── offline-trust-material.md
│   ├── trust-evidence-freshness.md
│   ├── offline-revocation.md
│   └── trust-expiration.md
├── artifacts/
│   ├── offline-image-verification.md
│   ├── offline-release-signatures.md
│   └── offline-advisory-bundles.md
├── operation/
│   ├── disconnected-security.md
│   ├── local-credential-protection.md
│   ├── local-administration.md
│   └── local-security-evidence.md
├── reconnection/
│   ├── trust-reassessment.md
│   ├── revocation-reconciliation.md
│   └── security-evidence-exchange.md
└── verification/
    ├── disconnected-operation.md
    ├── expired-trust-evidence.md
    └── offline-release-verification.md
```

### 76\. Offline security classification

| Security capability                   | Disconnected behaviour                                  |
| ------------------------------------- | ------------------------------------------------------- |
| Local artifact integrity verification | Available with trusted local evidence                   |
| Local storage protection              | Available with applicable local keys                    |
| Local authentication                  | Available according to authoritative identity contracts |
| Remote revocation discovery           | Unavailable until evidence is received                  |
| External certificate renewal          | Conditional on connectivity or offline arrangements     |
| Remote vulnerability intelligence     | Dependent on previously obtained evidence               |
| Local infrastructure auditing         | Available                                               |
| External security monitoring          | Conditional                                             |
| Independent recovery                  | Available when required artifacts and keys exist        |

Offline infrastructure cannot know about a remote revocation that it has not received.

The system must explicitly manage that uncertainty instead of pretending that disconnected trust evidence is always current.

### 77\. Edge structure

```text
edge/
├── README.md
├── devices/
│   ├── edge-host-security.md
│   ├── constrained-host-security.md
│   └── unattended-host-security.md
├── protection/
│   ├── physical-theft.md
│   ├── intermittent-power.md
│   ├── local-storage.md
│   └── local-administration.md
├── updates/
│   ├── interrupted-update.md
│   ├── portable-release.md
│   └── local-release-verification.md
└── verification/
    ├── constrained-resource-security.md
    └── disconnected-recovery.md
```

Vimbai must support appropriate security configurations for constrained infrastructure without requiring unnecessary monitoring clusters or external security services.

### PART XXVI — SECURITY OBSERVABILITY AND DETECTION

### 78\. Observability structure

```text
observability/
├── README.md
├── signals/
│   ├── authentication-events.md
│   ├── administrative-events.md
│   ├── deployment-events.md
│   ├── network-security-events.md
│   ├── credential-events.md
│   └── runtime-security-events.md
├── bindings/
│   ├── prometheus-binding.md
│   ├── grafana-binding.md
│   ├── opentelemetry-binding.md
│   └── infrastructure-log-binding.md
├── protection/
│   ├── telemetry-access.md
│   ├── telemetry-integrity.md
│   ├── telemetry-redaction.md
│   └── telemetry-retention.md
└── verification/
    ├── security-signal-availability.md
    └── monitoring-failure.md
```

The authoritative dashboards, alert rules and collector configurations shall remain in `infrastructure/monitoring/`.

### 79\. Detection structure

```text
detection/
├── README.md
├── scenarios/
│   ├── unexpected-network-access.md
│   ├── unexpected-privilege.md
│   ├── unexpected-artifact.md
│   ├── credential-compromise.md
│   ├── configuration-drift.md
│   └── unexpected-data-transfer.md
├── evidence/
│   ├── detection-evidence.schema.json
│   ├── event-correlation.md
│   └── evidence-confidence.md
└── verification/
    ├── detection-coverage.md
    ├── false-positive-assessment.md
    └── missed-detection-assessment.md
```

This detection capability concerns infrastructure security incidents, not unsolicited financial advice or business performance alerts.

### PART XXVII — INCIDENT RESPONSE

### 80\. Incident response structure

```text
incident_response/
├── README.md
├── preparation/
│   ├── incident-authority.md
│   ├── response-responsibilities.md
│   ├── communication-procedures.md
│   └── incident-readiness.md
├── identification/
│   ├── incident-classification.md
│   ├── affected-infrastructure.md
│   ├── affected-data.md
│   └── affected-credentials.md
├── containment/
│   ├── network-containment.md
│   ├── workload-containment.md
│   ├── credential-containment.md
│   └── installation-containment.md
├── eradication/
│   ├── compromised-artifact-removal.md
│   ├── credential-replacement.md
│   ├── configuration-remediation.md
│   └── trusted-environment-rebuild.md
├── recovery/
│   ├── secure-restoration.md
│   ├── controlled-reactivation.md
│   └── post-recovery-verification.md
└── review/
    ├── incident-report.md
    ├── root-cause-analysis.md
    ├── corrective-actions.md
    └── lessons-learned.md
```

### 81\. Incident response lifecycle

Identify

Establish what happened and affected boundaries

Contain

Prevent further unauthorised activity

Preserve

Protect relevant evidence

Eradicate

Remove compromised infrastructure or credentials

Recover

Restore a verified trusted environment

Verify

Establish security and financial integrity

Review

Correct underlying weaknesses

### 82\. Quarantine structure

```text
quarantine/
├── README.md
├── workloads/
│   ├── compromised-workload.md
│   ├── workload-network-isolation.md
│   └── workload-reactivation.md
├── hosts/
│   ├── compromised-host.md
│   ├── host-isolation.md
│   └── host-replacement.md
├── artifacts/
│   ├── compromised-image.md
│   ├── revoked-release.md
│   └── quarantined-bundle.md
├── installations/
│   ├── installation-isolation.md
│   └── installation-reactivation.md
└── verification/
    ├── quarantine-effectiveness.md
    └── quarantine-release.md
```

Quarantine shall restrict affected infrastructure while preserving relevant evidence.

It must not automatically erase financial records, delete Books or rewrite ledger history.

### 83\. Forensics structure

```text
forensics/
├── README.md
├── collection/
│   ├── infrastructure-logs.md
│   ├── deployment-evidence.md
│   ├── configuration-evidence.md
│   └── artifact-evidence.md
├── preservation/
│   ├── evidence-integrity.md
│   ├── evidence-authenticity.md
│   ├── chain-of-custody.md
│   └── restricted-evidence-storage.md
├── analysis/
│   ├── incident-timeline.md
│   ├── affected-boundaries.md
│   └── evidence-correlation.md
└── verification/
    ├── evidence-completeness.md
    ├── evidence-tampering.md
    └── evidence-access.md
```

Infrastructure forensic evidence shall remain distinct from authoritative financial audit records.

### PART XXVIII — BACKUP AND SECURE RECOVERY

### 84\. Backup structure

```text
backup/
├── README.md
├── protection/
│   ├── backup-encryption.md
│   ├── backup-integrity.md
│   ├── backup-authenticity.md
│   └── backup-access.md
├── isolation/
│   ├── independent-backups.md
│   ├── offline-backups.md
│   ├── immutable-backup-storage.md
│   └── ransomware-resistance.md
├── credentials/
│   ├── backup-credentials.md
│   ├── backup-key-custody.md
│   └── backup-key-recovery.md
└── verification/
    ├── backup-security.md
    ├── backup-restorability.md
    └── backup-tampering.md
```

### 85\. Restoration structure

```text
restoration/
├── README.md
├── preparation/
│   ├── trusted-restoration-environment.md
│   ├── restoration-authority.md
│   ├── backup-verification.md
│   └── artifact-verification.md
├── isolation/
│   ├── restoration-network.md
│   ├── restoration-credentials.md
│   └── restoration-storage.md
├── validation/
│   ├── security-validation.md
│   ├── database-validation-binding.md
│   ├── ledger-validation-binding.md
│   └── document-validation-binding.md
└── activation/
    ├── controlled-cutover.md
    ├── original-environment-fencing.md
    └── restoration-approval.md
```

### 86\. Recovery structure

```text
recovery/
├── README.md
├── infrastructure/
│   ├── host-recovery.md
│   ├── cluster-recovery.md
│   ├── network-recovery.md
│   └── workload-recovery.md
├── trust/
│   ├── trust-anchor-recovery.md
│   ├── credential-recovery.md
│   ├── key-recovery.md
│   └── certificate-recovery.md
├── compromise/
│   ├── database-compromise-recovery.md
│   ├── ransomware-recovery.md
│   ├── supply-chain-recovery.md
│   └── administrator-compromise-recovery.md
└── verification/
    ├── trusted-state-recovery.md
    ├── security-control-restoration.md
    └── independent-recovery-evidence.md
```

### 87\. Secure recovery model

Compromised infrastructure

Isolated from ordinary operation

Verified release artifacts

Verified independent backups

Trusted replacement environment

New or revalidated credentials and security controls

Independent verification

Infrastructure security · Database integrity · Ledger integrity

Authorised return to operation

### 88\. Continuity structure

```text
continuity/
├── README.md
├── planning/
│   ├── continuity-requirements.md
│   ├── critical-infrastructure.md
│   ├── recovery-time-objective.md
│   └── recovery-point-objective.md
├── operation/
│   ├── degraded-operation.md
│   ├── alternative-infrastructure.md
│   └── independent-installation-continuity.md
└── exercises/
    ├── incident-exercise.md
    ├── disaster-recovery-exercise.md
    └── continuity-evidence.md
```

Recovery objectives must be configurable and independently measured.

Infrastructure Security must never claim guaranteed zero data loss merely because backups or replication exist.

### PART XXIX — LEDGER CORE SECURITY INTEGRATION

### 89\. Financial integrity protection

Infrastructure Security shall protect the environment in which Ledger Core operates.

| Ledger guarantee | Infrastructure contribution                             |
| ---------------- | ------------------------------------------------------- |
| Atomicity        | Protect transaction execution and database connectivity |
| Consistency      | Prevent unauthorised infrastructure modification        |
| Isolation        | Protect workloads and persistence boundaries            |
| Durability       | Protect persistent storage and recovery infrastructure  |
| Immutability     | Restrict destructive administrative operations          |
| Determinism      | Verify execution artifacts and configuration            |
| Idempotency      | Protect recovery and restart environments               |
| Traceability     | Preserve infrastructure and release identities          |
| Recoverability   | Provide verified restoration environments               |

Infrastructure Security does not implement any of these financial guarantees itself.

### 90\. Financial integrity during compromise

If infrastructure compromise is suspected, affected financial operations may require containment according to authoritative application and security contracts.

Committed journal records must not be automatically deleted or modified.

Uncertain financial operations must be reconciled using their original operation identities.

Restoration must invoke authoritative ledger verification rather than creating a second financial integrity algorithm.

A valid ledger hash chain alone may not detect every malicious rewrite by a sufficiently privileged attacker who can recompute the chain. Independent trusted checkpoints or other externally protected evidence are necessary where that threat must be addressed.

The implementation of such financial evidence remains with the authoritative ledger and security components.

### PART XXX — COMPLIANCE AND ASSURANCE

### 91\. Compliance structure

```text
compliance/
├── README.md
├── frameworks/
│   ├── iso-27001-mapping.md
│   ├── iso-27002-mapping.md
│   ├── nist-csf-mapping.md
│   ├── nist-800-53-mapping.md
│   ├── cis-controls-mapping.md
│   ├── owasp-mapping.md
│   └── supply-chain-framework-mapping.md
├── requirements/
│   ├── infrastructure-control-requirements.md
│   ├── data-residency-requirements.md
│   └── operational-evidence-requirements.md
└── evidence/
    ├── control-mapping.schema.json
    ├── compliance-evidence.schema.json
    └── assessment-evidence.md
```

### 92\. Candidate security frameworks

| Framework        | Potential application                        |
| ---------------- | -------------------------------------------- |
| ISO/IEC 27001    | Information security governance              |
| ISO/IEC 27002    | Security control guidance                    |
| ISO/IEC 27017    | Cloud security controls                      |
| ISO/IEC 27018    | Applicable cloud privacy protection          |
| ISO/IEC 27035    | Incident management                          |
| ISO 22301        | Business continuity                          |
| NIST CSF         | Cybersecurity governance and lifecycle       |
| NIST SP 800-53   | Security and privacy controls                |
| NIST SP 800-207  | Zero-trust architecture                      |
| CIS Controls     | Infrastructure security baseline             |
| CIS Benchmarks   | Platform-specific hardening                  |
| OWASP            | Application and deployment security guidance |
| SLSA             | Software supply-chain assurance              |
| SPDX / CycloneDX | Software bill of materials interoperability  |

These are proposed reference frameworks. Their applicability, versions and licensing requirements must be reviewed before adoption.

Mapping controls to a framework does not establish formal certification.

### 93\. Assurance structure

```text
assurance/
├── README.md
├── evidence/
│   ├── control-evidence.md
│   ├── deployment-evidence.md
│   ├── release-evidence.md
│   ├── recovery-evidence.md
│   └── incident-evidence.md
├── review/
│   ├── independent-security-review.md
│   ├── architecture-review.md
│   ├── operational-review.md
│   └── release-review.md
├── assessments/
│   ├── security-posture.md
│   ├── control-effectiveness.md
│   └── residual-risk.md
└── readiness/
    ├── design-readiness.md
    ├── implementation-readiness.md
    └── operational-readiness.md
```

### PART XXXI — SECURITY EXCEPTIONS

### 94\. Exceptions structure

```text
exceptions/
├── README.md
├── requests/
│   ├── security-exception.schema.json
│   └── exception-requirements.md
├── assessment/
│   ├── risk-assessment.md
│   ├── compensating-controls.md
│   └── exception-scope.md
├── lifecycle/
│   ├── exception-approval.md
│   ├── exception-expiration.md
│   ├── exception-revocation.md
│   └── exception-renewal.md
└── verification/
    ├── expired-exception.md
    ├── unauthorised-exception.md
    └── compensating-control-verification.md
```

An infrastructure exception shall identify the affected control, justification, accountable authority, applicable scope, expiration, compensating controls and remediation requirements.

Exceptions must not silently override repository-wide financial integrity invariants.

### PART XXXII — INTEGRATION CONTRACTS

### 95\. Integration structure

```text
integrations/
├── README.md
├── infrastructure/
│   ├── DOCKER-INTEGRATION.md
│   ├── COMPOSE-INTEGRATION.md
│   ├── KUBERNETES-INTEGRATION.md
│   └── MONITORING-INTEGRATION.md
├── engineering/
│   ├── CI-INTEGRATION.md
│   ├── XTASK-INTEGRATION.md
│   ├── DEPENDENCY-GATE-INTEGRATION.md
│   └── RELEASE-INTEGRATION.md
├── kernel/
│   ├── LEDGER-CORE-INTEGRATION.md
│   └── LEDGER-SERVICES-INTEGRATION.md
├── domains/
│   ├── SECURITY-INTEGRATION.md
│   ├── IDENTITY-INTEGRATION.md
│   ├── AUDIT-INTEGRATION.md
│   ├── COMPLIANCE-INTEGRATION.md
│   └── RISK-INTEGRATION.md
├── platform/
│   ├── PLATFORM-IDENTITY-INTEGRATION.md
│   ├── TENANCY-INTEGRATION.md
│   ├── RBAC-INTEGRATION.md
│   ├── ABAC-INTEGRATION.md
│   ├── BOOKS-INTEGRATION.md
│   ├── DOCUMENTS-INTEGRATION.md
│   ├── EVENTS-INTEGRATION.md
│   └── OFFLINE-SYNC-INTEGRATION.md
├── adapters/
│   ├── DATABASE-INTEGRATION.md
│   ├── GATEWAY-INTEGRATION.md
│   └── WIRE-INTEGRATION.md
└── execution/
    ├── APPLICATION-INTEGRATION.md
    ├── RUNTIME-INTEGRATION.md
    ├── WORKER-INTEGRATION.md
    └── LOCAL-RUNTIME-INTEGRATION.md
```

Integration contracts for proposed or unpublished components must remain provisional until their actual repository interfaces are available and verified.

### PART XXXIII — INDEPENDENT SECURITY VERIFICATION

### 96\. Verification structure

```text
verification/
├── README.md
├── static/
│   ├── manifest-security.md
│   ├── configuration-security.md
│   ├── dependency-security.md
│   └── secret-scanning.md
├── deployment/
│   ├── rendered-compose.md
│   ├── rendered-kubernetes.md
│   ├── effective-security-context.md
│   └── effective-network-policy.md
├── execution/
│   ├── runtime-permissions.md
│   ├── runtime-isolation.md
│   ├── runtime-artifact-identity.md
│   └── runtime-secret-access.md
├── persistence/
│   ├── database-protection.md
│   ├── storage-protection.md
│   └── backup-protection.md
├── resilience/
│   ├── compromised-workload.md
│   ├── infrastructure-failure.md
│   └── secure-restoration.md
└── evidence/
    ├── verification-result.schema.json
    ├── security-control-result.schema.json
    └── verification-completeness.md
```

### 97\. Required CI expansion

The existing CI workflows should be expanded through their authoritative locations.

| Existing or proposed check             | Required treatment                |
| -------------------------------------- | --------------------------------- |
| Kustomize rendering                    | Preserve                          |
| Compose rendering                      | Preserve and expand               |
| Safe Rust verification                 | Preserve                          |
| Workspace testing                      | Preserve                          |
| PostgreSQL integration tests           | Preserve                          |
| Dependency vulnerability verification  | Establish authoritative workflow  |
| Dependency licence verification        | Reconcile existing policy         |
| Secret scanning                        | Introduce or reconcile            |
| Container image scanning               | Introduce or reconcile            |
| Image provenance verification          | Introduce                         |
| Immutable image verification           | Introduce                         |
| Manifest security validation           | Introduce                         |
| Effective network verification         | Introduce                         |
| Runtime privilege verification         | Introduce                         |
| Recovery security verification         | Introduce                         |
| Financial integrity after interruption | Bind existing authoritative tests |

The infrastructure security directory shall define acceptance requirements, while executable automation remains integrated with existing CI and XTASK ownership.

### PART XXXIV — TESTING AND BENCHMARKS

### 98\. Tests structure

```text
tests/
├── README.md
├── host/
│   ├── unauthorised-host-access.md
│   └── insecure-host-configuration.md
├── container/
│   ├── root-execution.md
│   ├── excessive-capabilities.md
│   ├── privilege-escalation.md
│   └── prohibited-mount.md
├── network/
│   ├── unauthorised-ingress.md
│   ├── unauthorised-egress.md
│   ├── lateral-movement.md
│   └── database-exposure.md
├── secrets/
│   ├── missing-secret.md
│   ├── default-secret.md
│   ├── expired-credential.md
│   └── revoked-credential.md
├── supply_chain/
│   ├── modified-image.md
│   ├── unapproved-image.md
│   ├── invalid-signature.md
│   └── missing-provenance.md
├── isolation/
│   ├── cross-installation-access.md
│   ├── cross-environment-access.md
│   └── cross-workload-access.md
├── offline/
│   ├── offline-artifact-verification.md
│   ├── expired-trust-evidence.md
│   └── disconnected-recovery.md
├── incident/
│   ├── compromised-workload.md
│   ├── compromised-credential.md
│   └── quarantine-verification.md
└── recovery/
    ├── modified-backup.md
    ├── compromised-environment.md
    └── trusted-restoration.md
```

These files define test scenarios. They must be connected to executable tests in the owning infrastructure and independent verification components.

### 99\. Benchmarks structure

```text
benchmarks/
├── README.md
├── cryptography/
│   ├── transport-overhead.md
│   └── storage-protection-overhead.md
├── network/
│   ├── segmentation-overhead.md
│   └── authenticated-connection-overhead.md
├── deployment/
│   ├── artifact-verification-time.md
│   └── admission-verification-time.md
├── observability/
│   ├── security-telemetry-overhead.md
│   └── evidence-storage-overhead.md
└── recovery/
    ├── credential-rotation-time.md
    ├── quarantine-time.md
    └── secure-restoration-time.md
```

Security overhead shall be measured under applicable workloads, including constrained infrastructure.

Performance optimisation must not silently weaken mandatory security controls.

### 100\. Fixtures structure

```text
fixtures/
├── README.md
├── identities/
│   ├── valid/
│   └── invalid/
├── certificates/
│   ├── synthetic-valid/
│   ├── synthetic-expired/
│   └── synthetic-untrusted/
├── credentials/
│   └── synthetic-test-material/
├── manifests/
│   ├── compliant/
│   └── non-compliant/
├── artifacts/
│   ├── approved/
│   └── modified/
└── evidence/
    ├── valid/
    └── invalid/
```

Fixtures must never contain real production secrets, private financial data or actual administrative credentials.

### PART XXXV — MACHINE-READABLE SPECIFICATIONS

### 101\. Specifications structure

```text
specifications/
├── controls/
│   ├── security-control.schema.json
│   ├── control-mapping.schema.json
│   └── control-evidence.schema.json
├── identity/
│   ├── workload-identity.schema.json
│   ├── installation-identity.schema.json
│   └── infrastructure-authority.schema.json
├── network/
│   ├── permitted-flow.schema.json
│   ├── trust-boundary.schema.json
│   └── network-evidence.schema.json
├── secrets/
│   ├── secret-binding.schema.json
│   ├── credential-lifecycle.schema.json
│   └── rotation-evidence.schema.json
├── artifacts/
│   ├── artifact-identity.schema.json
│   ├── artifact-provenance.schema.json
│   └── release-evidence.schema.json
├── vulnerability/
│   ├── vulnerability-record.schema.json
│   └── remediation-record.schema.json
├── incidents/
│   ├── infrastructure-incident.schema.json
│   ├── quarantine-record.schema.json
│   └── forensic-evidence.schema.json
├── recovery/
│   ├── secure-restoration.schema.json
│   └── recovery-evidence.schema.json
└── governance/
    ├── security-exception.schema.json
    ├── security-approval.schema.json
    └── assurance-result.schema.json
```

Where a schema already exists in an authoritative component, it must be referenced or extended through that component rather than duplicated.

### PART XXXVI — NORMATIVE CONTRACTS

### 102\. Contracts structure

```text
contracts/
├── SECURITY-GOVERNANCE-CONTRACT.md
├── INFRASTRUCTURE-BOUNDARY-CONTRACT.md
├── THREAT-MODEL-CONTRACT.md
├── INFRASTRUCTURE-RISK-CONTRACT.md
├── SECURITY-CONTROL-CONTRACT.md
├── ZERO-TRUST-INFRASTRUCTURE-CONTRACT.md
├── WORKLOAD-IDENTITY-CONTRACT.md
├── ADMINISTRATIVE-ACCESS-CONTRACT.md
├── PRIVILEGED-ACCESS-CONTRACT.md
├── HOST-SECURITY-CONTRACT.md
├── OPERATING-SYSTEM-SECURITY-CONTRACT.md
├── HARDWARE-SECURITY-CONTRACT.md
├── CONTAINER-SECURITY-CONTRACT.md
├── WORKLOAD-SECURITY-CONTRACT.md
├── NETWORK-SECURITY-CONTRACT.md
├── INGRESS-SECURITY-CONTRACT.md
├── EGRESS-SECURITY-CONTRACT.md
├── TRANSPORT-SECURITY-CONTRACT.md
├── INFRASTRUCTURE-ISOLATION-CONTRACT.md
├── SECRET-PROTECTION-CONTRACT.md
├── CREDENTIAL-LIFECYCLE-CONTRACT.md
├── CRYPTOGRAPHIC-INFRASTRUCTURE-CONTRACT.md
├── KEY-CUSTODY-CONTRACT.md
├── CERTIFICATE-LIFECYCLE-CONTRACT.md
├── DATABASE-SECURITY-CONTRACT.md
├── STORAGE-SECURITY-CONTRACT.md
├── DATA-PROTECTION-CONTRACT.md
├── INFRASTRUCTURE-PRIVACY-CONTRACT.md
├── SOVEREIGN-INFRASTRUCTURE-CONTRACT.md
├── SUPPLY-CHAIN-SECURITY-CONTRACT.md
├── DEPENDENCY-SECURITY-CONTRACT.md
├── BUILD-SECURITY-CONTRACT.md
├── ARTIFACT-SECURITY-CONTRACT.md
├── RELEASE-SECURITY-CONTRACT.md
├── DEPLOYMENT-ADMISSION-CONTRACT.md
├── CONFIGURATION-SECURITY-CONTRACT.md
├── VULNERABILITY-MANAGEMENT-CONTRACT.md
├── RESOURCE-PROTECTION-CONTRACT.md
├── AVAILABILITY-SECURITY-CONTRACT.md
├── RUNTIME-PROTECTION-CONTRACT.md
├── DISTRIBUTED-SECURITY-CONTRACT.md
├── FEDERATION-SECURITY-CONTRACT.md
├── OFFLINE-SECURITY-CONTRACT.md
├── EDGE-SECURITY-CONTRACT.md
├── SECURITY-OBSERVABILITY-CONTRACT.md
├── SECURITY-DETECTION-CONTRACT.md
├── INCIDENT-RESPONSE-CONTRACT.md
├── QUARANTINE-CONTRACT.md
├── FORENSIC-EVIDENCE-CONTRACT.md
├── BACKUP-SECURITY-CONTRACT.md
├── SECURE-RESTORATION-CONTRACT.md
├── SECURITY-RECOVERY-CONTRACT.md
├── SECURITY-CONTINUITY-CONTRACT.md
├── INFRASTRUCTURE-COMPLIANCE-CONTRACT.md
├── SECURITY-ASSURANCE-CONTRACT.md
├── SECURITY-EXCEPTION-CONTRACT.md
└── SECURITY-VERIFICATION-CONTRACT.md
```

Each contract shall have one authoritative location.

Subsystem documentation shall reference these contracts rather than independently reproduce normative requirements.

### PART XXXVII — OPERATIONAL RUNBOOKS

### 103\. Runbooks structure

```text
runbooks/
├── README.md
├── deployment/
│   ├── VERIFY_SECURE_DEPLOYMENT.md
│   ├── VERIFY_PRODUCTION_BASELINE.md
│   └── VERIFY_OFFLINE_DEPLOYMENT.md
├── credentials/
│   ├── ROTATE_DATABASE_CREDENTIALS.md
│   ├── ROTATE_SIGNING_CREDENTIALS.md
│   ├── REVOKE_WORKLOAD_CREDENTIALS.md
│   └── RECOVER_COMPROMISED_CREDENTIALS.md
├── certificates/
│   ├── RENEW_CERTIFICATES.md
│   ├── REVOKE_CERTIFICATES.md
│   └── ROTATE_TRUST_ANCHORS.md
├── incidents/
│   ├── COMPROMISED_HOST.md
│   ├── COMPROMISED_CONTAINER.md
│   ├── COMPROMISED_DATABASE.md
│   ├── COMPROMISED_RELEASE.md
│   ├── UNAUTHORISED_NETWORK_ACCESS.md
│   ├── SECRET_EXPOSURE.md
│   └── RANSOMWARE_INCIDENT.md
├── recovery/
│   ├── ISOLATE_INSTALLATION.md
│   ├── RESTORE_TRUSTED_ENVIRONMENT.md
│   ├── VERIFY_RECOVERED_DATABASE.md
│   ├── VERIFY_LEDGER_INTEGRITY.md
│   └── REACTIVATE_INSTALLATION.md
└── maintenance/
    ├── APPLY_SECURITY_UPDATE.md
    ├── REVIEW_INFRASTRUCTURE_ACCESS.md
    ├── REVIEW_SECURITY_EXCEPTIONS.md
    └── VERIFY_BACKUP_SECURITY.md
```

Runbooks must establish prerequisites, authority, expected effects, evidence preservation, verification and recovery requirements.

### PART XXXVIII — DOCUMENTATION ARCHITECTURE

### 104\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── INVARIANTS.md
├── SECURITY_MODEL.md
├── IMPLEMENTATION_PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
├── architecture/
│   ├── DEFENCE_IN_DEPTH.md
│   ├── ZERO_TRUST.md
│   ├── TRUST_BOUNDARIES.md
│   ├── NON_DUPLICATION.md
│   └── SOVEREIGN_SECURITY.md
├── deployment/
│   ├── DOCKER_SECURITY.md
│   ├── COMPOSE_SECURITY.md
│   ├── KUBERNETES_SECURITY.md
│   ├── SELF_HOSTED_SECURITY.md
│   ├── OFFLINE_SECURITY.md
│   └── FEDERATED_SECURITY.md
├── protection/
│   ├── HOST_PROTECTION.md
│   ├── NETWORK_PROTECTION.md
│   ├── WORKLOAD_PROTECTION.md
│   ├── SECRET_PROTECTION.md
│   ├── DATABASE_PROTECTION.md
│   ├── STORAGE_PROTECTION.md
│   └── SUPPLY_CHAIN_PROTECTION.md
├── operations/
│   ├── SECURITY_ADMINISTRATION.md
│   ├── CREDENTIAL_ROTATION.md
│   ├── VULNERABILITY_MANAGEMENT.md
│   ├── INCIDENT_RESPONSE.md
│   ├── QUARANTINE.md
│   ├── FORENSICS.md
│   └── SECURE_RECOVERY.md
├── evidence/
│   ├── REPOSITORY_BASELINE.md
│   ├── FINDINGS_REGISTER.md
│   ├── CONTROL_COVERAGE.md
│   ├── SECURITY_EVIDENCE.md
│   └── READINESS_EVIDENCE.md
└── components/
    └── [Mirror substantive infrastructure security files]
```

### 105\. Per-file documentation requirements

Every substantive security component shall document its purpose, ownership, scope, exclusions, dependencies, consumers, security requirements, threat coverage, configuration, applicable trust boundaries, failure behaviour, recovery, verification, evidence and acceptance criteria.

Machine-readable files shall additionally document their schema, compatibility requirements, versioning and authoritative consumer.

No documentation file shall claim implemented protection without supporting evidence.

### PART XXXIX — NORMATIVE SECURITY INVARIANTS

### 106\. Infrastructure security invariants

| ID       | Binding requirement                                                                  |
| -------- | ------------------------------------------------------------------------------------ |
| ISEC-001 | Infrastructure Security shall not implement financial logic                          |
| ISEC-002 | Ledger Core shall remain authoritative                                               |
| ISEC-003 | Application Security shall remain authoritative for application decisions            |
| ISEC-004 | Infrastructure controls shall have explicit owners                                   |
| ISEC-005 | Existing working infrastructure shall be expanded rather than unnecessarily replaced |
| ISEC-006 | Security configurations shall remain with their authoritative implementation owners  |
| ISEC-007 | Network location shall not establish sufficient trust                                |
| ISEC-008 | Infrastructure identities shall be explicitly established                            |
| ISEC-009 | Infrastructure identity shall not automatically grant Book access                    |
| ISEC-010 | Administrative access shall follow least privilege                                   |
| ISEC-011 | Privileged access shall be independently accountable                                 |
| ISEC-012 | Emergency access shall be scoped and reviewed                                        |
| ISEC-013 | Ordinary workloads shall not execute with unnecessary privileges                     |
| ISEC-014 | Privileged containers shall be prohibited by default                                 |
| ISEC-015 | Host namespace access shall be restricted                                            |
| ISEC-016 | Container runtime socket access shall be restricted                                  |
| ISEC-017 | Writable filesystem access shall be explicitly authorised                            |
| ISEC-018 | Network connectivity shall be explicitly permitted                                   |
| ISEC-019 | Default-deny network policies shall be independently verified                        |
| ISEC-020 | Database exposure shall be restricted                                                |
| ISEC-021 | Administrative interfaces shall be restricted                                        |
| ISEC-022 | Monitoring interfaces shall be restricted                                            |
| ISEC-023 | Transport authentication shall not be silently disabled                              |
| ISEC-024 | External connectivity shall be explicitly governed                                   |
| ISEC-025 | Installation isolation shall remain distinct from tenant isolation                   |
| ISEC-026 | Independent installations shall support independent credentials                      |
| ISEC-027 | Independent installations shall support independent trust authorities                |
| ISEC-028 | Shared infrastructure risks shall be documented                                      |
| ISEC-029 | Production credentials shall not use insecure defaults                               |
| ISEC-030 | Secrets shall not be committed to the repository                                     |
| ISEC-031 | Secrets shall be available only to authorised consumers                              |
| ISEC-032 | Secret values shall not appear in ordinary diagnostic output                         |
| ISEC-033 | Credentials shall support applicable rotation and revocation                         |
| ISEC-034 | Cryptographic implementations shall be established and reviewed                      |
| ISEC-035 | Infrastructure shall not invent cryptographic algorithms                             |
| ISEC-036 | Cryptographic key purposes shall remain separated                                    |
| ISEC-037 | Key custody shall be explicitly governed                                             |
| ISEC-038 | Key recovery requirements shall be independently verified                            |
| ISEC-039 | Certificate identity and validity shall be verified                                  |
| ISEC-040 | Cryptographic transitions shall preserve required historical verification            |
| ISEC-041 | PostgreSQL deployment architecture shall be respected                                |
| ISEC-042 | Legacy database migration shall preserve authoritative data                          |
| ISEC-043 | Database roles shall follow least privilege                                          |
| ISEC-044 | Database connection credentials shall be protected                                   |
| ISEC-045 | Persistent storage protection shall be independently verified                        |
| ISEC-046 | Infrastructure deletion shall respect financial retention requirements               |
| ISEC-047 | Infrastructure telemetry shall minimise sensitive data                               |
| ISEC-048 | External telemetry shall not be mandatory                                            |
| ISEC-049 | Data residency requirements shall be explicitly documented                           |
| ISEC-050 | Production artifacts shall have immutable identities                                 |
| ISEC-051 | Release artifacts shall have verifiable provenance                                   |
| ISEC-052 | Build inputs shall be traceable                                                      |
| ISEC-053 | Dependency verification shall be independently evidenced                             |
| ISEC-054 | Safe Rust verification shall be preserved                                            |
| ISEC-055 | Unapproved artifacts shall not be admitted                                           |
| ISEC-056 | Revoked artifacts shall not be newly admitted                                        |
| ISEC-057 | Mandatory security evidence shall be verified before admission                       |
| ISEC-058 | Security exceptions shall be explicitly authorised                                   |
| ISEC-059 | Security exceptions shall have expiration and scope                                  |
| ISEC-060 | Resource controls shall remain configurable                                          |
| ISEC-061 | Resource exhaustion shall not authorise unsafe financial operations                  |
| ISEC-062 | Infrastructure failures shall be contained where possible                            |
| ISEC-063 | Compromised workloads shall be isolatable                                            |
| ISEC-064 | Quarantine shall preserve applicable evidence                                        |
| ISEC-065 | Incident response shall not rewrite financial history                                |
| ISEC-066 | Recovery shall not blindly repost uncertain transactions                             |
| ISEC-067 | Backup integrity shall be independently verified                                     |
| ISEC-068 | Backup credentials shall be appropriately isolated                                   |
| ISEC-069 | Restoration shall occur in a trusted environment                                     |
| ISEC-070 | Restored financial state shall undergo authoritative verification                    |
| ISEC-071 | Offline trust uncertainty shall be explicitly represented                            |
| ISEC-072 | Federation trust shall remain scoped and revocable                                   |
| ISEC-073 | A compromised federation peer shall not automatically compromise all peers           |
| ISEC-074 | Monitoring shall not replace security enforcement                                    |
| ISEC-075 | Process liveness shall not establish security readiness                              |
| ISEC-076 | Security claims shall require supporting evidence                                    |
| ISEC-077 | Compliance mapping shall not be represented as certification                         |
| ISEC-078 | Security controls shall be independently testable                                    |
| ISEC-079 | Unsupported protections shall not be reported as active                              |
| ISEC-080 | Infrastructure security shall remain portable and independently operable             |

### PART XL — IMPLEMENTATION ROADMAP

### 107\. Dependency-first implementation sequence

| Phase | Required work                                       |
| ----- | --------------------------------------------------- |
| 1     | Complete repository-wide security discovery         |
| 2     | Reconcile applicable AGENTS and ADRs                |
| 3     | Expand existing security README                     |
| 4     | Establish responsibility boundaries                 |
| 5     | Establish infrastructure threat model               |
| 6     | Establish security control catalogue                |
| 7     | Establish infrastructure risk register              |
| 8     | Reconcile PostgreSQL security architecture          |
| 9     | Reconcile legacy database migration security        |
| 10    | Reconcile Kubernetes network policies               |
| 11    | Establish permitted network flows                   |
| 12    | Verify actual network enforcement                   |
| 13    | Reconcile Compose network protection                |
| 14    | Establish ingress restrictions                      |
| 15    | Establish egress restrictions                       |
| 16    | Establish transport security requirements           |
| 17    | Establish infrastructure identities                 |
| 18    | Establish administrative access controls            |
| 19    | Establish privileged access requirements            |
| 20    | Establish host security baseline                    |
| 21    | Establish operating system controls                 |
| 22    | Establish hardware capability requirements          |
| 23    | Harden Docker images                                |
| 24    | Establish Kubernetes workload security contexts     |
| 25    | Establish Compose workload hardening                |
| 26    | Establish independent installation isolation        |
| 27    | Establish environment isolation                     |
| 28    | Reconcile existing secret consumers                 |
| 29    | Remove insecure production credential defaults      |
| 30    | Establish secret provisioning and rotation          |
| 31    | Establish cryptographic infrastructure requirements |
| 32    | Establish key custody requirements                  |
| 33    | Establish certificate lifecycle                     |
| 34    | Establish database access restrictions              |
| 35    | Establish storage protection                        |
| 36    | Establish privacy and sovereignty controls          |
| 37    | Establish immutable image identities                |
| 38    | Establish dependency security verification          |
| 39    | Establish build provenance                          |
| 40    | Establish artifact signatures and verification      |
| 41    | Establish release security admission                |
| 42    | Establish configuration drift verification          |
| 43    | Establish vulnerability management                  |
| 44    | Establish resource protection                       |
| 45    | Establish runtime protection                        |
| 46    | Establish distributed security contracts            |
| 47    | Establish federation security contracts             |
| 48    | Establish offline security contracts                |
| 49    | Establish constrained-host security                 |
| 50    | Establish security monitoring integration           |
| 51    | Establish infrastructure incident detection         |
| 52    | Establish incident response                         |
| 53    | Establish quarantine procedures                     |
| 54    | Establish forensic evidence protection              |
| 55    | Establish backup security                           |
| 56    | Establish trusted restoration                       |
| 57    | Establish security continuity                       |
| 58    | Establish compliance control mappings               |
| 59    | Establish security assurance                        |
| 60    | Establish exception governance                      |
| 61    | Expand infrastructure CI security gates             |
| 62    | Integrate independent financial verification        |
| 63    | Execute infrastructure security tests               |
| 64    | Measure security overhead                           |
| 65    | Complete operational runbooks                       |
| 66    | Complete per-file documentation                     |
| 67    | Conduct independent D4 design review                |
| 68    | Establish production security acceptance evidence   |

### PART XLI — D4 DESIGN READINESS

### 108\. Infrastructure Security review checklist

### Infrastructure Security D4 review

0/31

### 0%

Complete repository discovery

Applicable AGENTS and ADRs reconciled

Existing README expanded

Responsibility boundaries established

Threat model completed

Control catalogue completed

PostgreSQL security reconciled

Network policy contracts completed

Host security baseline completed

Container security baseline completed

Infrastructure identity specified

Administrative access specified

Secrets lifecycle specified

Cryptographic infrastructure specified

Database protection specified

Storage protection specified

Privacy and sovereignty specified

Supply-chain security specified

Artifact and release admission specified

Vulnerability management specified

Resource protection specified

Distributed and federated security specified

Offline security specified

Security monitoring specified

Incident response specified

Quarantine and forensics specified

Backup and restoration specified

Independent verification specified

CI and XTASK integration reconciled

Per-file documentation completed

Independent design approval

Manual review aid. Checking items does not independently certify design readiness.

### 109\. Production acceptance scenarios

| Scenario                                           | Required outcome                             |
| -------------------------------------------------- | -------------------------------------------- |
| Unauthorised external database connection          | Refused                                      |
| Unauthorised workload communication                | Refused                                      |
| Unexpected administrative interface exposure       | Verification failed                          |
| Missing production secret                          | Deployment refused                           |
| Insecure default credential                        | Deployment refused                           |
| Expired applicable credential                      | Authentication refused                       |
| Revoked workload identity                          | Applicable access refused                    |
| Invalid certificate                                | Connection refused                           |
| Modified release artifact                          | Admission refused                            |
| Missing mandatory provenance                       | Admission refused                            |
| Prohibited privileged container                    | Admission refused                            |
| Unexpected host filesystem mount                   | Admission refused                            |
| Cross-installation access attempt                  | Refused                                      |
| Development workload accessing production database | Refused                                      |
| Compromised container                              | Containment possible                         |
| Compromised administrator                          | Access revocation and investigation possible |
| Compromised release                                | Withdrawal and trusted replacement possible  |
| Modified backup                                    | Restoration refused                          |
| Lost host                                          | Secure recovery possible                     |
| Disconnected installation                          | Supported local security remains operational |
| Unavailable monitoring service                     | Core security enforcement remains active     |
| Expired security exception                         | Exception no longer accepted                 |
| Database interruption                              | Authoritative transaction recovery preserved |
| Ledger integrity verification failure              | Affected restoration activation refused      |

### PART XLII — EXPECTED SECURITY CAPABILITIES

### 110\. What the expanded infrastructure will enable

Defence in depth

Multiple independently enforced protection layers.

Zero-trust infrastructure

Explicit identities, trust boundaries and restricted communication.

Sovereign security

Independent infrastructure, credentials and trust authorities.

Credential protection

Controlled provisioning, custody, rotation and revocation.

Verified supply chain

Traceable builds and independently verified release artifacts.

Failure containment

Restricted communication and independent installation boundaries.

Offline security

Local verification and independently operable protection.

Secure disaster recovery

Trusted restoration and independently verified financial integrity.

Infrastructure accountability

Traceable administrative actions and security evidence.

Independent assurance

Security claims supported by actual verification.

### PART XLIII — EXISTING FILE RECONCILIATION

### 111\. Required treatment of existing files

| Existing file                                        | Required treatment                                      |
| ---------------------------------------------------- | ------------------------------------------------------- |
| infrastructure/security/README.md                    | Preserve and comprehensively expand                     |
| infrastructure/README.md                             | Reconcile security architecture                         |
| infrastructure/kubernetes/base/network-policies.yaml | Reconcile actual workload connectivity                  |
| infrastructure/kubernetes/base/calculation-api.yaml  | Reconcile image identity and security context           |
| infrastructure/compose/compose.yaml                  | Reconcile credentials, networks and database            |
| infrastructure/docker/Dockerfile.rust                | Reconcile image hardening and build provenance          |
| .github/workflows/iac-validate.yml                   | Expand security validation                              |
| .github/workflows/library-ci.yml                     | Preserve tests and reconcile documented security checks |
| rust/crates/adapters/database/src/choose.rs          | Preserve authoritative deployment selection             |
| rust/crates/domains/security/src/lib.rs              | Preserve application security ownership                 |
| rust/crates/domains/security/Cargo.toml              | Preserve crate identity and dependency boundaries       |

### PART XLIV — REPOSITORY EVIDENCE

### 112\. Verified sources

The following repository resources were inspected at commit `445c77b7ea08eaa446a4388a54075acdd71a598c`.

| Repository resource               | Inspection status              |
| --------------------------------- | ------------------------------ |
| Infrastructure Security directory | Complete recursive inventory   |
| Security README                   | Completely read                |
| Infrastructure README             | Completely read                |
| Compose manifest                  | Completely read                |
| Rust Dockerfile                   | Completely read                |
| Kubernetes calculation API        | Completely read                |
| Network policies                  | Completely read                |
| Infrastructure CI                 | Completely read                |
| Library CI                        | Completely read                |
| Database selector                 | 4,200 of 4,234 characters read |
| Security crate library            | Completely read                |
| Security crate manifest           | Completely read                |
| Root AGENTS.md                    | Initial 4,200 characters read  |

### 113\. Completion status

Existing target files inspected

### 1/1

Repository findings

### 20

Normative invariants

### 80

Proposed normative contracts

### 57

Implementation phases

### 68

Design review gates

### 31

D4 certification

Pending

### Outstanding work and limitations

The complete existing Infrastructure Security directory was inspected, together with the relevant files identified above.

The full repository-wide AGENTS instructions, ADR documents, open pull requests, branches, work claims, application security implementation, database TLS implementation, dependency policy files and all infrastructure consumers have not been completely audited during this turn.

The expanded directory structure, infrastructure controls, candidate frameworks, security baselines and operational contracts are proposed design decisions. Supporting documents have been specified but not individually authored.

No repository files were modified, and no security scans, penetration tests, deployment tests or recovery exercises were executed. Consequently, neither D4 readiness nor production security certification has been established.

### PART XLV — FINAL ARCHITECTURAL PRINCIPLE

### 114\. Vimbai security separation

| Component               | Fundamental responsibility                                |
| ----------------------- | --------------------------------------------------------- |
| Ledger Core             | Protect financial recording integrity                     |
| Security domain         | Govern application security                               |
| Identity                | Establish application identities                          |
| RBAC and ABAC           | Determine applicable application permissions              |
| Tenancy                 | Protect organisation and Book boundaries                  |
| Database                | Protect persistence and transaction correctness           |
| Runtime                 | Govern execution and concurrency                          |
| Docker                  | Construct and distribute secure images                    |
| Compose                 | Execute secure single-host deployments                    |
| Kubernetes              | Execute secure cluster deployments                        |
| Monitoring              | Observe infrastructure behaviour                          |
| Infrastructure Security | Govern and independently verify infrastructure protection |

Infrastructure Security should become Vimbai's comprehensive infrastructure defence and assurance foundation without becoming another financial engine, application security engine or orchestration platform.

The objective is to protect Vimbai from the physical hardware and operating system through containers, networks, credentials, databases, software supply chains and recovery environments.

Whether Vimbai operates on a small privately controlled computer, an organisational server, a government-controlled cluster or independently administered federated infrastructure, the same authoritative financial components must remain protected.

Security must be comprehensive, independently verifiable, resilient, configurable, privacy-preserving and sovereign — without unnecessary duplication or dependence on a mandatory central infrastructure authority.

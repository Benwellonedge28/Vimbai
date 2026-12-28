### Vimbai — GitHub Workflows Comprehensive System Design Document

Proposed document: `Vimbai/.github/workflows/WORKFLOWS-DESIGN.md` Architecture: Repository-wide continuous integration, continuous delivery, security, verification and release orchestration Implementation strategy: Expand and strengthen existing workflows Design readiness target: D4 Scope: Entire Vimbai repository, including Rust, Flutter, infrastructure, contracts, documentation and distribution.

### 0. Readiness for implementation

Status at 2026-12-13: *not ready to implement as a single document*. It is ready to be cut into work packages once four reconciliations are done. This section is the governance reconciliation Part XXXI asked for and supersedes any earlier statement that the reconciliation is outstanding.

Verified against the repository and the live repository settings at main `19cc93c5`:

| Item | Verified |
| ---------------------- | --------------------------------------------------------------------------------------- |
| Baseline commit | `d7ec3da7` (2026-12-08) is on main and 38 commits behind it |
| Workflow files | 13 workflow YAML files, `README.md` and this document; no nested directories |
| Ruleset | "main keeps its gates" (id 28050434), active, branch target |
| Environments | `production` only; no `staging` environment exists |
| Existing gates | `scripts/preflight.sh` runs fmt, clippy with `-D warnings`, workspace tests, the native wheel rebuild and seam parity |

Four reconciliations before implementation:

1. Re-pin the baseline to `19cc93c5` and re-inspect the 13 workflows against the ruleset and the single environment that actually exist.
2. Reconcile every gate proposed here with what `scripts/preflight.sh` and `xtask` already run, so CI calls the existing gates instead of describing new ones.
3. Fold sections 4.1 and 17 into Codex pull request #95 (production deployment credentials) rather than duplicating it, and leave anything claimed by #96 alone. Two agents must never work the same task.
4. Cut the document into one work package per pull request, each with its own done criteria:

| Package | Scope | Done when |
| ------- | ------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| W1 | Immutable images: publish by digest, never a mutable tag | staging and production reference digests, and rollback was proven against a previous digest |
| W2 | Verified rollback: restore a named digest and prove health | a staging rollback run ends healthy and records the digest it restored |
| W3 | One image build, one publish; duplicates removed | `docker-publish.yml` is the only builder and other workflows consume its artifact |
| W4 | Reusable contracts under `.github/actions` and `.github/ci` | two workflows share one composite action with no copied steps |
| W5 | Supply chain: signed artifacts and provenance | a released image verifies against its attestation |

A `staging` environment must be created before the W1 and W2 gates mean anything.

Out of scope for every package: financial logic, ledger-core posting, anything business-specific, and any task Codex has claimed.

### PART I — REPOSITORY INSPECTION

### 1. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of `.github/workflows/`.

| Property                     | Verified information                     |
| ---------------------------- | ---------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                   |
| Target directory             | .github/workflows/                       |
| Pinned commit                | d7ec3da7a178581208da1091af72e7e74449cbce |
| Existing files               | 14                                       |
| Existing workflow YAML files | 13                                       |
| Existing documentation files | 1                                        |
| Existing nested directories  | None                                     |

Technically, `.github/workflows/` is not a Rust crate. It is Vimbai's GitHub Actions automation and orchestration boundary.

It shall coordinate the building, testing, verification, packaging and deployment of Vimbai without implementing financial logic or duplicating other crates, including `ledger_core`.

### 2. Actual existing directory structure

The following structure exists at the inspected commit:

```text
Vimbai/.github/workflows/
├── README.md
├── cd-production.yml
├── cd-rollback.yml
├── cd-staging.yml
├── ci-main.yml
├── docker-publish.yml
├── documentation-import.yml
├── iac-validate.yml
├── library-ci.yml
├── observability.yml
├── registry-cleanup.yml
├── release-automation.yml
├── repo-management.yml
└── security-scan.yml
```

Vimbai already has a foundation for CI/CD, infrastructure validation, container publication, security scanning, repository management and release automation.

The correct strategy is to expand these workflows, reconcile their responsibilities and eliminate unsafe or duplicated automation rather than replace everything with an unrelated CI/CD system.

### 3. Existing workflow implementation findings

I inspected the actual workflow YAML definitions, the workflow README, the existing deployment script and the opening governance requirements in the root `AGENTS.md`.

The inspection reveals several important inconsistencies that must be addressed before expanding the automation architecture.

### 3.1 Existing workflow responsibilities

| Workflow                 | Actual implementation                                                                  |
| ------------------------ | -------------------------------------------------------------------------------------- |
| library-ci.yml           | Safe Rust verification, formatting, Clippy, workspace tests, PostgreSQL integration    |
| ci-main.yml              | Go module detection, Go testing, Flutter analysis, testing and Android debug APK build |
| docker-publish.yml       | Publication of four container images                                                   |
| cd-staging.yml           | Staging image build and Kubernetes deployment                                          |
| cd-production.yml        | Production image build and Kubernetes deployment                                       |
| cd-rollback.yml          | Manual Kubernetes image rollback                                                       |
| documentation-import.yml | JSON documentation import and pull-request creation                                    |
| iac-validate.yml         | Kustomize and Docker Compose validation                                                |
| observability.yml        | Monitoring configuration parsing                                                       |
| registry-cleanup.yml     | Scheduled container registry cleanup                                                   |
| release-automation.yml   | Tag-triggered GitHub release creation                                                  |
| repo-management.yml      | Stale issue management and advisory PR title validation                                |
| security-scan.yml        | Secret scanning, dependency auditing, CodeQL and SBOM generation                       |

### 3.2 Existing Rust verification

The actual `library-ci.yml` executes:

```bash
cargo run -p xtask -- safety
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p vimbai_local -p vimbai_sync
cargo test --workspace
```

It also provisions a PostgreSQL 16 service and supplies the environment variables required by the deployment-store, local-runtime and synchronisation integration tests.

This is a valuable existing foundation.

The workflow correctly recognises that a skipped integration test must not be mistaken for a successful test.

However, the inspected Cargo commands do not explicitly use `--locked`, and the PostgreSQL service uses a mutable image tag rather than an immutable digest.

These require reconciliation with reproducible-build requirements.

### 3.3 Existing Flutter verification

The current `ci-main.yml` specifies:

* Flutter 3.50.0.

* Java 17 using Temurin.

* Dart formatting verification.

* Flutter static analysis.

* Flutter tests.

* Android debug APK compilation.

* Gradle dependency caching.

The existing Android build gate shall be preserved.

The inspected workflow does not establish equivalent build verification for iOS, Windows, macOS, Linux and Web.

### 3.4 Existing Go verification

The current workflow dynamically discovers changed Go modules by locating their `go.mod` files.

This avoids assuming that each top-level directory is a Go service.

However, the change-detection logic requires improvement:

* Pull-request comparison should use the actual base and head commits.

* Dependency changes in `go.sum` must trigger applicable verification.

* Deleted files and renamed modules require correct handling.

* Change-detection failures must not silently produce an empty matrix.

* Dependabot pull requests must receive applicable verification.

* Shared dependencies must trigger downstream consumer tests.

### 3.5 Existing container architecture

The actual `docker-publish.yml` publishes four images.

| Image           | Rust package or source | Executable    |
| --------------- | ---------------------- | ------------- |
| calculation-api | vimbai_api             | vimbai-api    |
| sync            | vimbai_sync            | vimbai-sync   |
| worker          | vimbai_worker          | vimbai-worker |
| api-gateway     | gateway/go             | Gateway image |

The existing Dockerfile locations are:

```text
infrastructure/docker/Dockerfile.rust
infrastructure/docker/Dockerfile.gateway
```

The Rust images share a Dockerfile with package and binary build arguments.

This is the correct foundation for container publication and should become the common build path used by staging, production and release automation.

Currently, the workflow builds for `linux/amd64`. Additional architectures must be introduced through verified compatibility requirements.

### 4. Critical existing deployment inconsistencies

### 4.1 Production deployment credential handling

The production workflow checks:

```bash
if [ -z "$KUBE_CONFIG" ]; then
```

However, unlike the staging and rollback workflows, the inspected production job does not assign `KUBE_CONFIG` from the production secret before that check.

Consequently, the checked-in configuration does not establish that the deployment credential check can succeed.

This can result in a successful-looking workflow that never deploys anything.

### 4.2 Duplicate and inconsistent container builds

The production and staging workflows maintain separate image-building logic from `docker-publish.yml`.

The production workflow contains this service list:

```bash
SERVICES=(
  "api-gateway"
  ""
  "alerts-service"
)
```

The staging workflow lists only `api-gateway`.

Neither list matches the four-image architecture established in `docker-publish.yml`.

Both deployment workflows also conditionally skip missing Dockerfiles.

This must be corrected. A deployment pipeline shall not report successful image preparation when required images were never built.

### 4.3 Mutable deployment images

The existing `scripts/deploy.sh` applies a Kubernetes overlay, discovers Deployments in the selected namespace, restarts them and waits for rollout completion.

This improves upon restarting only the gateway.

However, the script explicitly documents reliance on `:latest` images.

A successful rollout does not necessarily establish that every component is running the intended release.

The target architecture shall deploy immutable image digests from a verified release manifest.

### 4.4 Incomplete rollback

The current rollback workflow defaults to:

```bash
SERVICES=(
  "api-gateway"
)
```

Despite describing an all-service rollback when no specific service is supplied, it defaults to rolling back only the gateway.

It also accepts manually supplied version and service strings directly into shell source.

The expanded architecture must validate those inputs, resolve them through an authoritative deployment inventory and verify compatibility before execution.

Rollback must cover the intended release components without reversing committed financial records.

### 4.5 Production deployment approval

The staging and rollback jobs explicitly reference GitHub deployment environments.

The inspected production build-and-deploy job does not declare a `production` environment.

Production environment protection, approval requirements and secret restrictions therefore require reconciliation.

Actual GitHub environment settings have not yet been inspected.

### 5. Existing security and governance findings

| Finding                                                         | Required correction                                      |
| --------------------------------------------------------------- | -------------------------------------------------------- |
| Third-party actions use full commit SHA references              | Preserve and verify this policy                          |
| Security scanning is primarily scheduled or manual              | Add appropriate PR and release gates                     |
| Trivy is advisory                                               | Define explicit blocking vulnerability policy            |
| Secret scanning uses --only-verified                            | Assess unverified and historical secret coverage         |
| SBOM is generated from repository contents                      | Add artifact-specific SBOMs                              |
| Documentation import validates basic paths                      | Add symlink, encoding, size and schema protections       |
| Registry cleanup retains a configured number of recent versions | Protect deployed, supported and rollback artifacts       |
| Registry cleanup retrieves one page of versions                 | Implement complete pagination                            |
| Release creation is triggered independently by tags             | Require verified release evidence                        |
| PR title validation is advisory                                 | Clearly distinguish advisory and mandatory checks        |
| Several jobs skip when prerequisites are missing                | Introduce explicit skipped, failed and verified outcomes |

### 6. Existing documentation inconsistencies

The workflow README states that fourteen workflows exist. The verified directory contains thirteen YAML workflows.

The README also describes release automation as starting on a push to `main`, whereas the actual `release-automation.yml` starts on matching version tags.

The README documents three required checks:

```text
Rust fmt / clippy / test
test-flutter
test-go
```

These names shall be preserved until the actual repository ruleset has been inspected and a coordinated migration approved.

The README further documents an existing XTASK workflow documentation check:

```text
workflows::documented_workflows
```

The expanded architecture shall preserve and strengthen that existing verification mechanism rather than introduce a competing documentation checker.

### PART II — FUNDAMENTAL ARCHITECTURE

### 7. Purpose of `.github/workflows/`

The workflow directory shall become Vimbai's repository-wide automated engineering assurance and delivery boundary.

It shall ensure that every applicable change is:

* Architecturally consistent.

* Correctly implemented.

* Securely built.

* Independently verifiable.

* Financially conformant.

* Reproducible.

* Compatible with supported environments.

* Recoverable.

* Properly documented.

* Safe to release and deploy.

A successful workflow shall represent evidence of completed verification, not merely the absence of reported errors.

### 8. Master CI/CD architecture

### Repository changes

Human developers · Agents · Contributors · Automated systems

### Discovery and change planning

Governance, dependency impact and verification requirements

Rust verification

Flutter verification

Go verification

Infrastructure verification

Security verification

Documentation verification

Contract conformance

Financial conformance

### Mandatory merge gates

Verified evidence and repository protection

### Reproducible release construction

Binaries, applications, containers, signatures and SBOMs

### Staging verification

Integration, migration, resilience and deployment testing

### Production approval and promotion

### Verified deployment

Health, integrity, monitoring and recovery evidence

### 9. Architectural principles

| Principle             | Requirement                                                                  |
| --------------------- | ---------------------------------------------------------------------------- |
| Build once            | Promote the same verified artifacts between environments                     |
| Verify before release | Mandatory checks must complete before publication                            |
| Immutable deployment  | Deploy by verified artifact digest                                           |
| Least privilege       | Grant only required workflow permissions                                     |
| Fail closed           | Missing mandatory evidence prevents promotion                                |
| Reproducibility       | Record source, dependencies, tools and artifact identities                   |
| Modularity            | Reuse shared workflows and existing tooling                                  |
| Scalability           | Discover applicable components dynamically                                   |
| Financial integrity   | Preserve authoritative financial guarantees                                  |
| Sovereignty           | Support independent deployment without mandatory GitHub connectivity         |
| Resilience            | Recover safely from interrupted builds and deployments                       |
| Auditability          | Record every material release and deployment decision                        |
| Maintainability       | Avoid large, duplicated inline automation                                    |
| Extensibility         | Add crates, applications and platforms without rewriting unrelated pipelines |

### PART III — RESPONSIBILITY BOUNDARIES

### 10. Non-duplication matrix

| Existing component         | Authoritative responsibility              | Workflow responsibility                          |
| -------------------------- | ----------------------------------------- | ------------------------------------------------ |
| ledger_core                | Financial recording and ledger invariants | Execute existing ledger tests                    |
| Accounting                 | Accounting semantics                      | Execute accounting conformance tests             |
| Common Money               | Monetary arithmetic                       | Verify precision tests                           |
| Financial domains          | Domain-specific financial behaviour       | Build and test applicable domains                |
| Runtime                    | Execution and concurrency                 | Exercise runtime integration tests               |
| Security                   | Authorisation and security policy         | Verify security implementation                   |
| Database adapters          | Financial persistence                     | Provision test databases and execute conformance |
| Synchronisation            | Replication and reconciliation            | Exercise synchronisation tests                   |
| Contracts                  | Interface definitions                     | Verify contract compatibility                    |
| Catalogue                  | Service registration                      | Verify catalogue consistency                     |
| Flutter                    | Application presentation                  | Analyse, test, compile and package               |
| Gateway                    | API routing                               | Build and test gateway                           |
| XTASK                      | Repository engineering verification       | Invoke authoritative verification commands       |
| scripts/                   | Reusable operational commands             | Orchestrate existing scripts                     |
| infrastructure/docker/     | Container definitions                     | Build and verify images                          |
| infrastructure/kubernetes/ | Deployment manifests                      | Validate and deploy manifests                    |
| infrastructure/compose/    | Compose environments                      | Provision and validate test environments         |
| infrastructure/monitoring/ | Monitoring configuration                  | Verify configuration and collect health evidence |
| docs/                      | Architectural documentation               | Verify documentation consistency                 |
| Repository Manager         | Repository operations                     | Integrate changes through normal PR gates        |

The workflows shall not contain independent implementations of financial algorithms, database migrations, accounting rules, cryptography or ledger recovery.

### PART IV — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 11. Important GitHub Actions directory restriction

GitHub Actions discovers workflow YAML files directly inside `.github/workflows/`.

Executable workflow files cannot be organised into nested workflow directories and still be expected to execute automatically.

Reusable workflows also belong directly inside `.github/workflows/`.

Therefore, Vimbai shall use:

| Location                | Responsibility                                  |
| ----------------------- | ----------------------------------------------- |
| .github/workflows/      | Executable workflow YAML files                  |
| .github/workflows/docs/ | Supporting workflow documentation               |
| .github/actions/        | Reusable composite actions                      |
| .github/ci/             | CI-specific configuration and policy references |
| scripts/                | Reusable operational scripts                    |
| rust/xtask/             | Authoritative repository verification tooling   |
| infrastructure/         | Actual deployment definitions                   |

This preserves maintainability without creating nested workflows that GitHub cannot discover.

### 12. Proposed complete workflow directory

The thirteen existing YAML files are retained and expanded.

```text
Vimbai/.github/workflows/
├── README.md
├── AGENTS.md
├── WORKFLOWS-DESIGN.md
├── WORKFLOWS-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── SECURITY.md
├── PERMISSIONS.md
├── RUNNER-POLICY.md
├── DEPENDENCY-POLICY.md
├── ARTIFACT-POLICY.md
├── RELEASE-POLICY.md
├── DEPLOYMENT-POLICY.md
├── RECOVERY-POLICY.md
├── VERIFICATION.md
├── IMPLEMENTATION-STATUS.md
├── CHANGELOG.md
│
├── library-ci.yml                  # Existing
├── ci-main.yml                     # Existing
├── docker-publish.yml              # Existing
├── cd-staging.yml                  # Existing
├── cd-production.yml               # Existing
├── cd-rollback.yml                 # Existing
├── documentation-import.yml        # Existing
├── iac-validate.yml                # Existing
├── observability.yml               # Existing
├── registry-cleanup.yml             # Existing
├── release-automation.yml           # Existing
├── repo-management.yml              # Existing
├── security-scan.yml                # Existing
│
├── ci-governance.yml
├── ci-workflows.yml
├── ci-contracts.yml
├── ci-catalogue.yml
├── ci-documentation.yml
├── ci-integration.yml
├── ci-financial-conformance.yml
├── ci-database-conformance.yml
├── ci-runtime-conformance.yml
├── ci-security-conformance.yml
├── ci-offline-conformance.yml
├── ci-synchronisation.yml
├── ci-interoperability.yml
├── ci-migrations.yml
├── ci-resilience.yml
├── ci-compatibility.yml
├── ci-performance.yml
├── ci-accessibility.yml
├── ci-cross-platform.yml
├── ci-required-gates.yml
│
├── build-rust.yml
├── build-gateway.yml
├── build-containers.yml
├── build-android.yml
├── build-ios.yml
├── build-windows.yml
├── build-macos.yml
├── build-linux.yml
├── build-web.yml
├── build-distributions.yml
│
├── security-pr.yml
├── security-supply-chain.yml
├── security-container.yml
├── security-infrastructure.yml
├── security-release.yml
├── security-audit.yml
│
├── release-candidate.yml
├── release-verify.yml
├── release-sign.yml
├── release-provenance.yml
├── release-distribution.yml
├── release-self-hosted.yml
│
├── cd-preview.yml
├── cd-canary.yml
├── cd-verify.yml
├── cd-recovery.yml
├── cd-disaster-recovery-test.yml
│
├── maintenance-dependencies.yml
├── maintenance-artifacts.yml
├── maintenance-caches.yml
├── maintenance-runners.yml
├── maintenance-workflows.yml
│
├── reusable-plan.yml
├── reusable-rust.yml
├── reusable-go.yml
├── reusable-flutter.yml
├── reusable-native-build.yml
├── reusable-database-test.yml
├── reusable-container-build.yml
├── reusable-security-scan.yml
├── reusable-artifact-verify.yml
├── reusable-deploy.yml
├── reusable-health-check.yml
├── reusable-evidence.yml
│
└── docs/
    ├── architecture/
    ├── workflows/
    ├── security/
    ├── verification/
    ├── runners/
    ├── releases/
    ├── deployment/
    ├── recovery/
    ├── maintenance/
    └── troubleshooting/
```

This is a proposed target inventory. It does not require every workflow to become an independently triggered pipeline. Many should be reusable or called only when applicable.

No empty or placeholder workflows shall be created.

### PART V — EXISTING WORKFLOW EXPANSION

### 13. `library-ci.yml`

Purpose: Authoritative Rust workspace CI entry point.

### Required job architecture

```text
library-ci.yml
├── discover-workspace
├── resolve-toolchain
├── verify-lockfile
├── verify-safe-rust
├── verify-formatting
├── verify-clippy
├── verify-feature-compatibility
├── build-integration-binaries
├── test-workspace
├── test-database-integrations
├── verify-generated-artifacts
├── collect-evidence
└── required-result
```

The existing `Rust fmt / clippy / test` required check shall remain available during migration.

The workflow shall invoke existing XTASK safety verification.

Proposed locked commands include:

```bash
cargo run --locked -p xtask -- safety
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked -p vimbai_local -p vimbai_sync
cargo test --locked --workspace
```

Feature combinations shall be selected according to actual crate compatibility. The workflow must not assume that every feature can safely be enabled simultaneously.

### 14. `ci-main.yml`

Purpose: Preserve Go and Flutter verification while establishing reliable change planning.

```text
ci-main.yml
├── detect-changes
├── resolve-go-modules
├── resolve-flutter-impact
├── test-go
├── test-flutter
├── verify-client-contracts
├── verify-integration-impact
└── collect-results
```

Required improvements include accurate PR comparison, dependency-aware impact detection, lockfile verification and explicit handling of detection failures.

The existing Go and Flutter required-check names shall be preserved until ruleset migration is coordinated.

### 15. `docker-publish.yml`

Purpose: Unified container build and publication entry point.

```text
docker-publish.yml
├── plan
├── verify-source
├── resolve-image-inventory
├── rust-images
├── gateway-image
├── test-images
├── scan-images
├── generate-image-sboms
├── generate-provenance
├── verify-image-digests
├── publish-images
└── publish-image-manifest
```

The four existing images shall remain supported.

Image selection shall eventually consume one authoritative deployment inventory rather than maintain independent service lists in several workflows.

Mutable convenience tags may exist, but deployment shall use immutable digests.

### 16. `cd-staging.yml`

```text
cd-staging.yml
├── resolve-release-candidate
├── verify-artifact-evidence
├── verify-environment
├── verify-migration-compatibility
├── deployment-preflight
├── deploy-staging
├── verify-rollout
├── integration-smoke-tests
├── financial-smoke-tests
├── security-smoke-tests
└── publish-staging-evidence
```

Staging shall deploy the release candidate rather than rebuild unrelated images.

A staging deployment shall be considered verified only after the intended artifacts and required integration checks are confirmed.

### 17. `cd-production.yml`

```text
cd-production.yml
├── resolve-release
├── verify-release-manifest
├── verify-signatures
├── verify-staging-evidence
├── verify-production-eligibility
├── migration-preflight
├── recovery-preflight
├── production-approval
├── deploy-production
├── verify-rollout
├── verify-service-identity
├── verify-financial-integrity
├── verify-operational-health
└── publish-deployment-evidence
```

The production job shall use the protected production environment.

Manual dispatch shall not bypass release eligibility or production approval.

Missing deployment credentials shall prevent an attempted production deployment from being reported as successful.

### 18. `cd-rollback.yml`

```text
cd-rollback.yml
├── validate-request
├── resolve-previous-release
├── verify-artifact-availability
├── verify-schema-compatibility
├── verify-rollback-eligibility
├── approve-rollback
├── restore-compatible-deployment
├── verify-rollout
├── verify-financial-integrity
└── publish-rollback-evidence
```

Rollback shall restore compatible software artifacts.

It shall never independently:

* Delete committed transactions.

* Rewrite ledger history.

* Reverse financial postings.

* Restore stale databases over newer committed data.

* Execute destructive schema downgrades without an approved recovery procedure.

### 19. `documentation-import.yml`

```text
documentation-import.yml
├── validate-import-request
├── verify-package-manifest
├── verify-checksums
├── validate-document-paths
├── validate-document-encoding
├── verify-governance-boundaries
├── stage-documentation
├── inspect-diff
├── verify-documentation
├── create-review-branch
└── create-pull-request
```

The existing documentation-only authority shall be preserved.

Importing Markdown documents shall not permit arbitrary source-code changes, workflow modifications or direct updates to protected branches.

Large documentation packages should use an approved artifact-based import mechanism rather than attempting to place an entire archive inside a workflow-dispatch text field.

### 20. `iac-validate.yml`

```text
iac-validate.yml
├── discover-infrastructure
├── validate-kustomize-base
├── validate-kustomize-overlays
├── validate-compose-base
├── validate-compose-variants
├── verify-image-references
├── verify-configuration-references
├── verify-security-policies
├── verify-deployment-compatibility
└── collect-evidence
```

The existing Kustomize and Compose architecture shall remain authoritative.

No competing Helm or Terraform deployment system shall be introduced without an approved architectural decision.

### 21. `observability.yml`

```text
observability.yml
├── discover-monitoring-configurations
├── validate-prometheus
├── validate-prometheus-rules
├── validate-alert-routing
├── validate-otel-collector
├── validate-grafana-dashboards
├── verify-metric-contracts
├── verify-sensitive-data-redaction
└── collect-evidence
```

Syntax parsing shall be supplemented by semantic validation using the relevant monitoring tools.

Missing expected configuration files must not silently produce successful validation.

### 22. `registry-cleanup.yml`

```text
registry-cleanup.yml
├── discover-published-artifacts
├── discover-protected-releases
├── discover-deployed-digests
├── discover-rollback-dependencies
├── resolve-retention-policy
├── plan-cleanup
├── verify-deletion-eligibility
├── approve-destructive-cleanup
├── execute-cleanup
└── verify-cleanup-results
```

Retention shall protect artifacts required by active deployments, supported releases, rollback plans and applicable legal retention policies.

The existing `keep_last` setting may remain a configurable retention preference, but shall not override protected artifact references.

### 23. `release-automation.yml`

```text
release-automation.yml
├── validate-release-tag
├── verify-version-consistency
├── resolve-release-candidate
├── verify-mandatory-gates
├── verify-artifact-manifest
├── verify-signatures
├── generate-release-notes
├── create-draft-release
├── attach-verified-artifacts
├── verify-release-completeness
└── publish-release
```

A Git tag alone shall not constitute proof that a release is ready.

### 24. `repo-management.yml`

```text
repo-management.yml
├── pull-request-validation
├── issue-maintenance
├── work-claim-verification
├── branch-maintenance-planning
├── governance-status
└── repository-health-summary
```

Stale-issue automation shall not automatically close protected security incidents, architectural decisions, active engineering assignments or other explicitly exempt work.

### 25. `security-scan.yml`

```text
security-scan.yml
├── secret-scan
├── dependency-scan
├── cargo-audit
├── codeql
├── generate-sbom
├── workflow-security-scan
├── container-security-scan
├── infrastructure-security-scan
├── evaluate-security-policy
└── publish-security-evidence
```

Existing scanners shall be preserved where appropriate.

Security coverage shall expand according to actual language support and repository requirements. Scanner duplication shall be justified rather than introduced indiscriminately.

### PART VI — REUSABLE WORKFLOW ARCHITECTURE

### 26. Reusable workflow contracts

Reusable workflows shall use `workflow_call` and declare typed inputs, explicit outputs and narrowly scoped secrets.

| Workflow                     | Responsibility                    |
| ---------------------------- | --------------------------------- |
| reusable-plan.yml            | Determine applicable verification |
| reusable-rust.yml            | Shared Rust verification          |
| reusable-go.yml              | Shared Go verification            |
| reusable-flutter.yml         | Shared Flutter verification       |
| reusable-native-build.yml    | Shared native build orchestration |
| reusable-database-test.yml   | Database test environment         |
| reusable-container-build.yml | Container build orchestration     |
| reusable-security-scan.yml   | Shared scanner execution          |
| reusable-artifact-verify.yml | Artifact integrity verification   |
| reusable-deploy.yml          | Deployment orchestration          |
| reusable-health-check.yml    | Deployment health verification    |
| reusable-evidence.yml        | Standardised evidence collection  |

A reusable workflow shall not receive every repository secret by default.

### 27. Dependency flow

### Entry-point workflows

Pull requests, pushes, tags, schedules and manual dispatch

### Reusable workflows

Shared job orchestration

### Composite actions

Shared step sequences

XTASK

Scripts

Native tools

Business logic shall remain in the appropriate authoritative implementation.

### PART VII — SUPPORTING COMPOSITE ACTIONS

### 28. Proposed `.github/actions/` integration

Composite actions are a sibling of the workflow directory, not executable workflows themselves.

```text
.github/actions/
├── README.md
├── ACTIONS-CONTRACT.md
├── setup/
│   ├── rust/
│   │   ├── action.yml
│   │   └── README.md
│   ├── go/
│   │   ├── action.yml
│   │   └── README.md
│   ├── flutter/
│   │   ├── action.yml
│   │   └── README.md
│   ├── java/
│   ├── database/
│   └── container/
├── planning/
│   ├── changed-components/
│   ├── dependency-impact/
│   └── build-matrix/
├── verification/
│   ├── lockfile/
│   ├── contracts/
│   ├── artifacts/
│   ├── signatures/
│   └── evidence/
├── packaging/
│   ├── checksums/
│   ├── manifest/
│   └── sbom/
├── deployment/
│   ├── preflight/
│   ├── rollout/
│   └── health/
└── diagnostics/
    ├── job-summary/
    ├── failure-report/
    └── evidence-upload/
```

Each implemented composite action shall contain its own `action.yml` and documentation.

These actions shall consolidate repeated GitHub-specific steps, not duplicate existing scripts or XTASK functionality.

### PART VIII — CI CONFIGURATION AND POLICIES

### 29. Proposed `.github/ci/` integration

```text
.github/ci/
├── README.md
├── CI-CONTRACT.md
├── configuration/
│   ├── toolchain-references.yml
│   ├── runner-profiles.yml
│   ├── verification-profiles.yml
│   └── evidence-profiles.yml
├── matrices/
│   ├── rust-targets.yml
│   ├── database-providers.yml
│   ├── flutter-platforms.yml
│   └── deployment-targets.yml
├── policies/
│   ├── permissions/
│   │   ├── pull-request.yml
│   │   ├── publication.yml
│   │   └── deployment.yml
│   ├── security/
│   │   ├── action-pinning.yml
│   │   ├── vulnerability-policy.yml
│   │   └── exceptions.yml
│   ├── artifacts/
│   │   ├── retention.yml
│   │   └── integrity.yml
│   └── resources/
│       ├── concurrency.yml
│       └── execution-budgets.yml
├── schemas/
│   ├── verification-plan.schema.json
│   ├── workflow-evidence.schema.json
│   └── release-evidence.schema.json
└── fixtures/
    ├── valid/
    ├── invalid/
    └── failure-scenarios/
```

These files shall contain CI-specific policies or references to existing authoritative configuration.

They shall not become a second registry of crates, services, financial standards or supported currencies.

### PART IX — GOVERNANCE AND CHANGE PLANNING

### 30. `ci-governance.yml`

This workflow shall verify applicable repository governance.

It shall consume the root `AGENTS.md`, accepted architecture decisions, roadmap and applicable component documentation.

Required checks include:

| Check                    | Purpose                                           |
| ------------------------ | ------------------------------------------------- |
| Repository structure     | Prevent unauthorised architecture drift           |
| Component ownership      | Preserve responsibility boundaries                |
| Documentation coverage   | Require appropriate component documentation       |
| Dependency direction     | Prevent prohibited dependency relationships       |
| Roadmap alignment        | Identify unapproved scope expansion               |
| Generated file ownership | Prevent unauthorised generated-file modifications |
| Architectural decisions  | Identify conflicts requiring resolution           |
| Evidence integrity       | Prevent unsupported readiness claims              |

The workflow shall invoke existing repository verification mechanisms where available.

### 31. Change-impact planning

```text
Repository change
    ↓
Resolve base and head commits
    ↓
Discover changed files
    ↓
Resolve affected components
    ↓
Resolve dependent components
    ↓
Determine applicable verification
    ↓
Generate validated execution matrix
    ↓
Execute required checks
```

The change planner shall discover components from authoritative manifests and dependency graphs.

A new Rust crate should automatically participate in applicable workspace verification after being correctly registered.

A new Flutter feature should automatically participate in application analysis and testing.

A new deployment component should automatically participate in applicable infrastructure and image verification after being registered in the authoritative deployment inventory.

### 32. Verification outcomes

Verified

All applicable mandatory checks executed successfully.

Failed

At least one mandatory requirement failed.

Not applicable

Evidence establishes that the check is outside the change scope.

Blocked

A required dependency, environment or approval is unavailable.

Indeterminate

The system cannot establish a reliable verification outcome.

Advisory finding

A non-blocking observation requiring appropriate review.

Mandatory blocked or indeterminate checks shall prevent release promotion.

### PART X — FINANCIAL CONFORMANCE

### 33. `ci-financial-conformance.yml`

This workflow shall coordinate existing authoritative financial verification.

It shall not implement financial calculations inside YAML, shell scripts or composite actions.

| Verification area        | Required evidence                                                         |
| ------------------------ | ------------------------------------------------------------------------- |
| Atomicity                | No partial financial commitment                                           |
| Consistency              | Financial invariants preserved                                            |
| Isolation                | Concurrent operations correctly isolated                                  |
| Durability               | Committed records survive supported failures                              |
| Immutability             | Historical records cannot be silently rewritten                           |
| Determinism              | Equivalent authoritative inputs produce equivalent results where required |
| Idempotency              | Duplicate submissions do not duplicate financial commitment               |
| Traceability             | Financial operations retain appropriate evidence                          |
| Recoverability           | Interrupted operations can be resolved                                    |
| Independent verification | Financial integrity can be independently examined                         |

### 34. Financial domain verification matrix

| Domain                   | Applicable verification                                |
| ------------------------ | ------------------------------------------------------ |
| Accounting               | Journal, balances, statements and continuous reporting |
| Assets                   | Asset lifecycle and valuation                          |
| Liabilities              | Obligations and settlement                             |
| Equity                   | Capital and ownership                                  |
| Treasury                 | Cash and liquidity                                     |
| Investment               | Instruments and valuations                             |
| Insurance                | Policies, claims and reserves                          |
| Pensions                 | Contributions and obligations                          |
| Actuarial                | Numerical and model conformance                        |
| Payroll                  | Authoritative payroll calculations                     |
| Taxation                 | Jurisdiction-specific rules                            |
| Costing                  | Allocation and cost calculations                       |
| Budgeting                | Budgets and variance                                   |
| Audit                    | Evidence and traceability                              |
| Consolidation            | Reporting and elimination                              |
| Other registered domains | Applicable authoritative tests                         |

This is a target verification matrix, not a claim that all listed domain implementations currently exist or pass.

### 35. Continuous accounting verification

Submit synthetic financial transaction

Verify authoritative validation

Verify ledger commitment

Verify accounting projections

Query applicable financial statements

Verify report freshness and consistency

Collect reproducible evidence

The end-to-end workflow shall verify that applicable financial statements can be queried without unnecessary period closure.

The workflow shall test existing authoritative accounting and reporting behaviour rather than calculate an independent set of financial statements.

### PART XI — DATABASE CONFORMANCE

### 36. `ci-database-conformance.yml`

The existing PostgreSQL integration service shall be preserved and expanded into provider-aware verification.

| Provider             | Verification requirement                                      |
| -------------------- | ------------------------------------------------------------- |
| SQLite               | Local persistence, transactions and recovery                  |
| PostgreSQL           | Concurrent transactions, isolation and deployment persistence |
| Additional providers | Applicable authoritative adapter conformance                  |

The workflow shall discover supported providers from actual database adapter manifests.

Required test categories include transaction isolation, concurrent writes, crash recovery, schema migration, storage exhaustion, backup restoration, exact monetary persistence and cross-provider consistency.

### 37. Database test environment

```text
Resolve supported database provider
    ↓
Provision isolated test instance
    ↓
Apply authoritative migrations
    ↓
Load synthetic fixtures
    ↓
Execute adapter conformance tests
    ↓
Execute applicable financial tests
    ↓
Collect evidence
    ↓
Destroy isolated test environment
```

Production financial databases shall never be used as routine CI test environments.

### PART XII — RUNTIME, CONCURRENCY AND DISTRIBUTED VERIFICATION

### 38. `ci-runtime-conformance.yml`

This workflow shall exercise applicable runtime guarantees.

| Area                  | Verification                               |
| --------------------- | ------------------------------------------ |
| Execution             | Correct operation dispatch                 |
| Concurrency           | Safe simultaneous operations               |
| Cancellation          | Correct cancellation semantics             |
| Resource management   | Controlled resource usage                  |
| Isolation             | Independent Book and organisation contexts |
| Scheduling            | Applicable runtime scheduling behaviour    |
| Recovery              | Interrupted operation resolution           |
| Distributed execution | Authoritative coordination                 |
| Backpressure          | Controlled workload admission              |
| Shutdown              | Safe lifecycle behaviour                   |

### 39. `ci-resilience.yml`

Required failure scenarios shall include:

* Process termination during financial submission.

* Database connection interruption.

* Network partition.

* Storage exhaustion.

* Worker failure.

* Synchronisation interruption.

* Gateway failure.

* Partial deployment failure.

* Unavailable optional services.

* Organisation-specific infrastructure failure.

* Power-loss simulation where the environment supports meaningful testing.

The workflow shall invoke existing fault-injection and resilience tests.

It shall not create competing runtime recovery mechanisms.

### 40. `ci-offline-conformance.yml`

Offline verification shall establish applicable behaviour for authorised local startup, transaction recording, report access, authentication recovery, local storage and subsequent synchronisation.

Internet availability shall not be assumed for ordinary supported offline financial operations.

### 41. `ci-synchronisation.yml`

This workflow shall exercise authoritative synchronisation tests covering duplicate delivery, delayed delivery, interrupted replication, replay, conflict handling, sequence gaps and applicable distributed reconciliation.

Last-write-wins behaviour shall not be used as an independent mechanism for resolving authoritative ledger conflicts.

### PART XIII — CONTRACTS AND INTEROPERABILITY

### 42. `ci-contracts.yml`

The workflow shall verify the existing authoritative contracts directory and generation mechanisms.

Required verification includes:

| Area                   | Requirement                                   |
| ---------------------- | --------------------------------------------- |
| API coverage           | Applicable services represented               |
| Request compatibility  | Consumers accept supported contracts          |
| Response compatibility | Producers preserve supported representations  |
| Monetary serialization | Exact values preserved                        |
| Error contracts        | Consistent authoritative error representation |
| Pagination             | Supported cursor and snapshot semantics       |
| Events                 | Producer and consumer compatibility           |
| Versioning             | Breaking changes detected                     |
| Generated files        | Generation reproducible                       |

### 43. `ci-catalogue.yml`

The workflow shall verify service registration and catalogue consistency using the existing authoritative catalogue and XTASK mechanisms.

It shall not maintain a second independent service catalogue.

### 44. `ci-interoperability.yml`

```text
ci-interoperability.yml
├── verify-wire-contracts
├── verify-native-abi
├── verify-dart-consumers
├── verify-go-consumers
├── verify-rust-consumers
├── verify-wasm-interface
├── verify-serialization-roundtrips
└── collect-evidence
```

The native ABI and WebAssembly jobs shall be activated only against verified applicable interfaces.

### PART XIV — CROSS-PLATFORM BUILD ARCHITECTURE

### 45. Flutter platform build workflows

The current Android debug APK build is a useful foundation, but Vimbai's six-platform application architecture requires wider verification.

| Workflow          | Target  | Proposed build verification                     |
| ----------------- | ------- | ----------------------------------------------- |
| build-android.yml | Android | APK and AAB                                     |
| build-ios.yml     | iOS     | Simulator build and signed distribution archive |
| build-windows.yml | Windows | Windows executable and package                  |
| build-macos.yml   | macOS   | Application bundle and supported distribution   |
| build-linux.yml   | Linux   | Linux executable and supported packages         |
| build-web.yml     | Web     | Browser application bundle                      |

The exact packaging formats and target architectures shall follow the existing platform design documents.

### 46. Proposed platform matrix

| Platform | Primary build environment       | Architecture candidates                        |
| -------- | ------------------------------- | ---------------------------------------------- |
| Android  | Linux                           | ARM64, ARMv7 where supported, emulator targets |
| iOS      | macOS                           | ARM64 and supported simulator targets          |
| Windows  | Windows                         | x86-64, ARM64 where supported                  |
| macOS    | macOS                           | Apple Silicon, Intel where supported           |
| Linux    | Linux                           | x86-64, ARM64                                  |
| Web      | Compatible Flutter build runner | Browser-supported JavaScript or WebAssembly    |

Platform support shall be established through successful builds and compatibility evidence, not merely by including an architecture in a matrix.

### 47. Shared platform build lifecycle

```text
Resolve platform toolchain
    ↓
Verify dependency locks
    ↓
Resolve authoritative native artifacts
    ↓
Verify native artifact compatibility
    ↓
Build Flutter application
    ↓
Execute applicable platform tests
    ↓
Verify application metadata
    ↓
Package application
    ↓
Sign where required
    ↓
Generate release evidence
```

The platform workflows shall reuse the shared Flutter verification foundation.

### PART XV — SECURITY ARCHITECTURE

### 48. Workflow trust boundaries

### Untrusted contributions

Forks, pull requests and externally supplied inputs

### Isolated read-only verification

No production credentials or signing keys

### Protected merge and release boundary

### Trusted artifact construction

Restricted publication and attestation permissions

### Protected deployment environment

Approval, scoped credentials and verified artifacts

Untrusted pull-request code must never execute in an environment containing production credentials.

### 49. Workflow permissions

| Workflow category           | Required permission model         |
| --------------------------- | --------------------------------- |
| PR verification             | Read-only by default              |
| Rust testing                | Repository read                   |
| Flutter testing             | Repository read                   |
| Documentation validation    | Repository read                   |
| Documentation import        | Scoped branch and PR creation     |
| Security result publication | Applicable security-event write   |
| Container publication       | Package write                     |
| Release publication         | Release-related contents write    |
| Provenance                  | Scoped attestation permissions    |
| Deployment                  | Protected environment credentials |
| Registry cleanup            | Scoped package deletion authority |
| Repository maintenance      | Explicit issue or PR permissions  |

Global write permissions shall not be used where job-specific permissions are sufficient.

### 50. Third-party action security

Every external action shall:

* Use a verified full commit SHA.

* Have documented ownership and purpose.

* Be reviewed before dependency updates.

* Receive only necessary permissions.

* Avoid unnecessary access to credentials.

* Be evaluated for transitive dependency risks.

Pinning an action does not automatically pin every tool, package or container downloaded by that action.

Toolchain and runtime dependencies require their own integrity controls.

### 51. Shell and input security

Workflow inputs shall be passed through validated environment variables or structured input mechanisms.

Direct interpolation of untrusted PR titles, branch names, service names, version strings or other externally supplied data into executable shell source shall be prohibited.

Input validation shall reject unsupported identifiers and ambiguous paths.

Privileged workflows shall avoid checking out or executing untrusted pull-request code.

### 52. Secret management

Secrets shall remain outside repository source, generated manifests, logs, caches and uploaded artifacts.

Where supported, short-lived workload identity credentials shall be preferred over permanent credentials.

The production Kubernetes credential shall be scoped to the approved deployment target and required operations.

### 53. Security gate architecture

| Gate                         | PR               | Release          |
| ---------------------------- | ---------------- | ---------------- |
| Workflow security validation | Mandatory        | Mandatory        |
| Secret scanning              | Mandatory policy | Mandatory policy |
| Dependency vulnerabilities   | Policy-based     | Mandatory policy |
| Container vulnerabilities    | Applicable       | Mandatory        |
| Infrastructure security      | Applicable       | Mandatory        |
| Licence verification         | Applicable       | Mandatory        |
| Artifact integrity           | Applicable       | Mandatory        |
| Signature verification       | Applicable       | Mandatory        |
| Provenance verification      | Applicable       | Mandatory        |

Security exceptions shall be documented, scoped, approved, time-limited where applicable and independently reviewable.

### PART XVI — SOFTWARE SUPPLY CHAIN

### 54. Dependency integrity

The workflows shall verify applicable dependency declarations and lockfiles.

| Ecosystem       | Verification                           |
| --------------- | -------------------------------------- |
| Rust            | Cargo.lock and locked Cargo operations |
| Go              | go.mod, go.sum and module integrity    |
| Flutter         | pubspec.yaml, pubspec.lock             |
| Gradle          | Wrapper and dependency verification    |
| Apple platforms | Applicable Swift package resolution    |
| Containers      | Base image digest and provenance       |
| GitHub Actions  | Full commit SHA references             |

### 55. Artifact provenance

Each release artifact shall be associated with:

```text
Source commit
├── Source repository
├── Source tree identity
├── Release version
├── Toolchain versions
├── Dependency lock identities
├── Build configuration
├── Build environment identity
├── Workflow run reference
├── Artifact SHA-256
├── SBOM reference
├── Signature reference
└── Verification evidence
```

A SHA-256 checksum verifies integrity relative to a known digest. It does not independently establish the trustworthiness of the artifact's producer.

Signatures and provenance shall establish the additional authenticity and origin requirements.

### PART XVII — RELEASE ENGINEERING

### 56. Build-once promotion architecture

### Approved source commit

### Build immutable artifacts

Containers, binaries and application packages

### Verify, sign and attest

### Release candidate

Immutable artifact manifest

### Staging

Test the candidate artifacts

### Production

Promote the same verified artifact identities

Environment-specific configuration may differ, but the promoted artifact identity shall remain unchanged.

Platform-specific signing or store processing that changes an artifact shall produce a separately identified and verified distribution artifact.

### 57. Release workflow responsibilities

| Workflow                 | Responsibility                                  |
| ------------------------ | ----------------------------------------------- |
| release-candidate.yml    | Construct candidate release                     |
| release-verify.yml       | Evaluate mandatory release evidence             |
| release-sign.yml         | Sign applicable artifacts                       |
| release-provenance.yml   | Generate and verify attestations                |
| release-automation.yml   | Publish verified release                        |
| release-distribution.yml | Distribute approved platform packages           |
| release-self-hosted.yml  | Construct independently deployable distribution |

### 58. Proposed release package structure

Where a consolidated ZIP is required, the distribution workflow shall produce one consistent release package.

```text
Vimbai-<version>/
├── README.md
├── RELEASE-NOTES.md
├── VERSION
├── release-manifest.json
├── SHA256SUMS
├── signatures/
├── provenance/
├── sbom/
│   ├── rust/
│   ├── gateway/
│   ├── containers/
│   └── applications/
├── artifacts/
│   ├── server/
│   ├── local-runtime/
│   ├── sync/
│   ├── worker/
│   └── applications/
│       ├── android/
│       ├── ios/
│       ├── windows/
│       ├── macos/
│       ├── linux/
│       └── web/
├── deployment/
│   ├── compose/
│   └── kubernetes/
├── compatibility/
├── verification/
└── licences/
```

The archive shall include only applicable, verified and distributable artifacts.

Its external checksum and signature shall be published separately to avoid self-referential archive hashing.

### PART XVIII — DEPLOYMENT ARCHITECTURE

### 59. Deployment environments

| Environment       | Purpose                                     |
| ----------------- | ------------------------------------------- |
| Development       | Engineering integration                     |
| Preview           | Isolated change verification                |
| Testing           | Automated integration testing               |
| Staging           | Release candidate validation                |
| Canary            | Controlled initial production exposure      |
| Production        | Approved operational deployment             |
| Self-hosted       | Independently controlled infrastructure     |
| Disaster recovery | Recovery exercises and approved restoration |

The actual environment inventory shall remain configurable.

### 60. Deployment preflight

Before an applicable deployment, the workflow shall verify:

| Requirement          | Evidence                                       |
| -------------------- | ---------------------------------------------- |
| Artifact identity    | Verified release manifest                      |
| Environment identity | Intended cluster and namespace                 |
| Deployment authority | Approved credentials                           |
| Compatibility        | Supported infrastructure and database versions |
| Migration safety     | Authoritative migration preflight              |
| Recovery readiness   | Applicable recovery plan                       |
| Capacity             | Required deployment resources                  |
| Security             | Applicable policy compliance                   |
| Approval             | Required environment approval                  |
| Existing state       | Current deployed release identity              |

### 61. Deployment health verification

A successful Kubernetes rollout alone is insufficient.

The deployment workflow shall also verify applicable service readiness, expected image digests, API availability, database connectivity, synchronisation health, worker health and synthetic financial operation conformance.

Synthetic financial checks must use isolated test contexts, not ordinary production Books.

### PART XIX — MIGRATIONS AND RECOVERY

### 62. `ci-migrations.yml`

```text
ci-migrations.yml
├── discover-migrations
├── verify-migration-order
├── verify-fresh-install
├── verify-supported-upgrade-paths
├── verify-data-preservation
├── verify-financial-integrity
├── verify-interrupted-migration
├── verify-compatibility
└── collect-evidence
```

Database migration implementations remain in their authoritative storage and infrastructure components.

### 63. Software rollback decision model

Deployment failure detected

Verify previous software and current data compatibility

Compatible

Restore approved previous artifacts

Incompatible

Stop and invoke approved recovery procedure

Software rollback shall not be confused with financial rollback.

### 64. Disaster recovery verification

`cd-disaster-recovery-test.yml` shall exercise approved recovery procedures in isolated environments.

Applicable scenarios include restoration from verified backups, infrastructure reconstruction, replacement of failed nodes, recovery of interrupted synchronisation and independent financial integrity verification.

A successful backup creation is not sufficient evidence of recoverability. Restoration must also be tested.

### PART XX — RUNNERS AND EXECUTION ENVIRONMENTS

### 65. Runner architecture

```text
Runner profiles
├── GitHub-hosted
│   ├── Linux
│   ├── Windows
│   └── macOS
├── Self-hosted
│   ├── Isolated verification
│   ├── High-capacity builds
│   ├── Native architecture builds
│   └── Protected deployment
└── Specialised
    ├── Performance benchmarking
    ├── Mobile device testing
    ├── Distributed integration
    └── Recovery testing
```

These are proposed runner profiles, not verified currently registered runners.

### 66. Runner security

Self-hosted runners shall be isolated according to workload trust.

Persistent runners shall not expose credentials, cached private data or previous workspace contents to unrelated jobs.

Untrusted PR workloads should use disposable or equivalently isolated environments.

Protected deployment runners shall not execute arbitrary contributor code.

### 67. Resource adaptation

The workflow architecture shall support configurable execution profiles.

| Profile       | Intended workload                      |
| ------------- | -------------------------------------- |
| Essential     | Fast mandatory checks                  |
| Standard      | Applicable component verification      |
| Comprehensive | Full workspace and integration testing |
| Extended      | Compatibility and resilience           |
| Release       | Complete applicable release evidence   |
| Specialised   | Benchmarks and recovery exercises      |

Resource constraints may influence scheduling and parallelism, but shall not waive mandatory financial or security requirements.

### PART XXI — CONCURRENCY AND SCALABILITY

### 68. Workflow concurrency policy

| Workload                    | Required behaviour                         |
| --------------------------- | ------------------------------------------ |
| Superseded PR verification  | Cancel where safe                          |
| Independent component tests | Execute concurrently                       |
| Release publication         | Serialize per release identity             |
| Staging deployment          | Serialize per target                       |
| Production deployment       | Serialize per target                       |
| Rollback                    | Coordinate with active deployment          |
| Database migration          | Prevent conflicting execution              |
| Registry cleanup            | Coordinate with publication and deployment |
| Benchmarking                | Isolate conflicting workloads              |

Production deployment shall not be interrupted automatically merely because a newer commit arrives.

GitHub concurrency controls shall be supplemented by authoritative deployment coordination where multiple systems can deploy to the same environment.

### 69. Dynamic verification matrices

The system shall not hardcode a universal maximum number of crates, services, Books, organisations or supported deployment environments.

GitHub Actions itself imposes execution, matrix, storage and scheduling limits. Vimbai shall accommodate those limits through validated batching, reusable workflows and external or self-hosted verification where appropriate.

Platform constraints must not become financial architecture constraints.

### PART XXII — PERFORMANCE VERIFICATION

### 70. `ci-performance.yml`

Performance workflows shall execute existing component benchmarks and collect comparable evidence.

| Area                  | Measurement                         |
| --------------------- | ----------------------------------- |
| Ledger                | Transaction throughput and latency  |
| Database              | Query and transaction performance   |
| Accounting            | Projection and statement generation |
| Runtime               | Scheduling and concurrency          |
| Synchronisation       | Replication throughput and latency  |
| Gateway               | Request handling                    |
| Flutter               | Startup, responsiveness and memory  |
| Multimodal            | Capture and processing throughput   |
| Distributed execution | Scaling and failure recovery        |

Performance thresholds shall be derived from approved workload profiles and measured baselines.

No fabricated throughput or scalability target shall be presented as a measured result.

### PART XXIII — EVIDENCE AND AUDITABILITY

### 71. Workflow evidence contract

Every applicable verification run shall produce structured evidence.

Example proposed representation:

```json
{
  "schema_version": "1",
  "source_commit": "<git-commit>",
  "workflow": "ci-financial-conformance",
  "run_reference": "<workflow-run>",
  "verification_profile": "release",
  "component": "ledger",
  "result": "verified",
  "checks": [],
  "artifact_references": [],
  "environment_reference": "<test-environment>",
  "started_at": "<timestamp>",
  "completed_at": "<timestamp>"
}
```

This is an illustrative schema, not an existing repository contract.

### 72. Evidence categories

```text
Workflow evidence
├── Governance
├── Build
├── Static analysis
├── Unit tests
├── Integration tests
├── Financial conformance
├── Database conformance
├── Security
├── Privacy
├── Compatibility
├── Accessibility
├── Performance
├── Artifact integrity
├── Deployment
└── Recovery
```

Evidence shall be associated with the exact source commit and artifact identity.

A rerun shall not silently replace previous failed evidence.

### PART XXIV — MAINTENANCE AUTOMATION

### 73. Maintenance workflow responsibilities

| Workflow                     | Responsibility                                   |
| ---------------------------- | ------------------------------------------------ |
| maintenance-dependencies.yml | Propose reviewed dependency updates              |
| maintenance-artifacts.yml    | Manage applicable artifact retention             |
| maintenance-caches.yml       | Manage build cache lifecycle                     |
| maintenance-runners.yml      | Verify runner health and configuration           |
| maintenance-workflows.yml    | Detect obsolete and invalid workflow definitions |
| registry-cleanup.yml         | Safely remove eligible registry artifacts        |
| repo-management.yml          | Repository administrative maintenance            |

Automated maintenance shall not directly bypass protected branches or alter authoritative financial behaviour.

Dependency updates shall pass applicable verification before merging.

### PART XXV — SELF-HOSTING AND TECHNOLOGICAL INDEPENDENCE

### 74. GitHub independence

Vimbai shall not require GitHub Actions to perform ordinary financial operations or run independently controlled deployments.

The workflows shall orchestrate reusable engineering commands that can also execute outside GitHub.

GitHub Actions

Independent CI

Local development

### Shared engineering commands

XTASK, Cargo, Flutter, Go, scripts and infrastructure tooling

### Verified Vimbai artifacts

Self-hosted distributions shall include sufficient manifests, compatibility information and integrity evidence to support independent verification.

### PART XXVI — WORKFLOW DOCUMENTATION

### 75. Expanded nested documentation structure

```text
.github/workflows/docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── responsibility_boundaries.md
│   ├── dependency_graph.md
│   ├── reusable_workflows.md
│   └── execution_model.md
├── workflows/
│   ├── continuous_integration/
│   │   ├── rust.md
│   │   ├── go.md
│   │   ├── flutter.md
│   │   └── infrastructure.md
│   ├── financial_verification/
│   │   ├── ledger.md
│   │   ├── accounting.md
│   │   ├── databases.md
│   │   └── synchronisation.md
│   ├── builds/
│   │   ├── native.md
│   │   ├── containers.md
│   │   └── applications.md
│   └── maintenance/
│       ├── dependencies.md
│       ├── registry.md
│       └── repository.md
├── security/
│   ├── trust_boundaries.md
│   ├── permissions.md
│   ├── secrets.md
│   ├── action_pinning.md
│   ├── supply_chain.md
│   └── vulnerability_policy.md
├── verification/
│   ├── mandatory_gates.md
│   ├── evidence_contract.md
│   ├── skipped_tests.md
│   └── readiness_assessment.md
├── runners/
│   ├── hosted.md
│   ├── self_hosted.md
│   ├── isolation.md
│   └── resource_profiles.md
├── releases/
│   ├── candidate.md
│   ├── signing.md
│   ├── provenance.md
│   ├── distribution.md
│   └── retention.md
├── deployment/
│   ├── staging.md
│   ├── production.md
│   ├── canary.md
│   └── self_hosted.md
├── recovery/
│   ├── rollback.md
│   ├── migration_failure.md
│   ├── interrupted_deployment.md
│   └── disaster_recovery.md
├── maintenance/
│   ├── adding_workflows.md
│   ├── adding_crates.md
│   ├── adding_platforms.md
│   └── updating_actions.md
└── troubleshooting/
    ├── workflow_startup_failure.md
    ├── required_check_pending.md
    ├── build_failure.md
    ├── missing_evidence.md
    └── deployment_failure.md
```

Canonical repository-wide architecture and decisions shall remain in the established `docs/` hierarchy.

These nested documents shall provide workflow-specific implementation guidance and references.

### PART XXVII — MANDATORY ARCHITECTURAL INVARIANTS

### 76. Governance and correctness

| ID      | Requirement                                      |
| ------- | ------------------------------------------------ |
| WFL-001 | Preserve root repository governance              |
| WFL-002 | Preserve accepted architectural decisions        |
| WFL-003 | Identify the inspected source commit             |
| WFL-004 | Never duplicate financial domain implementations |
| WFL-005 | Never duplicate Ledger Core                      |
| WFL-006 | Reuse authoritative XTASK verification           |
| WFL-007 | Preserve existing useful workflows               |
| WFL-008 | Preserve required checks during migration        |
| WFL-009 | Never report skipped mandatory tests as passed   |
| WFL-010 | Never fabricate verification evidence            |
| WFL-011 | Require applicable financial conformance         |
| WFL-012 | Require exact monetary conformance               |
| WFL-013 | Require applicable database conformance          |
| WFL-014 | Require dependency-aware verification            |
| WFL-015 | Reject invalid workflow dependency graphs        |

### 77. Security

| ID      | Requirement                                     |
| ------- | ----------------------------------------------- |
| WFL-016 | Apply least privilege                           |
| WFL-017 | Pin third-party actions to full commit SHAs     |
| WFL-018 | Protect production credentials                  |
| WFL-019 | Protect signing keys                            |
| WFL-020 | Isolate untrusted PR execution                  |
| WFL-021 | Validate external workflow inputs               |
| WFL-022 | Prevent shell injection                         |
| WFL-023 | Protect caches from cross-trust contamination   |
| WFL-024 | Verify artifact integrity                       |
| WFL-025 | Verify artifact authenticity                    |
| WFL-026 | Generate applicable SBOMs                       |
| WFL-027 | Verify release provenance                       |
| WFL-028 | Require approved security exceptions            |
| WFL-029 | Prevent sensitive diagnostic disclosure         |
| WFL-030 | Never grant unnecessary repository write access |

### 78. Release and deployment

| ID      | Requirement                                              |
| ------- | -------------------------------------------------------- |
| WFL-031 | Build immutable release artifacts                        |
| WFL-032 | Promote verified artifact identities                     |
| WFL-033 | Require staging evidence                                 |
| WFL-034 | Require applicable production approval                   |
| WFL-035 | Deploy by immutable digest                               |
| WFL-036 | Verify intended deployment target                        |
| WFL-037 | Verify rollout completion                                |
| WFL-038 | Verify actual deployed artifact identity                 |
| WFL-039 | Verify migration compatibility                           |
| WFL-040 | Protect rollback artifacts                               |
| WFL-041 | Never independently rewrite financial history            |
| WFL-042 | Prevent conflicting deployments                          |
| WFL-043 | Record deployment evidence                               |
| WFL-044 | Require compatible recovery procedures                   |
| WFL-045 | Never report skipped deployment as successful deployment |

### 79. Scalability and maintainability

| ID      | Requirement                                         |
| ------- | --------------------------------------------------- |
| WFL-046 | Discover applicable components dynamically          |
| WFL-047 | Avoid duplicated service inventories                |
| WFL-048 | Reuse shared workflow logic                         |
| WFL-049 | Keep executable workflows at supported paths        |
| WFL-050 | Support configurable execution profiles             |
| WFL-051 | Support resource-aware scheduling                   |
| WFL-052 | Support independent component verification          |
| WFL-053 | Support cross-platform builds                       |
| WFL-054 | Support independent CI execution                    |
| WFL-055 | Preserve self-hosting                               |
| WFL-056 | Document authored workflow components               |
| WFL-057 | Avoid placeholder workflows                         |
| WFL-058 | Preserve reproducible dependency resolution         |
| WFL-059 | Verify recovery from interrupted automation         |
| WFL-060 | Require formal evidence for readiness certification |

### PART XXVIII — IMPLEMENTATION ROADMAP

### 80. Ordered implementation programme

| Stage | Required work                                   |
| ----- | ----------------------------------------------- |
| 1     | Complete governance and repository discovery    |
| 2     | Inspect actual GitHub rulesets and environments |
| 3     | Inspect recent workflow execution evidence      |
| 4     | Reconcile workflow README                       |
| 5     | Correct production credential handling          |
| 6     | Correct production image inventory              |
| 7     | Correct staging image inventory                 |
| 8     | Correct rollback coverage                       |
| 9     | Validate manual workflow inputs                 |
| 10    | Establish shared container build authority      |
| 11    | Establish immutable release manifests           |
| 12    | Replace mutable deployment image references     |
| 13    | Reconcile existing deployment script            |
| 14    | Establish protected production approval         |
| 15    | Correct PR change detection                     |
| 16    | Correct dependency impact detection             |
| 17    | Preserve required-check compatibility           |
| 18    | Establish mandatory result aggregation          |
| 19    | Enforce applicable dependency locks             |
| 20    | Establish toolchain integrity                   |
| 21    | Expand XTASK workflow verification              |
| 22    | Establish reusable workflows                    |
| 23    | Establish applicable composite actions          |
| 24    | Establish financial conformance orchestration   |
| 25    | Establish database conformance orchestration    |
| 26    | Establish runtime verification                  |
| 27    | Establish offline verification                  |
| 28    | Establish synchronisation verification          |
| 29    | Establish resilience verification               |
| 30    | Establish contract verification                 |
| 31    | Establish catalogue verification                |
| 32    | Establish migration verification                |
| 33    | Expand Flutter platform builds                  |
| 34    | Establish native artifact compatibility         |
| 35    | Establish PR security gates                     |
| 36    | Establish release security gates                |
| 37    | Establish artifact-specific SBOMs               |
| 38    | Establish signing and provenance                |
| 39    | Establish release candidate promotion           |
| 40    | Establish staging integration verification      |
| 41    | Establish production deployment verification    |
| 42    | Establish safe rollback orchestration           |
| 43    | Establish recovery exercises                    |
| 44    | Harden documentation import                     |
| 45    | Harden registry cleanup                         |
| 46    | Establish runner isolation                      |
| 47    | Establish workflow concurrency policy           |
| 48    | Establish resource profiles                     |
| 49    | Establish performance verification              |
| 50    | Establish structured evidence                   |
| 51    | Establish independent build execution           |
| 52    | Establish self-hosted distribution              |
| 53    | Complete workflow documentation                 |
| 54    | Complete independent verification               |
| 55    | Assess formal D4 readiness                      |

### PART XXIX — D4 READINESS

### 81. Proposed verification checklist

Proposed workflow readiness assessment

### 0 / 40

### 0%

Repository governance reconciled

Actual GitHub rulesets inspected

Deployment environments inspected

Existing workflow execution evidence reviewed

Workflow documentation reconciled

Production credential handling corrected

Container build duplication eliminated

Deployment image inventory reconciled

Immutable artifact deployment verified

Rollback coverage verified

Required checks preserved

PR change detection verified

Dependency impact planning verified

Safe Rust verification preserved

Locked dependency builds verified

Financial conformance verified

Database conformance verified

Runtime conformance verified

Offline verification established

Synchronisation verification established

Contract compatibility verified

Migration verification established

Six-platform build coverage verified

PR security gates established

Release security gates established

Runner isolation verified

Artifact-specific SBOMs verified

Signing and provenance verified

Staging verification established

Production approval verified

Deployment identity verification established

Recovery procedures tested

Documentation import hardened

Registry retention protections verified

Independent build execution verified

Self-hosted distribution verified

Structured evidence established

Per-workflow documentation completed

Independent verification completed

Formal repository D4 criteria satisfied

Reset checklist

This is a proposed verification instrument, not a measured readiness score or formal D4 certification.

### PART XXX — IMMEDIATE PRIORITIES

### 82. Critical corrections before architectural expansion

1

Production credential handling

Correct the missing credential assignment and enforce protected deployment approval.

2

Container publication consistency

Make all deployment workflows consume the same verified four-image build architecture.

3

Immutable deployments

Replace deployment reliance on mutable latest tags with verified release digests.

4

Rollback correctness

Restore the intended compatible release rather than defaulting to only the gateway.

5

Mandatory verification

Prevent skipped tests, missing prerequisites and incomplete builds from appearing successful.

6

Supply-chain security

Establish locked dependencies, artifact signatures, provenance and appropriate security gates.

These corrections should precede the creation of numerous additional workflows.

Expanding an inconsistent release pipeline without correcting its foundations would increase complexity without establishing stronger guarantees.

### PART XXXI — INSPECTION STATUS AND LIMITATIONS

### 83. Actual repository verification status

| Item                                   | Status                                |
| -------------------------------------- | ------------------------------------- |
| Repository access                      | Successful                            |
| Pinned source commit                   | Recorded, 38 commits behind main      |
| Complete target directory inventory    | Retrieved                             |
| Existing workflow README               | Inspected                             |
| Existing thirteen workflow definitions | Retrieved and inspected               |
| Existing deployment script             | Fully read                            |
| Root AGENTS.md                         | Opening governance sections inspected |
| Complete root governance document      | Further inspection required           |
| Actual GitHub rulesets                 | Inspected 2026-12-13: one active branch ruleset, "main keeps its gates" |
| Actual environment protection settings | Inspected 2026-12-13: production only, no staging |
| Existing XTASK implementation          | Further inspection required           |
| Complete infrastructure reconciliation | Pending                               |
| Recent workflow execution logs         | Not inspected                         |
| Workflow syntax execution              | Not performed                         |
| Production deployment                  | Not performed                         |
| Repository modifications               | None                                  |
| Formal D4 certification                | Not established                       |

### 84. Decisions and limitations

The proposed reusable workflow architecture, composite action hierarchy, immutable artifact promotion, structured evidence contracts and additional verification workflows are design recommendations.

They are not claims that these components already exist.

The root governance document requires broader repository discovery, including applicable architecture decisions, roadmap, open pull requests, branches and work claims. That discovery has not been completed in this inspection.

Consequently, this document is a repository-grounded architectural proposal. Its governance reconciliation is now recorded in section 0, and the four reconciliations listed there are what stand between it and implementation.

The proposed workflow names and supporting directory structures may also need adjustment to reuse existing repository tooling that was outside the inspected directory.

### PART XXXII — PERMANENT ARCHITECTURAL PRINCIPLE

### 85. Final system responsibility

### Repository governance

Engineering constitution and accepted architecture

### GitHub Workflows

Orchestration, verification and controlled delivery

XTASK and scripts

Application builds

Security verification

Infrastructure deployment

### Verified Vimbai implementation

Authoritative financial domains, runtime, security and storage

### Ledger Core

Protected authoritative financial truth

The purpose of `.github/workflows/` is not to implement Vimbai. Its purpose is to ensure that Vimbai is correctly built, tested, verified, released, deployed and recovered.

Adding another crate, financial domain, application, Book type, database provider or supported platform should require registering its applicable verification requirements—not rewriting the entire CI/CD architecture.

One repository. One engineering constitution. Reusable verification. Immutable releases. Secure deployment. Independently verifiable evidence. No duplication of financial authority.


## Implementation upgrade

CI evidence keys every lane by exact candidate commit, changeset basis, runner/job and artifact where the lane builds one. The empty Go matrix skipped by ci-main.yml cannot certify a Go result. Flutter unit-test success is separate from the debug APK build and cannot qualify absent deliverable evidence. Hosted proof must not be inferred from static companion checks or prior candidate runs.

## Proposed acceptance (NotRun)

On one synthetic candidate, emit an empty Go matrix and an executed passing Flutter test step with no successful APK build. Record Go as NotRun, Flutter tests as Pass and APK build as unqualified; do not promote the artifact. A successful APK from an earlier candidate must not change the exact current result.

---

## Reconciled verification requirements

> Merged unchanged from the former `docs/trust-ci/` companion. These requirements add to those above and do not change an active workflow.

## Workflow design upgrade companion

The [governing repository design](WORKFLOWS-DESIGN.md) is preserved at its existing path. This companion contains the proposed implementation requirements and verification additions. The active workflows are not changed.


### TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 100 reconciliation.** Separate executed Postgres scale tests from absent-environment skips, and preserve exact arithmetic and concurrency scope. See [xtask companion coverage](../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

**Batch 095 reconciliation.** Treat xtask static coverage, workflow syntax and actual artifact-specific execution as separately evidenced. See [xtask companion coverage](../../review/BATCH-095-XTASK-COVERAGE.md).

**Batch 087 implementation handoff reconciliation.** Qualify immutable client and server artifacts on exact executed storage and restart evidence. See [operation contracts](../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Check canonical cross-client framing separately from real adapter and durable ledger tests. See [operation contracts](../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** Label mock tests separately and require exact Android candidate cold-restart witness. See [operation contracts](../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 077 implementation handoff reconciliation.** Require source-and-artifact-bound receipts per mandatory gate; an aggregate success or skipped backend case cannot qualify the release. See [operation contracts](../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Release qualification requires exact prior and later cut outputs and zero external fund/contest side effects independently verified. Nonexecuted or missing owner checks do not pass. See [operation contracts](../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Require independent exact gross/net, fees, bank coverage and zero provider mutation witnesses under same build/profile. No skip or missing source qualifies release. See [operation contracts](../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Qualify same-build prepayment/credit/cash distinctions, exact residual and source consumption plus external negative witnesses. No skip or absent storage can pass release criteria. See [operation contracts](../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Qualify independent reservation, issue, cancellation and no-money/no-contact under the same build. Skipped required checks do not qualify release. See [operation contracts](../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Require same-build per-leg custody conservation, interruption/readback and no unintended effects, not a skipped fixture, response or documentation check. See [operation contracts](../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Release qualification requires independent exact cut, stock, cost and Ledger evidence where applicable. Skip or absent database is not a pass. See [operation contracts](../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Release gate requires independent warehouse, AP and Ledger readback plus preserved legacy payable profile with same-build fixture evidence; missing or skipped not a pass. See [operation contracts](../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Release gate uses same-build independent owner observations including restart, exact amount/quantity and zero transfer requests. Skips are unqualified. See [operation contracts](../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Portability release qualification binds package, exact executable and fixture, provider versions, and actual owner/Android readback. NotRun or skipped remains unqualified. See [operation contracts](../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Design validation and runtime qualification have separate exact manifests. Missing DB, skipped owner fixtures, and nonexecuted restore proof cannot satisfy required CI checks. See [operation contracts](../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** CI qualification for close and reporting pins synthetic fixture cuts and executable/config digests, and records which required proofs independently executed. A skipped job is never evidence of acceptance. See [operation contracts](../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Require the exact artifact/configuration, an identified candidate profile and actual eligible release checks. Green pipeline with skipped deployment, sample evidence, or a changed executable is not readiness or delivery. See [operation contracts](../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** An artifact may advance only under exact verified executable/config and required profile evidence. A skipped production deployment branch is not deployed; conditions, approver scope and final running artifact must be checked separately. Tested rollback reader evidence never implies an old writer can accept newer committed records. [Implementation gates](../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 102 reconciliation.** Qualify exact candidate and current execution evidence independently from static declarations and deployment success labels. See [depth review](../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md).

**Batch 106 reconciliation.** Workflow file presence, static checks, trigger eligibility, actual execution and qualified release evidence remain distinct. [Coverage and scope](../../review/BATCH-106-PATH-COVERAGE.md).

**Batch 108 reconciliation.** Qualify exact candidate artifact and effective workload/configuration against independently executed owner gates, not mutable tags or wrapper success. See [depth review](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md).

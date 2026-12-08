Worked for 42s

### Vimbai — GitHub Repository Engineering and Governance Design Document

Proposed document: `Vimbai/.github/GITHUB-DESIGN.md` Component: `.github/` Architecture: Repository governance, engineering automation, contribution management, software supply-chain security and release assurance Implementation strategy: Expand and reconcile the existing structure Target design readiness: D4 Scope: Repository-wide

### PART I — ACTUAL REPOSITORY INSPECTION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager and retrieved the complete recursive directory inventory of `.github/`.

| Property                          | Verified information                     |
| --------------------------------- | ---------------------------------------- |
| Repository                        | Benwellonedge28/Vimbai                   |
| Directory                         | .github/                                 |
| Inspected commit                  | a51204237ea40067e80ffba5e48d4b4b63c9fe74 |
| Existing files                    | 17                                       |
| Existing subdirectories           | 1                                        |
| Executable workflow definitions   | 13                                       |
| Repository dependency automation  | Dependabot                               |
| Existing workflow design document | Present                                  |

Importantly, `workflows/WORKFLOWS-DESIGN.md` now exists in the repository. The Repository Manager reports its size as 87,136 bytes.

The parent `.github/` design must therefore complement that existing design rather than reproduce it.

### 2\. Actual existing directory structure

```text
Vimbai/.github/
├── .gitkeep
├── dependabot.yml
└── workflows/
    ├── README.md
    ├── WORKFLOWS-DESIGN.md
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

The following components are not present in the inspected `.github/` directory:

* `CODEOWNERS`.

* Issue templates.

* Pull-request templates.

* Reusable composite actions.

* Dedicated CI configuration directories.

* Repository-specific security and contribution documents.

* Repository ruleset configuration snapshots.

* Runner governance documentation.

* Dedicated automation verification fixtures.

Their absence from `.github/` does not establish that equivalent policies or GitHub-side settings do not exist elsewhere.

### 3\. Component classification

Technically, `.github/` is not a Rust crate and shall not become one.

It is Vimbai's GitHub-specific repository management, engineering governance and automation integration boundary.

It shall govern how Vimbai is developed, reviewed, verified, protected, maintained and delivered without becoming part of the financial execution architecture.

It shall not contain an independent ledger, accounting engine, financial database, runtime, identity system or financial security engine.

### 4\. Existing Dependabot implementation

I read the complete `.github/dependabot.yml` file.

The current configuration uses Dependabot version 2 and monitors three dependency ecosystems.

| Ecosystem      | Directory              | Schedule | Group         |
| -------------- | ---------------------- | -------- | ------------- |
| GitHub Actions | /                      | Weekly   | actions       |
| Go modules     | /gateway/go            | Weekly   | go-modules    |
| Docker         | /infrastructure/docker | Weekly   | docker-images |

All three groups currently use wildcard dependency patterns.

The file also documents previous architectural corrections:

* Python dependency monitoring was removed following the removal of Python implementations.

* Docker dependency monitoring was redirected to the actual Dockerfile directory.

* The retired React frontend is no longer monitored for dependency updates.

* Dependency updates are deliberately reviewed before merging.

These decisions shall be preserved.

### 4.1 Existing dependency coverage gaps

The inspected Dependabot configuration does not include entries for Cargo, Dart/Flutter, Gradle or Swift packages.

Their applicable manifests, lockfiles and Dependabot support shall be verified before expanding dependency monitoring.

Dependency monitoring shall follow actual repository components, not historical directory names.

### 5\. Existing repository management automation

The actual `workflows/repo-management.yml` contains two jobs.

| Job           | Existing behaviour                                      |
| ------------- | ------------------------------------------------------- |
| stale-issues  | Scheduled daily at midnight UTC                         |
| pr-validation | Runs on opened, synchronised and reopened pull requests |

The stale automation currently uses:

```yaml
days-before-stale: 60
days-before-close: 14
```

The pull-request validation:

* Excludes Dependabot.

* Uses a semantic pull-request title action.

* Uses pinned action commit references.

* Treats title validation as advisory through `continue-on-error: true`.

The current stale automation does not declare explicit exemption labels in the inspected file.

This requires improvement to prevent active engineering assignments, unresolved architectural decisions, security incidents and long-term roadmap work from being automatically closed.

### 6\. Existing repository protection

The workflow README documents that `main` is protected by a GitHub ruleset with three required checks:

```text
Rust fmt / clippy / test
test-flutter
test-go
```

It also documents:

* Protection against branch deletion.

* Protection against force pushes.

* Pull-request-based integration.

* Full commit SHA pinning for external actions.

* An administrator bypass.

These are documented settings, not independently verified live GitHub settings.

The administrator bypass is particularly important: repository administration privileges should not become an unrestricted mechanism for bypassing financial correctness and security verification.

### 7\. Existing architectural authorities

I also inspected the opening sections of the root `AGENTS.md` and the repository documentation index.

The existing repository already establishes:

| Authority                             | Responsibility                           |
| ------------------------------------- | ---------------------------------------- |
| AGENTS.md                             | Repository engineering constitution      |
| docs/ROADMAP.md                       | Approved implementation direction        |
| docs/decisions/                       | Binding architectural decisions          |
| docs/architecture/                    | Architectural specifications             |
| docs/README.md                        | Documentation index                      |
| XTASK                                 | Automated repository verification        |
| .github/workflows/WORKFLOWS-DESIGN.md | Workflow-specific architectural proposal |

The documentation index identifies existing verification commands:

```bash
cargo run -p xtask -- docs
cargo run -p xtask -- safety
cargo run -p xtask -- boundaries
```

The parent `.github/` architecture shall consume these existing authorities rather than create a competing engineering constitution or a second repository verification engine.

### PART II — FUNDAMENTAL ARCHITECTURE

### 8\. Institutional purpose

The `.github/` directory shall become Vimbai's GitHub-specific engineering governance and repository assurance infrastructure.

It shall support:

* Human developers and maintainers.

* Artificial intelligence engineering agents.

* Automated repository management systems.

* Independent security reviewers.

* External contributors.

* Release engineers.

* Infrastructure operators.

* Documentation contributors.

* Future engineering teams.

The architecture shall remain maintainable as Vimbai grows from a founder-managed repository into a globally maintained financial infrastructure platform.

### 9\. Master architecture

### Repository engineering constitution

AGENTS.md · Architecture decisions · Roadmap

### .github/

GitHub-specific engineering governance and integration

Repository protection

Contribution management

Code ownership

Dependency management

Agent governance

Security assurance

CI/CD orchestration

Release governance

Runner management

Engineering evidence

Repository maintenance

Incident coordination

### Authoritative engineering tools

XTASK · Scripts · Workflows · Native toolchains

### Verified Vimbai implementation

Financial correctness, security, resilience and maintainability

### 10\. Fundamental principles

| Principle                  | Requirement                                                        |
| -------------------------- | ------------------------------------------------------------------ |
| Single authority           | Existing architectural authorities remain binding                  |
| Least privilege            | Every contributor and automation receives only necessary access    |
| Separation of duties       | Sensitive changes receive appropriate independent review           |
| Evidence-based engineering | Readiness claims require reproducible evidence                     |
| Financial integrity        | Repository operations cannot bypass financial invariants           |
| Modularity                 | Adding components does not require rewriting repository governance |
| Automation safety          | Automated changes remain bounded and reviewable                    |
| Transparency               | Material engineering decisions remain traceable                    |
| Sovereignty                | Vimbai remains operable independently of GitHub                    |
| Extensibility              | Governance supports future components and teams                    |
| Resilience                 | Repository operations remain recoverable                           |
| Privacy                    | Repository automation protects sensitive information               |
| Reproducibility            | Engineering results identify source and dependency versions        |
| Maintainability            | Reusable mechanisms replace duplicated automation                  |
| Institutional continuity   | Governance does not depend permanently on one maintainer           |

### PART III — RESPONSIBILITY BOUNDARIES

### 11\. Non-duplication architecture

| Component          | Authoritative responsibility              | .github/ responsibility                   |
| ------------------ | ----------------------------------------- | ----------------------------------------- |
| Root AGENTS.md     | Engineering constitution                  | GitHub-specific enforcement               |
| docs/decisions/    | Architectural decisions                   | Review and verification integration       |
| docs/ROADMAP.md    | Implementation direction                  | Work tracking                             |
| ledger_core        | Authoritative financial posting           | Protect and verify changes                |
| Accounting         | Accounting semantics                      | Coordinate applicable review              |
| Financial domains  | Domain behaviour                          | Component ownership and verification      |
| Common crates      | Shared financial and technical primitives | Dependency governance                     |
| Runtime            | Execution and concurrency                 | Verify runtime changes                    |
| Security domain    | Financial security policies               | Protect repository development            |
| Identity domain    | Vimbai identity                           | No duplication                            |
| Database adapters  | Financial persistence                     | Verify storage changes                    |
| Contracts          | Interface definitions                     | Compatibility review                      |
| Catalogue          | Service registration                      | Registration verification                 |
| XTASK              | Engineering verification implementation   | Invoke existing commands                  |
| scripts/           | Reusable operational commands             | Orchestrate commands                      |
| Infrastructure     | Deployment implementation                 | Deployment approvals and automation       |
| Flutter            | Application implementation                | Review, build and distribution governance |
| Repository Manager | Repository operations                     | Enforce normal integration requirements   |
| .github/workflows/ | Workflow execution orchestration          | Parent-level governance and integration   |

### 12\. Prohibited responsibilities

The `.github/` directory shall not contain implementations of:

* Financial posting or accounting calculations.

* Monetary arithmetic.

* Database transaction engines.

* Financial authorisation.

* Book management.

* Synchronisation protocols.

* Financial recovery algorithms.

* Business-domain rules.

* Application presentation.

* Independent service catalogues.

* Independent architectural decision systems.

* Competing repository management servers.

GitHub repository permissions shall never be interpreted as Vimbai financial permissions.

A GitHub administrator does not automatically become an administrator of any Vimbai Book or organisation.

### PART IV — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 13\. Proposed master `.github/` directory

```text
Vimbai/.github/
├── .gitkeep                         # Existing
├── dependabot.yml                   # Existing
├── README.md
├── AGENTS.md
├── GITHUB-DESIGN.md
├── GITHUB-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── IMPLEMENTATION-STATUS.md
├── CHANGELOG.md
│
├── CODEOWNERS
├── CONTRIBUTING.md
├── SECURITY.md
├── CODE_OF_CONDUCT.md
├── SUPPORT.md
├── PULL_REQUEST_TEMPLATE.md
├── release.yml
│
├── ISSUE_TEMPLATE/
│   ├── config.yml
│   ├── bug_report.yml
│   ├── feature_request.yml
│   ├── financial_correctness.yml
│   ├── architecture_proposal.yml
│   ├── implementation_task.yml
│   ├── performance_issue.yml
│   ├── compatibility_issue.yml
│   ├── documentation_issue.yml
│   ├── accessibility_issue.yml
│   ├── infrastructure_issue.yml
│   └── dependency_issue.yml
│
├── PULL_REQUEST_TEMPLATE/
│   ├── implementation.md
│   ├── financial_core.md
│   ├── architecture.md
│   ├── security.md
│   ├── database_migration.md
│   ├── dependency_update.md
│   ├── infrastructure.md
│   ├── documentation.md
│   ├── release.md
│   └── emergency_fix.md
│
├── DISCUSSION_TEMPLATE/
│   ├── ideas.yml
│   ├── architecture.yml
│   └── questions.yml
│
├── workflows/                       # Existing
│   ├── README.md
│   ├── WORKFLOWS-DESIGN.md
│   ├── cd-production.yml
│   ├── cd-rollback.yml
│   ├── cd-staging.yml
│   ├── ci-main.yml
│   ├── docker-publish.yml
│   ├── documentation-import.yml
│   ├── iac-validate.yml
│   ├── library-ci.yml
│   ├── observability.yml
│   ├── registry-cleanup.yml
│   ├── release-automation.yml
│   ├── repo-management.yml
│   ├── security-scan.yml
│   └── ...                          # Existing workflow design
│
├── actions/
│   ├── setup/
│   ├── planning/
│   ├── verification/
│   ├── packaging/
│   ├── deployment/
│   └── diagnostics/
│
├── ci/
│   ├── configuration/
│   ├── matrices/
│   ├── policies/
│   ├── schemas/
│   └── fixtures/
│
├── governance/
│   ├── repository/
│   ├── ownership/
│   ├── access/
│   ├── branches/
│   ├── reviews/
│   ├── exceptions/
│   └── continuity/
│
├── contributions/
│   ├── onboarding/
│   ├── issues/
│   ├── pull_requests/
│   ├── work_claims/
│   ├── reviews/
│   └── recognition/
│
├── agents/
│   ├── policies/
│   ├── assignments/
│   ├── permissions/
│   ├── coordination/
│   ├── verification/
│   └── recovery/
│
├── dependencies/
│   ├── configuration/
│   ├── policies/
│   ├── ecosystems/
│   ├── verification/
│   └── exceptions/
│
├── security/
│   ├── repository/
│   ├── supply_chain/
│   ├── vulnerability_management/
│   ├── disclosure/
│   ├── incident_response/
│   ├── secrets/
│   └── exceptions/
│
├── rulesets/
│   ├── branches/
│   ├── tags/
│   ├── push/
│   └── verification/
│
├── environments/
│   ├── configuration/
│   ├── protection/
│   ├── permissions/
│   └── verification/
│
├── runners/
│   ├── profiles/
│   ├── isolation/
│   ├── resources/
│   ├── security/
│   └── lifecycle/
│
├── integrations/
│   ├── github_apps/
│   ├── repository_manager/
│   ├── webhooks/
│   ├── external_ci/
│   └── verification/
│
├── releases/
│   ├── policies/
│   ├── versioning/
│   ├── approvals/
│   ├── provenance/
│   ├── distribution/
│   └── retention/
│
├── projects/
│   ├── configuration/
│   ├── roadmap/
│   ├── milestones/
│   ├── labels/
│   └── reporting/
│
├── automation/
│   ├── repository/
│   ├── reconciliation/
│   ├── maintenance/
│   ├── notifications/
│   └── diagnostics/
│
├── compliance/
│   ├── engineering/
│   ├── licensing/
│   ├── privacy/
│   └── evidence/
│
├── verification/
│   ├── configuration/
│   ├── policies/
│   ├── ownership/
│   ├── permissions/
│   ├── integrations/
│   ├── scenarios/
│   └── readiness/
│
├── evidence/
│   ├── schemas/
│   ├── policies/
│   └── examples/
│
├── fixtures/
│   ├── valid/
│   ├── invalid/
│   ├── security/
│   └── regression/
│
└── docs/
    ├── architecture/
    ├── administration/
    ├── contributors/
    ├── agents/
    ├── maintainers/
    ├── security/
    ├── operations/
    └── troubleshooting/
```

All additions are proposed. They shall be introduced incrementally where they provide a distinct responsibility.

### 14\. GitHub-native versus supporting configuration

Not every proposed directory is automatically recognised by GitHub.

| Path                             | Behaviour                                                     |
| -------------------------------- | ------------------------------------------------------------- |
| .github/workflows/*.yml          | GitHub Actions workflow discovery                             |
| .github/dependabot.yml           | Native Dependabot configuration                               |
| .github/CODEOWNERS               | Native code ownership configuration                           |
| .github/ISSUE_TEMPLATE/          | Native issue template discovery                               |
| .github/PULL_REQUEST_TEMPLATE.md | Default pull-request template                                 |
| .github/PULL_REQUEST_TEMPLATE/   | Additional selectable PR templates                            |
| .github/DISCUSSION_TEMPLATE/     | Supported discussion forms when configured                    |
| .github/release.yml              | Generated release-note configuration                          |
| .github/actions/                 | Composite actions referenced by workflows                     |
| .github/rulesets/                | Proposed configuration records requiring explicit application |
| .github/environments/            | Proposed configuration records requiring explicit application |
| Other proposed directories       | Supporting policies, schemas and documentation                |

Storing a ruleset or environment configuration in Git does not automatically activate it on GitHub.

An authorised administrator or integration must explicitly reconcile the configuration with GitHub-side state.

### PART V — ROOT GOVERNANCE DOCUMENTS

### 15\. Root file responsibilities

| File                         | Responsibility                                      |
| ---------------------------- | --------------------------------------------------- |
| README.md                    | Directory navigation and component index            |
| AGENTS.md                    | Additional GitHub-specific engineering requirements |
| GITHUB-DESIGN.md             | Parent architectural design                         |
| GITHUB-CONTRACT.md           | Repository integration contracts                    |
| RESPONSIBILITY-BOUNDARIES.md | Non-duplication requirements                        |
| AUTHORITY-MATRIX.md          | Ownership and approval boundaries                   |
| IMPLEMENTATION-STATUS.md     | Verified implementation status                      |
| CHANGELOG.md                 | Material changes to repository automation           |
| CONTRIBUTING.md              | Contribution procedures                             |
| SECURITY.md                  | Responsible vulnerability reporting                 |
| CODE_OF_CONDUCT.md           | Contributor conduct                                 |
| SUPPORT.md                   | Appropriate support channels                        |
| CODEOWNERS                   | Review ownership                                    |
| release.yml                  | Release-note categorisation                         |

Before adding community-health files, existing equivalents at the repository root or organisation level shall be inspected.

There shall be one authoritative policy for each responsibility.

### 16\. `.github/AGENTS.md`

This file shall extend, but never weaken, the root engineering constitution.

It shall establish requirements for:

* Workflow modifications.

* Repository permissions.

* Ruleset changes.

* Dependency updates.

* Agent-generated contributions.

* Security-sensitive changes.

* Release publication.

* Repository maintenance.

* Evidence collection.

* Automated configuration reconciliation.

It shall reference the root `AGENTS.md` instead of copying its entire contents.

### PART VI — REPOSITORY GOVERNANCE

### 17\. Expanded governance directory

```text
.github/governance/
├── README.md
├── GOVERNANCE-CONTRACT.md
├── repository/
│   ├── administration.md
│   ├── configuration.yml
│   ├── visibility.md
│   ├── default_branch.md
│   ├── feature_configuration.md
│   └── settings_reconciliation.md
├── ownership/
│   ├── ownership_model.md
│   ├── ownership_policy.yml
│   ├── delegation.md
│   ├── succession.md
│   └── orphaned_components.md
├── access/
│   ├── roles.yml
│   ├── permission_boundaries.md
│   ├── least_privilege.md
│   ├── temporary_access.md
│   ├── access_review.md
│   └── revocation.md
├── branches/
│   ├── branch_policy.md
│   ├── naming_policy.yml
│   ├── lifecycle.md
│   └── protected_branches.md
├── reviews/
│   ├── review_policy.md
│   ├── review_requirements.yml
│   ├── sensitive_changes.md
│   ├── independent_review.md
│   └── approval_invalidation.md
├── exceptions/
│   ├── exception_policy.md
│   ├── exception.schema.json
│   ├── emergency_access.md
│   └── exception_review.md
└── continuity/
    ├── administrator_recovery.md
    ├── repository_recovery.md
    ├── institutional_continuity.md
    └── platform_independence.md
```

### 18\. Repository roles

| Role                      | Proposed responsibility                      |
| ------------------------- | -------------------------------------------- |
| Repository owner          | Ultimate repository administration           |
| Governance maintainer     | Engineering governance oversight             |
| Component maintainer      | Assigned component ownership                 |
| Security reviewer         | Security-sensitive change review             |
| Release maintainer        | Release preparation and verification         |
| Infrastructure maintainer | Infrastructure changes                       |
| Contributor               | Propose changes                              |
| Engineering agent         | Execute authorised engineering assignments   |
| Automation identity       | Perform narrowly scoped automated operations |
| Independent reviewer      | Examine correctness and evidence             |

These are proposed functional roles, not claims about existing GitHub users or teams.

GitHub team-based ownership shall be introduced only when the corresponding organisation and teams actually exist.

### 19\. Institutional continuity

Repository administration shall support long-term succession without depending on one personal access token, one workstation or one individual's availability.

The governance model shall support documented recovery procedures, controlled delegation, credential rotation, independent access reviews and verified repository backups.

Repository governance shall not independently establish corporate ownership, inheritance rights or legal authority.

### PART VII — CODE OWNERSHIP

### 20\. `CODEOWNERS`

Vimbai shall establish review ownership according to actual architectural boundaries.

The ownership model shall distinguish:

| Component family  | Required expertise                        |
| ----------------- | ----------------------------------------- |
| Ledger Core       | Financial posting and correctness         |
| Common crates     | Shared primitives and compatibility       |
| Financial domains | Domain-specific financial expertise       |
| Database adapters | Persistence and transaction integrity     |
| Runtime           | Execution, concurrency and resilience     |
| Security          | Security engineering                      |
| Applications      | Platform-specific application engineering |
| Infrastructure    | Deployment and operational engineering    |
| Contracts         | Interface compatibility                   |
| Documentation     | Architecture and technical documentation  |
| .github/          | Repository governance and automation      |

### 21\. Ownership verification

Ownership verification shall detect:

* Invalid GitHub ownership patterns.

* Nonexistent or inaccessible owners.

* Unowned critical components.

* Conflicting ownership definitions.

* Incorrect pattern precedence.

* Components added without appropriate review ownership.

* Owners who no longer possess the necessary repository access.

The actual `CODEOWNERS` file shall use verified paths and valid account or team identities.

Invented GitHub teams shall not be committed.

### 22\. Sensitive change classification

| Change category            | Proposed review requirement          |
| -------------------------- | ------------------------------------ |
| Ledger posting             | Financial correctness review         |
| Monetary arithmetic        | Numerical correctness review         |
| Database migrations        | Persistence and compatibility review |
| Security policy            | Security review                      |
| Authentication             | Identity and security review         |
| Repository rulesets        | Governance review                    |
| Workflow permissions       | Supply-chain security review         |
| Release signing            | Release security review              |
| Production deployment      | Operational approval                 |
| Documentation-only changes | Applicable documentation review      |

GitHub's native code-owner review mechanisms may not enforce every combination of independent approvals. Additional requirements shall be enforced through supported rulesets or verified review gates where necessary.

### PART VIII — BRANCHES AND RULESETS

### 23\. Ruleset directory

```text
.github/rulesets/
├── README.md
├── RULESETS-CONTRACT.md
├── branches/
│   ├── default_branch.json
│   ├── integration_branches.json
│   ├── release_branches.json
│   └── maintenance_branches.json
├── tags/
│   ├── release_tags.json
│   └── protected_tags.json
├── push/
│   ├── restricted_paths.json
│   └── push_protection.json
└── verification/
    ├── schema/
    │   └── ruleset.schema.json
    ├── reconciliation.md
    ├── drift_detection.md
    └── emergency_changes.md
```

These files shall contain reviewed desired-state configurations or documented policy references.

They shall not be mistaken for automatically active GitHub rules.

### 24\. Branch architecture

| Branch category        | Responsibility                                |
| ---------------------- | --------------------------------------------- |
| main                   | Protected integration branch                  |
| develop                | Existing staging trigger; retain or reconcile |
| Feature branches       | Isolated feature implementation               |
| Fix branches           | Defect correction                             |
| Documentation branches | Documentation changes                         |
| Agent branches         | Authorised automated engineering work         |
| Release branches       | Supported release preparation, where needed   |
| Maintenance branches   | Supported version maintenance                 |
| Emergency branches     | Controlled urgent correction                  |

The actual branch inventory shall be inspected before establishing mandatory naming conventions.

### 25\. Protected branch requirements

The proposed protected-branch policy shall require applicable pull-request reviews, mandatory checks, resolved review conversations and protection against unauthorised deletion or force pushes.

Existing required check names shall remain compatible during migration.

Where merge queues are introduced, the workflows must also support the corresponding merge-group verification events.

### 26\. Administrator bypass

The existing documented administrator bypass shall be reviewed.

The proposed target is a controlled emergency exception mechanism with:

* Explicit justification.

* Identified authorised actor.

* Limited scope.

* Appropriate approval.

* Recorded source commit.

* Post-action verification.

* Incident or exception reference.

* Review and closure.

Emergency authority shall not mean permission to silently publish failing financial code.

### PART IX — CONTRIBUTION MANAGEMENT

### 27\. Expanded contribution directory

```text
.github/contributions/
├── README.md
├── CONTRIBUTIONS-CONTRACT.md
├── onboarding/
│   ├── developer_onboarding.md
│   ├── repository_discovery.md
│   ├── development_environment.md
│   ├── architecture_reading_order.md
│   └── first_contribution.md
├── issues/
│   ├── classification.md
│   ├── triage.md
│   ├── severity.md
│   ├── lifecycle.md
│   └── duplicate_resolution.md
├── pull_requests/
│   ├── preparation.md
│   ├── evidence_requirements.md
│   ├── review_process.md
│   ├── merge_eligibility.md
│   └── abandoned_changes.md
├── work_claims/
│   ├── claim_policy.md
│   ├── coordination.md
│   ├── conflicting_claims.md
│   ├── handover.md
│   └── completion.md
├── reviews/
│   ├── financial_review.md
│   ├── architecture_review.md
│   ├── security_review.md
│   ├── performance_review.md
│   └── documentation_review.md
└── recognition/
    ├── attribution.md
    └── contributor_recognition.md
```

### 28\. Contribution lifecycle

Identify an approved engineering requirement

Inspect the repository and applicable governance

Register or reconcile the work claim

Create an isolated implementation branch

Implement the complete applicable functionality

Execute local verification

Submit a pull request with evidence

Complete automated and independent review

Merge through protected integration

Verify the resulting repository state

Contributions shall not be considered complete merely because a file exists, a pull request has been opened or a build has succeeded.

### 29\. Issue lifecycle

| State       | Meaning                                  |
| ----------- | ---------------------------------------- |
| Submitted   | Requirement or defect reported           |
| Triaged     | Classification and relevance established |
| Accepted    | Approved for applicable work             |
| Claimed     | Assigned to an authorised contributor    |
| In progress | Implementation underway                  |
| Blocked     | Dependency or decision unavailable       |
| In review   | Submitted for verification               |
| Verified    | Applicable evidence accepted             |
| Closed      | Resolved or formally rejected            |
| Reopened    | Further work required                    |

The issue lifecycle shall integrate with GitHub Issues and Projects rather than create a competing issue database.

### PART X — ISSUE TEMPLATES

### 30\. Native issue forms

```text
.github/ISSUE_TEMPLATE/
├── config.yml
├── bug_report.yml
├── feature_request.yml
├── financial_correctness.yml
├── architecture_proposal.yml
├── implementation_task.yml
├── performance_issue.yml
├── compatibility_issue.yml
├── documentation_issue.yml
├── accessibility_issue.yml
├── infrastructure_issue.yml
└── dependency_issue.yml
```

### 31\. Issue form requirements

| Template              | Required information                                           |
| --------------------- | -------------------------------------------------------------- |
| Bug report            | Expected behaviour, actual behaviour, reproduction and version |
| Feature request       | Problem, proposed capability and affected components           |
| Financial correctness | Invariant, synthetic reproduction and expected result          |
| Architecture proposal | Existing authority, proposed change and alternatives           |
| Implementation task   | Scope, dependencies, acceptance criteria and evidence          |
| Performance issue     | Workload, environment, measurements and regression             |
| Compatibility issue   | Producer, consumer, versions and incompatibility               |
| Documentation issue   | Document path and incorrect or missing information             |
| Accessibility issue   | Platform, interaction and accessibility barrier                |
| Infrastructure issue  | Environment, deployment identity and failure                   |
| Dependency issue      | Ecosystem, dependency, version and impact                      |

Security vulnerabilities shall be directed to an approved private reporting channel rather than a public issue form.

### 32\. Financial correctness reporting

Financial correctness reports shall support synthetic reproductions of:

* Incorrect balances.

* Duplicate financial commitment.

* Incorrect monetary precision.

* Incomplete accounting projections.

* Concurrent transaction inconsistencies.

* Incorrect financial statements.

* Lost or corrupted records.

* Recovery inconsistencies.

* Cross-Book isolation failures.

Users and contributors shall not be asked to publish real financial records, credentials, personal identifiers or private Book contents in GitHub Issues.

### PART XI — PULL-REQUEST ARCHITECTURE

### 33\. Default pull-request template

The proposed `PULL_REQUEST_TEMPLATE.md` shall include:

```markdown
## Purpose

## Approved requirement or work claim

## Inspected source commit

## Existing architecture and affected components

## Implementation summary

## Responsibility boundaries

## Financial correctness impact

## Security and privacy impact

## Database and migration impact

## Compatibility impact

## Tests executed

## Verification evidence

## Documentation changes

## Recovery and rollback considerations

## Known limitations

## Readiness assessment
```

### 34\. Specialised templates

```text
.github/PULL_REQUEST_TEMPLATE/
├── implementation.md
├── financial_core.md
├── architecture.md
├── security.md
├── database_migration.md
├── dependency_update.md
├── infrastructure.md
├── documentation.md
├── release.md
└── emergency_fix.md
```

Each specialised template shall extend the relevant evidence requirements without introducing contradictory review rules.

### 35\. Merge eligibility

A pull request shall be eligible for merging only when applicable requirements have been satisfied.

| Requirement    | Evidence                            |
| -------------- | ----------------------------------- |
| Scope          | Approved requirement                |
| Governance     | Applicable decisions respected      |
| Implementation | Complete functionality within scope |
| Compilation    | Successful applicable builds        |
| Correctness    | Applicable tests passed             |
| Security       | Required security gates satisfied   |
| Compatibility  | Applicable consumers verified       |
| Documentation  | Relevant documents updated          |
| Review         | Required approvals obtained         |
| Integration    | Current merge candidate verified    |

A contributor's assertion that work is complete shall not substitute for independent verification.

### PART XII — ARTIFICIAL INTELLIGENCE AGENT GOVERNANCE

### 36\. Expanded agent directory

```text
.github/agents/
├── README.md
├── AGENTS-CONTRACT.md
├── policies/
│   ├── engineering_agent_policy.md
│   ├── repository_discovery.md
│   ├── safe_implementation.md
│   ├── evidence_integrity.md
│   ├── prohibited_operations.md
│   └── human_oversight.md
├── assignments/
│   ├── assignment.schema.json
│   ├── assignment_lifecycle.md
│   ├── scope.md
│   ├── acceptance_criteria.md
│   └── completion.md
├── permissions/
│   ├── permission_profiles.yml
│   ├── temporary_authorisation.md
│   ├── scope_enforcement.md
│   ├── revocation.md
│   └── privileged_operations.md
├── coordination/
│   ├── work_claims.md
│   ├── concurrent_agents.md
│   ├── conflict_resolution.md
│   ├── checkpointing.md
│   └── handover.md
├── verification/
│   ├── repository_evidence.md
│   ├── implementation_evidence.md
│   ├── test_evidence.md
│   ├── independent_review.md
│   └── readiness_claims.md
└── recovery/
    ├── interrupted_assignment.md
    ├── expired_authorisation.md
    ├── failed_batch.md
    ├── stale_repository_snapshot.md
    └── recovery_procedure.md
```

### 37\. Agent engineering principles

Engineering agents shall obey the same architectural, financial, security and documentation requirements as human contributors.

They shall not:

* Invent repository files or APIs.

* Claim to have inspected unread source files.

* Fabricate test results.

* Create placeholders and report complete implementation.

* Silently reinterpret binding architecture decisions.

* Bypass protected branches.

* Modify their own permissions.

* Extend their own authorisation.

* Expose repository credentials.

* Push known failing code into protected integration branches.

### 38\. Assignment model

An engineering assignment shall identify:

```text
Assignment
├── Assignment identity
├── Authorised principal
├── Repository
├── Permitted operations
├── Source commit
├── Scope
├── Excluded components
├── Acceptance criteria
├── Applicable governance
├── Authorisation reference
├── Authorisation validity
├── Checkpoint references
├── Verification requirements
└── Completion evidence
```

This is a proposed repository integration contract.

Actual assignment execution and approval management shall remain within the authorised Repository Manager or applicable agent system.

### 39\. Extended agent authorisation

The architecture shall support time-bounded engineering assignments, including multi-day authorisations where approved.

An authorised assignment may cover multiple batches of work without requiring repeated approval for every ordinary operation inside its scope.

However, it shall not bypass:

* Repository protection.

* Mandatory verification.

* Sensitive operation restrictions.

* Scope boundaries.

* Expiration.

* Revocation.

* Required release and deployment approvals.

### 40\. Multi-agent coordination

### Approved engineering programme

### Assignment and work-claim coordination

Agent A

Isolated scope

Agent B

Isolated scope

Agent C

Isolated scope

### Integration and conflict verification

### Protected repository integration

Multiple agents may work concurrently where their scopes and dependency relationships permit it.

A work claim shall not constitute a financial database lock or replace runtime concurrency mechanisms.

### PART XIII — REPOSITORY MANAGER INTEGRATION

### 41\. Integration structure

```text
.github/integrations/
├── README.md
├── INTEGRATIONS-CONTRACT.md
├── github_apps/
│   ├── registration.md
│   ├── permissions.md
│   ├── installation.md
│   ├── credential_rotation.md
│   └── revocation.md
├── repository_manager/
│   ├── integration_contract.md
│   ├── authorisation.md
│   ├── assignment_mapping.md
│   ├── repository_snapshot.md
│   ├── batch_submission.md
│   ├── archive_submission.md
│   ├── manifest_verification.md
│   ├── pull_request_integration.md
│   ├── checkpointing.md
│   └── failure_recovery.md
├── webhooks/
│   ├── event_contract.md
│   ├── signature_verification.md
│   ├── replay_protection.md
│   └── delivery_reconciliation.md
├── external_ci/
│   ├── integration_policy.md
│   ├── evidence_contract.md
│   └── status_check_mapping.md
└── verification/
    ├── permissions.md
    ├── compatibility.md
    └── integration_evidence.md
```

### 42\. Repository Manager responsibility boundary

The Repository Manager shall remain an independent repository management system.

The `.github/` directory shall define only its Vimbai-specific integration requirements.

It shall not duplicate:

* Repository Manager servers.

* Approval databases.

* Assignment execution engines.

* ZIP processing implementations.

* GitHub API clients.

* Repository cloning mechanisms.

* Repository write orchestration.

### 43\. Batch and archive integration

Large engineering submissions shall support consistent, independently verifiable manifests.

Where one ZIP is used for a coordinated submission, its proposed structure shall include:

```text
Vimbai-Engineering-Submission.zip
├── submission-manifest.json
├── SHA256SUMS
├── IMPLEMENTATION-REPORT.md
├── VERIFICATION-REPORT.md
└── repository/
    └── applicable repository paths
```

The integration shall validate:

* Target repository.

* Expected source commit.

* Authorised scope.

* File identities.

* Archive integrity.

* Path traversal protections.

* Duplicate archive entries.

* Symlink handling.

* Applicable resource limits.

* Resulting repository diff.

Archive ingestion shall be transactional at the intended repository integration boundary where supported, or use explicitly recoverable checkpoints.

Actual archive capacity shall depend on verified Repository Manager, GitHub and execution environment capabilities.

No arbitrary universal file-count or archive-size limit shall be imposed as an architectural property of Vimbai.

### PART XIV — DEPENDENCY GOVERNANCE

### 44\. Expanded dependency directory

```text
.github/dependencies/
├── README.md
├── DEPENDENCIES-CONTRACT.md
├── configuration/
│   ├── ecosystem_references.yml
│   ├── update_profiles.yml
│   └── grouping_policy.yml
├── policies/
│   ├── dependency_admission.md
│   ├── version_pinning.md
│   ├── lockfile_integrity.md
│   ├── maintenance_status.md
│   ├── licence_policy.md
│   ├── vulnerability_policy.md
│   └── removal_policy.md
├── ecosystems/
│   ├── rust/
│   │   ├── cargo.md
│   │   ├── workspace_dependencies.md
│   │   └── feature_compatibility.md
│   ├── go/
│   │   ├── modules.md
│   │   └── integrity.md
│   ├── flutter/
│   │   ├── packages.md
│   │   └── plugin_compatibility.md
│   ├── android/
│   │   ├── gradle.md
│   │   └── native_dependencies.md
│   ├── apple/
│   │   ├── swift_packages.md
│   │   └── native_dependencies.md
│   ├── containers/
│   │   ├── base_images.md
│   │   └── image_digests.md
│   └── github_actions/
│       ├── action_pinning.md
│       └── action_review.md
├── verification/
│   ├── dependency_inventory.md
│   ├── transitive_dependencies.md
│   ├── compatibility.md
│   └── update_evidence.md
└── exceptions/
    ├── exception_policy.md
    └── exception.schema.json
```

### 45\. Expand existing `dependabot.yml`

The existing three ecosystem entries shall be retained.

| Ecosystem        | Current coverage | Target treatment                                  |
| ---------------- | ---------------- | ------------------------------------------------- |
| GitHub Actions   | Present          | Preserve full SHA pinning                         |
| Go modules       | Present          | Reconcile additional actual modules               |
| Docker           | Present          | Preserve actual Dockerfile locations              |
| Cargo            | Absent           | Add after workspace and tool support verification |
| Dart/Flutter     | Absent           | Add supported package monitoring                  |
| Gradle           | Absent           | Add applicable Android dependency monitoring      |
| Swift packages   | Absent           | Add where supported and applicable                |
| Other ecosystems | Unverified       | Discover before registration                      |

The system shall not reintroduce retired technology ecosystems.

### 46\. Dependency admission requirements

A proposed dependency shall be evaluated for:

| Area              | Requirement                                                      |
| ----------------- | ---------------------------------------------------------------- |
| Necessity         | Existing functionality cannot reasonably satisfy the requirement |
| Ownership         | Maintainer and provenance identifiable                           |
| Security          | Applicable vulnerability assessment                              |
| Licence           | Compatible with repository licensing                             |
| Maintenance       | Appropriate maintenance status                                   |
| Compatibility     | Supported toolchains and targets                                 |
| Resource usage    | Appropriate for intended environments                            |
| Privacy           | No unnecessary data collection                                   |
| Offline operation | Compatible with applicable offline requirements                  |
| Transitive impact | Additional dependencies understood                               |
| Replacement       | Migration or removal strategy where appropriate                  |

### 47\. Financially sensitive dependency updates

Dependencies affecting monetary arithmetic, database persistence, cryptography, concurrency or serialization shall receive appropriate targeted review.

A grouped weekly dependency update must not conceal a material change in financial semantics.

Dependency update automation shall propose changes, not independently determine financial correctness.

### PART XV — REPOSITORY SECURITY

### 48\. Expanded security directory

```text
.github/security/
├── README.md
├── SECURITY-CONTRACT.md
├── repository/
│   ├── threat_model.md
│   ├── trust_boundaries.md
│   ├── access_control.md
│   ├── branch_protection.md
│   ├── workflow_protection.md
│   └── audit_requirements.md
├── supply_chain/
│   ├── dependency_integrity.md
│   ├── action_integrity.md
│   ├── build_integrity.md
│   ├── artifact_integrity.md
│   ├── provenance.md
│   └── cache_security.md
├── vulnerability_management/
│   ├── discovery.md
│   ├── classification.md
│   ├── triage.md
│   ├── remediation.md
│   ├── verification.md
│   └── advisory_publication.md
├── disclosure/
│   ├── reporting_policy.md
│   ├── private_reporting.md
│   ├── coordinated_disclosure.md
│   └── reporter_protection.md
├── incident_response/
│   ├── incident_classification.md
│   ├── compromised_credentials.md
│   ├── compromised_workflow.md
│   ├── compromised_dependency.md
│   ├── compromised_release.md
│   ├── containment.md
│   ├── recovery.md
│   └── post_incident_review.md
├── secrets/
│   ├── secret_inventory.schema.json
│   ├── secret_scope.md
│   ├── rotation.md
│   ├── revocation.md
│   └── exposure_response.md
└── exceptions/
    ├── security_exception_policy.md
    └── security_exception.schema.json
```

### 49\. Repository threat model

| Threat                          | Required protection                    |
| ------------------------------- | -------------------------------------- |
| Malicious pull request          | Isolated verification                  |
| Compromised maintainer          | Scoped privileges and review           |
| Compromised agent               | Bounded assignments and revocation     |
| Dependency compromise           | Integrity and provenance verification  |
| Workflow compromise             | Protected workflow modifications       |
| Credential leakage              | Secret scanning and rotation           |
| Cache poisoning                 | Trust-separated caches                 |
| Artifact replacement            | Immutable digests and signatures       |
| Release tampering               | Protected publication and verification |
| Branch deletion                 | Ruleset protection and backups         |
| Unauthorised deployment         | Protected environment approvals        |
| Malicious archive               | Safe ingestion and manifest validation |
| Fabricated evidence             | Independent verification               |
| Automation privilege escalation | Explicit permission boundaries         |

### 50\. Repository security versus financial security

Repository security protects Vimbai's development and delivery process.

Financial security protects actual Vimbai users, organisations, Books, transactions and resources.

These are separate trust domains.

The repository security architecture shall verify financial security implementations but shall not independently implement their policies.

### 51\. Responsible disclosure

The native `SECURITY.md` shall identify:

* Supported release versions.

* Approved vulnerability reporting channels.

* Information required for reproduction.

* Confidentiality expectations.

* Applicable response procedures.

* Coordinated disclosure process.

* Security advisory publication procedures.

No private security incident shall be automatically published as an ordinary public issue.

### PART XVI — SECRETS AND ACCESS MANAGEMENT

### 52\. Secret governance

The repository shall maintain a non-secret inventory of credential purposes and ownership.

Actual secret values shall remain outside Git.

| Credential category             | Required boundary                 |
| ------------------------------- | --------------------------------- |
| Repository automation token     | Scoped repository operations      |
| GitHub App credential           | Approved installation permissions |
| Container registry credential   | Applicable package operations     |
| Staging credential              | Staging environment               |
| Production credential           | Protected production environment  |
| Release signing credential      | Approved signing operation        |
| Notification credential         | Approved notification channel     |
| External integration credential | Specific integration scope        |

### 53\. Access lifecycle

```text
Access requested
    ↓
Purpose and scope established
    ↓
Appropriate approval
    ↓
Credential or permission provisioned
    ↓
Authorised operation
    ↓
Access reviewed
    ↓
Access expires or is revoked
```

Long-lived credentials shall be avoided where supported short-lived alternatives are available.

Temporary authorisation must be enforced by the actual access system, not merely documented in a Markdown file.

### 54\. Credential compromise response

The repository incident process shall support credential revocation, workflow suspension, investigation of affected changes, artifact verification, release withdrawal where necessary and restoration of trusted repository state.

It shall not automatically restore or modify production financial databases.

### PART XVII — GITHUB ENVIRONMENTS

### 55\. Environment governance structure

```text
.github/environments/
├── README.md
├── ENVIRONMENTS-CONTRACT.md
├── configuration/
│   ├── environment_inventory.yml
│   ├── development.yml
│   ├── preview.yml
│   ├── staging.yml
│   ├── production.yml
│   └── recovery.yml
├── protection/
│   ├── approval_policy.md
│   ├── branch_restrictions.md
│   ├── deployment_eligibility.md
│   └── emergency_deployment.md
├── permissions/
│   ├── environment_access.yml
│   ├── secret_scope.md
│   └── workload_identity.md
└── verification/
    ├── configuration_reconciliation.md
    ├── protection_verification.md
    └── environment_drift.md
```

### 56\. Environment protection

| Environment | Proposed protection                       |
| ----------- | ----------------------------------------- |
| Development | Isolated engineering access               |
| Preview     | Restricted temporary resources            |
| Staging     | Verified candidate artifacts              |
| Production  | Protected approval and scoped credentials |
| Recovery    | Explicit recovery authorisation           |

The actual environment names and capabilities shall be reconciled with existing GitHub settings.

GitHub environments shall not replace Kubernetes namespaces, Vimbai tenants or application-level security contexts.

### PART XVIII — RUNNER GOVERNANCE

### 57\. Expanded runner directory

```text
.github/runners/
├── README.md
├── RUNNERS-CONTRACT.md
├── profiles/
│   ├── hosted_linux.yml
│   ├── hosted_windows.yml
│   ├── hosted_macos.yml
│   ├── isolated_self_hosted.yml
│   ├── protected_deployment.yml
│   └── specialised_verification.yml
├── isolation/
│   ├── trust_profiles.md
│   ├── workspace_isolation.md
│   ├── network_isolation.md
│   └── cache_isolation.md
├── resources/
│   ├── execution_profiles.yml
│   ├── resource_requirements.md
│   ├── concurrency.md
│   └── workload_scheduling.md
├── security/
│   ├── runner_registration.md
│   ├── credential_protection.md
│   ├── untrusted_workloads.md
│   └── compromised_runner.md
└── lifecycle/
    ├── provisioning.md
    ├── health_verification.md
    ├── maintenance.md
    ├── replacement.md
    └── decommissioning.md
```

### 58\. Runner trust classification

| Runner profile         | Permitted workload                     |
| ---------------------- | -------------------------------------- |
| Untrusted verification | External pull-request builds           |
| Standard trusted       | Protected source verification          |
| High-capacity          | Large workspace and integration builds |
| Native platform        | Platform-specific application builds   |
| Release                | Approved artifact construction         |
| Signing                | Restricted artifact signing            |
| Deployment             | Approved deployment operations         |
| Recovery               | Controlled recovery exercises          |

Untrusted code shall not execute on persistent privileged deployment runners.

Runner configuration documents shall describe resource requirements without implementing a second distributed runtime.

### PART XIX — WORKFLOWS, ACTIONS AND CI INTEGRATION

### 59\. Preserve the existing workflow design

The existing `workflows/WORKFLOWS-DESIGN.md` shall remain the detailed authority for the proposed workflow architecture, subject to repository governance and approval.

The parent design shall establish:

| Component     | Parent-level responsibility             |
| ------------- | --------------------------------------- |
| workflows/    | Automation orchestration                |
| actions/      | Reusable GitHub-specific step sequences |
| ci/           | CI-specific configuration               |
| governance/   | Repository policies                     |
| rulesets/     | Desired repository protection           |
| environments/ | Deployment approval configuration       |
| runners/      | Execution environment governance        |
| verification/ | Parent configuration verification       |

### 60\. Composite action structure

```text
.github/actions/
├── README.md
├── ACTIONS-CONTRACT.md
├── setup/
│   ├── rust/
│   │   ├── action.yml
│   │   └── README.md
│   ├── go/
│   ├── flutter/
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

This hierarchy reconciles with the previous workflow design.

Each implemented action directory shall contain its actual action definition and documentation.

### 61\. CI configuration structure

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
│   ├── security/
│   ├── artifacts/
│   └── resources/
├── schemas/
│   ├── verification-plan.schema.json
│   ├── workflow-evidence.schema.json
│   └── release-evidence.schema.json
└── fixtures/
    ├── valid/
    ├── invalid/
    └── failure-scenarios/
```

Shared configuration shall reference authoritative manifests rather than repeat their component inventories.

### PART XX — RELEASE GOVERNANCE

### 62\. Expanded release directory

```text
.github/releases/
├── README.md
├── RELEASES-CONTRACT.md
├── policies/
│   ├── release_policy.md
│   ├── supported_versions.md
│   ├── release_eligibility.md
│   └── emergency_release.md
├── versioning/
│   ├── version_authority.md
│   ├── tag_policy.md
│   ├── prerelease_policy.md
│   └── compatibility.md
├── approvals/
│   ├── approval_requirements.yml
│   ├── release_review.md
│   └── publication_authority.md
├── provenance/
│   ├── source_identity.md
│   ├── artifact_identity.md
│   ├── signing_policy.md
│   └── verification.md
├── distribution/
│   ├── github_releases.md
│   ├── container_registry.md
│   ├── application_distribution.md
│   └── self_hosted_distribution.md
└── retention/
    ├── release_retention.md
    ├── rollback_protection.md
    └── withdrawal_policy.md
```

### 63\. Release lifecycle

Approved implementation scope

Verified source commit

Release candidate construction

Financial and security verification

Artifact signing and provenance

Staging verification

Release approval

Protected publication

Distribution and operational verification

Release governance shall establish eligibility and authority.

Actual release construction and deployment shall remain within the workflow and infrastructure architecture.

### 64\. Native `release.yml`

The native release-note configuration shall categorise applicable changes.

Proposed categories include financial correctness, security, accounting, infrastructure, applications, compatibility, performance, documentation, dependencies and maintenance.

Automatically generated release notes shall not independently certify correctness or readiness.

### PART XXI — PROJECT AND ROADMAP INTEGRATION

### 65\. Expanded project directory

```text
.github/projects/
├── README.md
├── PROJECTS-CONTRACT.md
├── configuration/
│   ├── project_references.yml
│   ├── field_definitions.yml
│   └── view_definitions.yml
├── roadmap/
│   ├── roadmap_mapping.md
│   ├── dependency_tracking.md
│   └── approved_scope.md
├── milestones/
│   ├── milestone_policy.md
│   ├── acceptance_criteria.md
│   └── completion_evidence.md
├── labels/
│   ├── taxonomy.yml
│   ├── component_labels.yml
│   ├── severity_labels.yml
│   ├── lifecycle_labels.yml
│   └── protection_labels.yml
└── reporting/
    ├── engineering_progress.md
    ├── blocked_work.md
    ├── verification_status.md
    └── readiness_reporting.md
```

### 66\. Roadmap authority

The existing `docs/ROADMAP.md` shall remain the authoritative implementation roadmap.

GitHub Projects shall provide operational tracking and visualisation.

Moving a GitHub issue to a different project column shall not independently amend the roadmap or approve an architectural change.

### 67\. Proposed label taxonomy

| Category      | Example labels                           |
| ------------- | ---------------------------------------- |
| Component     | component:ledger, component:runtime      |
| Work type     | type:feature, type:bug                   |
| Severity      | severity:critical, severity:high         |
| Status        | status:blocked, status:review            |
| Governance    | governance:decision-required             |
| Verification  | verification:required                    |
| Compatibility | compatibility:breaking                   |
| Security      | security:review-required                 |
| Protection    | protected:roadmap, protected:active-work |

Actual labels shall be reconciled with existing repository labels before creation.

### 68\. Readiness tracking

GitHub Projects may display Vimbai's D0–D7 readiness model.

However, readiness levels shall be assigned according to authoritative repository criteria and evidence.

Closing an issue or completing a project milestone shall not automatically establish D4 or production readiness.

### PART XXII — REPOSITORY AUTOMATION

### 69\. Expanded automation directory

```text
.github/automation/
├── README.md
├── AUTOMATION-CONTRACT.md
├── repository/
│   ├── issue_maintenance.md
│   ├── pull_request_maintenance.md
│   ├── branch_maintenance.md
│   └── label_management.md
├── reconciliation/
│   ├── desired_state.md
│   ├── actual_state.md
│   ├── drift_detection.md
│   ├── change_planning.md
│   └── approved_application.md
├── maintenance/
│   ├── stale_policy.yml
│   ├── protected_work.md
│   ├── obsolete_configuration.md
│   └── maintenance_windows.md
├── notifications/
│   ├── event_categories.yml
│   ├── notification_policy.md
│   ├── escalation.md
│   └── redaction.md
└── diagnostics/
    ├── repository_health.md
    ├── automation_failures.md
    ├── permission_failures.md
    └── reconciliation_failures.md
```

### 70\. Expand existing stale automation

The current 60-day stale and 14-day closure settings shall become explicit maintenance policy values.

They may be retained as initial defaults, subject to review.

The following categories shall receive appropriate exemptions:

| Category                          | Required treatment                     |
| --------------------------------- | -------------------------------------- |
| Approved roadmap work             | Protected                              |
| Active engineering assignments    | Protected                              |
| Unresolved architecture decisions | Protected                              |
| Security incidents                | Protected                              |
| Financial correctness defects     | Protected pending resolution           |
| Supported release defects         | Reviewed before closure                |
| Long-term research                | Explicit maintenance policy            |
| Abandoned ordinary requests       | Eligible for applicable stale handling |

### 71\. Configuration reconciliation

### Desired state

Reviewed repository configuration

### Actual state

GitHub-side configuration

### Detect configuration drift

### Produce proposed changes

### Obtain applicable approval

### Apply and independently verify

Reconciliation shall default to observation and planning for sensitive repository settings.

It shall not automatically grant administrator access, disable protection or alter production credentials.

### PART XXIII — ENGINEERING COMPLIANCE

### 72\. Expanded compliance directory

```text
.github/compliance/
├── README.md
├── COMPLIANCE-CONTRACT.md
├── engineering/
│   ├── governance_conformance.md
│   ├── architecture_conformance.md
│   ├── documentation_conformance.md
│   └── verification_conformance.md
├── licensing/
│   ├── repository_licence.md
│   ├── dependency_licences.md
│   ├── attribution.md
│   └── distribution_requirements.md
├── privacy/
│   ├── repository_data_policy.md
│   ├── test_data_policy.md
│   ├── diagnostic_redaction.md
│   └── retention.md
└── evidence/
    ├── engineering_evidence.md
    ├── review_evidence.md
    └── exception_evidence.md
```

This directory shall address engineering compliance only.

It shall not implement Vimbai's financial compliance domain, taxation rules, accounting standards or jurisdiction-specific legal requirements.

### 73\. Repository privacy

Repository automation shall protect:

* Private financial information.

* User and contributor credentials.

* Production database contents.

* Organisation identifiers where sensitive.

* Private infrastructure information.

* Signing keys.

* Confidential vulnerability reports.

* Personal information in diagnostic records.

Synthetic fixtures shall be preferred for financial verification.

Production data shall not be routinely copied into GitHub Actions artifacts.

### PART XXIV — EVIDENCE ARCHITECTURE

### 74\. Expanded evidence directory

```text
.github/evidence/
├── README.md
├── EVIDENCE-CONTRACT.md
├── schemas/
│   ├── repository_snapshot.schema.json
│   ├── contribution_evidence.schema.json
│   ├── review_evidence.schema.json
│   ├── dependency_evidence.schema.json
│   ├── governance_evidence.schema.json
│   ├── configuration_drift.schema.json
│   └── readiness_evidence.schema.json
├── policies/
│   ├── evidence_integrity.md
│   ├── evidence_retention.md
│   ├── evidence_redaction.md
│   └── independent_verification.md
└── examples/
    ├── repository_snapshot.json
    ├── contribution_evidence.json
    └── configuration_drift.json
```

The directory shall contain schemas, policies and synthetic examples.

Large generated evidence shall remain in appropriate artifact or audit storage rather than accumulate indefinitely inside the Git repository.

### 75\. Proposed contribution evidence contract

```json
{
  "schema_version": "1",
  "repository": "Benwellonedge28/Vimbai",
  "source_commit": "<verified-source-commit>",
  "contribution_reference": "<pull-request-reference>",
  "assignment_reference": "<approved-assignment>",
  "affected_components": [],
  "governance_references": [],
  "verification_references": [],
  "review_references": [],
  "known_limitations": [],
  "result": "pending"
}
```

This is a proposed schema, not an existing repository implementation.

Workflow execution evidence shall continue to use the applicable contracts established by the workflow design.

### 76\. Evidence integrity

Evidence shall identify its source, producer, scope, version and verification outcome.

GitHub repository audit records shall remain distinct from Vimbai financial audit records.

Neither shall substitute for the other.

### PART XXV — VERIFICATION AND TESTING

### 77\. Expanded verification directory

```text
.github/verification/
├── README.md
├── VERIFICATION-CONTRACT.md
├── configuration/
│   ├── github_configuration.md
│   ├── dependabot_configuration.md
│   ├── template_configuration.md
│   └── action_configuration.md
├── policies/
│   ├── governance_verification.md
│   ├── security_verification.md
│   └── exception_verification.md
├── ownership/
│   ├── codeowners_validation.md
│   ├── component_coverage.md
│   └── owner_eligibility.md
├── permissions/
│   ├── least_privilege.md
│   ├── privileged_workflows.md
│   └── environment_permissions.md
├── integrations/
│   ├── repository_manager.md
│   ├── github_apps.md
│   ├── webhooks.md
│   └── external_ci.md
├── scenarios/
│   ├── malicious_pull_request.md
│   ├── compromised_agent.md
│   ├── invalid_archive.md
│   ├── configuration_drift.md
│   ├── interrupted_automation.md
│   ├── expired_authorisation.md
│   └── missing_required_check.md
└── readiness/
    ├── acceptance_criteria.md
    ├── independent_review.md
    └── readiness_assessment.md
```

### 78\. Verification implementation boundary

Actual executable repository verification shall be implemented through existing authoritative tooling, particularly XTASK, where appropriate.

The `.github/verification/` directory shall contain specifications, configuration and test scenarios.

It shall not introduce a competing verification framework.

### 79\. Required verification categories

| Category       | Verification requirement                        |
| -------------- | ----------------------------------------------- |
| YAML           | Valid applicable configuration                  |
| JSON           | Schema and semantic validation                  |
| Workflows      | Supported syntax and job dependencies           |
| Actions        | Valid composite action definitions              |
| Dependabot     | Actual dependency manifest coverage             |
| Code ownership | Valid paths and owners                          |
| Issue forms    | Valid GitHub-supported schemas                  |
| PR templates   | Applicable evidence requirements                |
| Rulesets       | Desired and actual configuration reconciliation |
| Permissions    | Least privilege                                 |
| Secrets        | No committed secret values                      |
| Integrations   | Scope and authentication                        |
| Documentation  | Valid references                                |
| Recovery       | Recoverable interrupted operations              |
| Evidence       | Accurate source and outcome identity            |

### PART XXVI — VERIFICATION FIXTURES

### 80\. Expanded fixture directory

```text
.github/fixtures/
├── README.md
├── valid/
│   ├── workflows/
│   ├── codeowners/
│   ├── issue_forms/
│   ├── dependabot/
│   ├── rulesets/
│   └── evidence/
├── invalid/
│   ├── workflows/
│   ├── codeowners/
│   ├── issue_forms/
│   ├── dependabot/
│   ├── permissions/
│   └── evidence/
├── security/
│   ├── untrusted_inputs/
│   ├── unsafe_paths/
│   ├── invalid_permissions/
│   ├── invalid_manifests/
│   └── compromised_artifact_scenarios/
└── regression/
    ├── workflow_discovery/
    ├── required_checks/
    ├── dependency_discovery/
    ├── stale_automation/
    └── configuration_reconciliation/
```

Fixtures shall remain synthetic and contain no usable production credentials.

Regression fixtures shall be added for actual failures, including the previously documented workflow dependency and required-check startup failures.

### PART XXVII — DOCUMENTATION ARCHITECTURE

### 81\. Expanded nested documentation

```text
.github/docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── authority_boundaries.md
│   ├── github_native_configuration.md
│   └── integration_model.md
├── administration/
│   ├── repository_settings.md
│   ├── branch_protection.md
│   ├── rulesets.md
│   ├── permissions.md
│   └── environment_management.md
├── contributors/
│   ├── getting_started.md
│   ├── issue_reporting.md
│   ├── pull_requests.md
│   └── verification.md
├── agents/
│   ├── assignment_execution.md
│   ├── repository_discovery.md
│   ├── batch_submission.md
│   └── checkpoint_recovery.md
├── maintainers/
│   ├── component_ownership.md
│   ├── review_process.md
│   ├── dependency_management.md
│   └── repository_maintenance.md
├── security/
│   ├── trust_boundaries.md
│   ├── credential_management.md
│   ├── vulnerability_reporting.md
│   └── incident_response.md
├── operations/
│   ├── workflow_integration.md
│   ├── runner_management.md
│   ├── release_governance.md
│   └── configuration_reconciliation.md
└── troubleshooting/
    ├── missing_required_checks.md
    ├── invalid_workflow.md
    ├── permission_denied.md
    ├── failed_dependency_update.md
    ├── rejected_pull_request.md
    ├── repository_manager_failure.md
    └── configuration_drift.md
```

Every implemented directory shall have appropriate documentation.

Documents shall reference existing architectural authorities instead of repeating them.

### PART XXVIII — EXTENSIBILITY

### 82\. Adding another crate

Adding a new crate shall not require rewriting `.github/`.

The proposed process is:

Register the crate in its authoritative workspace

Establish component documentation and responsibility boundaries

Resolve applicable ownership

Discover dependencies and consumers

Determine applicable verification

Execute existing reusable workflows

Record verification evidence

### 83\. Extensibility matrix

| New component            | Required .github/ adaptation               |
| ------------------------ | ------------------------------------------ |
| Common crate             | Ownership and applicable verification      |
| Financial domain         | Domain review and conformance requirements |
| Runtime component        | Runtime verification profile               |
| Database provider        | Provider compatibility verification        |
| Application platform     | Platform build and review integration      |
| Infrastructure component | Deployment validation                      |
| External integration     | Integration permissions and evidence       |
| Book type                | Applicable authoritative feature tests     |
| Engineering team         | Ownership and access mapping               |
| Engineering agent        | Assignment and permission profile          |

There shall be no universal hardcoded maximum number of supported crates, contributors, agents or engineering teams.

GitHub-specific service limits shall be handled through supported batching and configuration rather than propagated into Vimbai's financial architecture.

### PART XXIX — REPOSITORY RESILIENCE AND INDEPENDENCE

### 84\. Repository recovery

The repository governance architecture shall support recovery from:

* Accidental branch deletion.

* Compromised credentials.

* Incorrect ruleset changes.

* Failed automation.

* Interrupted engineering assignments.

* Corrupted release artifacts.

* Unavailable runners.

* Unavailable external integrations.

* GitHub service interruptions.

* Loss of administrative access.

Recovery procedures shall preserve the verified Git history and applicable engineering evidence.

### 85\. Technological independence

GitHub

Independent CI

Local development

### Portable engineering commands

XTASK · Cargo · Go · Flutter · Scripts

### Independently buildable Vimbai

GitHub shall be an engineering platform, not an unavoidable runtime dependency.

Vimbai shall remain capable of being built, verified, distributed and operated independently through applicable portable tooling.

### PART XXX — MANDATORY ARCHITECTURAL INVARIANTS

### 86\. Governance invariants

| ID      | Requirement                                       |
| ------- | ------------------------------------------------- |
| GHB-001 | Preserve root AGENTS.md authority                 |
| GHB-002 | Preserve binding architectural decisions          |
| GHB-003 | Preserve authoritative roadmap ownership          |
| GHB-004 | Record inspected source commits                   |
| GHB-005 | Never fabricate repository evidence               |
| GHB-006 | Distinguish implemented and proposed capabilities |
| GHB-007 | Preserve existing useful configurations           |
| GHB-008 | Avoid competing governance authorities            |
| GHB-009 | Preserve component ownership boundaries           |
| GHB-010 | Require applicable independent review             |

### 87\. Financial integrity invariants

| ID      | Requirement                                            |
| ------- | ------------------------------------------------------ |
| GHB-011 | Never duplicate Ledger Core                            |
| GHB-012 | Never implement independent posting logic              |
| GHB-013 | Never duplicate monetary arithmetic                    |
| GHB-014 | Never duplicate financial authorisation                |
| GHB-015 | Never duplicate financial persistence                  |
| GHB-016 | Require applicable financial verification              |
| GHB-017 | Never treat compilation as financial correctness       |
| GHB-018 | Never publish fabricated financial test evidence       |
| GHB-019 | Never expose private financial fixtures                |
| GHB-020 | Never use repository privileges as financial authority |

### 88\. Repository security invariants

| ID      | Requirement                             |
| ------- | --------------------------------------- |
| GHB-021 | Apply least privilege                   |
| GHB-022 | Protect repository credentials          |
| GHB-023 | Protect workflow modifications          |
| GHB-024 | Protect release signing                 |
| GHB-025 | Protect deployment environments         |
| GHB-026 | Pin external actions appropriately      |
| GHB-027 | Verify dependency integrity             |
| GHB-028 | Isolate untrusted workloads             |
| GHB-029 | Prevent automation privilege escalation |
| GHB-030 | Protect repository audit evidence       |
| GHB-031 | Validate externally supplied inputs     |
| GHB-032 | Protect against archive traversal       |
| GHB-033 | Protect against cache contamination     |
| GHB-034 | Require scoped security exceptions      |
| GHB-035 | Support credential revocation           |

### 89\. Contribution and agent invariants

| ID      | Requirement                                       |
| ------- | ------------------------------------------------- |
| GHB-036 | Require repository discovery                      |
| GHB-037 | Require approved engineering scope                |
| GHB-038 | Preserve work-claim coordination                  |
| GHB-039 | Support recoverable assignments                   |
| GHB-040 | Prevent agents from extending their own authority |
| GHB-041 | Prevent placeholder completion claims             |
| GHB-042 | Prevent fabricated test results                   |
| GHB-043 | Preserve mandatory merge checks                   |
| GHB-044 | Protect active engineering work                   |
| GHB-045 | Require documented limitations                    |

### 90\. Release and configuration invariants

| ID      | Requirement                                          |
| ------- | ---------------------------------------------------- |
| GHB-046 | Require verified release eligibility                 |
| GHB-047 | Preserve immutable artifact identities               |
| GHB-048 | Verify provenance                                    |
| GHB-049 | Protect supported release artifacts                  |
| GHB-050 | Require applicable production approval               |
| GHB-051 | Distinguish desired and actual configuration         |
| GHB-052 | Detect repository configuration drift                |
| GHB-053 | Require approval for sensitive reconciliation        |
| GHB-054 | Never assume configuration files activate themselves |
| GHB-055 | Verify actual applied configuration                  |

### 91\. Maintainability invariants

| ID      | Requirement                                         |
| ------- | --------------------------------------------------- |
| GHB-056 | Reuse authoritative XTASK commands                  |
| GHB-057 | Reuse existing workflow architecture                |
| GHB-058 | Reuse existing operational scripts                  |
| GHB-059 | Avoid duplicated component inventories              |
| GHB-060 | Support configurable ownership                      |
| GHB-061 | Support additional dependency ecosystems            |
| GHB-062 | Support additional platforms                        |
| GHB-063 | Support concurrent engineering assignments          |
| GHB-064 | Support independent CI                              |
| GHB-065 | Preserve self-hosting                               |
| GHB-066 | Document implemented components                     |
| GHB-067 | Avoid empty placeholder structures                  |
| GHB-068 | Support repository recovery                         |
| GHB-069 | Preserve technological independence                 |
| GHB-070 | Require evidence for formal readiness certification |

### PART XXXI — IMPLEMENTATION ROADMAP

### 92\. Ordered implementation programme

| Stage | Required work                                     |
| ----- | ------------------------------------------------- |
| 1     | Complete repository discovery                     |
| 2     | Inspect full root engineering constitution        |
| 3     | Inspect applicable architecture decisions         |
| 4     | Inspect existing community-health documents       |
| 5     | Inspect actual repository rulesets                |
| 6     | Inspect actual repository permissions             |
| 7     | Inspect branches and release tags                 |
| 8     | Inspect existing GitHub environments              |
| 9     | Inspect registered runners                        |
| 10    | Inspect repository labels and projects            |
| 11    | Reconcile existing workflow design                |
| 12    | Reconcile existing XTASK verification             |
| 13    | Establish .github/README.md                       |
| 14    | Establish .github/AGENTS.md                       |
| 15    | Establish parent responsibility boundaries        |
| 16    | Establish authority matrix                        |
| 17    | Establish applicable contribution documentation   |
| 18    | Establish native security reporting documentation |
| 19    | Establish valid CODEOWNERS                        |
| 20    | Establish ownership verification                  |
| 21    | Establish issue templates                         |
| 22    | Establish default PR template                     |
| 23    | Establish specialised PR templates                |
| 24    | Establish review requirements                     |
| 25    | Establish protected work categories               |
| 26    | Correct stale automation                          |
| 27    | Reconcile required status checks                  |
| 28    | Establish ruleset desired-state records           |
| 29    | Establish configuration drift detection           |
| 30    | Review administrator bypass                       |
| 31    | Establish controlled exception procedures         |
| 32    | Establish agent governance                        |
| 33    | Establish assignment integration contracts        |
| 34    | Establish concurrent work coordination            |
| 35    | Establish Repository Manager integration          |
| 36    | Establish archive manifest requirements           |
| 37    | Establish interrupted-assignment recovery         |
| 38    | Expand Dependabot coverage                        |
| 39    | Establish dependency admission policy             |
| 40    | Establish sensitive dependency review             |
| 41    | Establish repository security threat model        |
| 42    | Establish private vulnerability reporting         |
| 43    | Establish credential governance                   |
| 44    | Establish incident response procedures            |
| 45    | Establish environment protection records          |
| 46    | Establish runner governance                       |
| 47    | Establish applicable composite actions            |
| 48    | Establish CI configuration contracts              |
| 49    | Reconcile workflow expansion                      |
| 50    | Establish release governance                      |
| 51    | Establish release-note categorisation             |
| 52    | Establish release approval integration            |
| 53    | Establish artifact retention protection           |
| 54    | Establish roadmap integration                     |
| 55    | Establish project and label reconciliation        |
| 56    | Establish repository maintenance policies         |
| 57    | Establish engineering compliance policies         |
| 58    | Establish repository privacy requirements         |
| 59    | Establish evidence schemas                        |
| 60    | Establish configuration verification              |
| 61    | Establish security regression fixtures            |
| 62    | Establish ownership regression fixtures           |
| 63    | Establish permission verification                 |
| 64    | Establish integration verification                |
| 65    | Establish repository recovery procedures          |
| 66    | Verify independent engineering execution          |
| 67    | Complete applicable documentation                 |
| 68    | Execute comprehensive verification                |
| 69    | Complete independent review                       |
| 70    | Assess formal D4 readiness                        |

### PART XXXII — D4 READINESS ASSESSMENT

### 93\. Proposed readiness gates

Proposed acceptance checklist

### 0 / 43

### 0%

Complete repository discovery

Root governance reconciled

Existing workflow design reconciled

Architecture boundaries verified

Native GitHub configuration verified

Community-health documents reconciled

CODEOWNERS verified

Component ownership coverage verified

Issue forms validated

Pull-request templates validated

Review requirements enforced

Required checks preserved

Branch protection verified

Tag protection verified

Administrator bypass reviewed

Configuration drift detection verified

Agent governance established

Assignment permissions verified

Repository Manager integration verified

Archive integrity requirements verified

Concurrent work coordination verified

Dependency coverage verified

Dependency admission policy established

Supply-chain security verified

Private vulnerability reporting established

Credential management verified

Incident response documented

Environment protection verified

Runner isolation verified

Composite actions reconciled

CI configuration verified

Release governance verified

Artifact retention verified

Roadmap integration verified

Stale automation corrected

Engineering privacy verified

Evidence schemas validated

Configuration regression tests passed

Repository recovery tested

Independent engineering execution verified

Documentation completed

Independent review completed

Formal D4 criteria satisfied

Reset checklist

This checklist is a proposed acceptance instrument. Its completion percentage is not an independently measured repository readiness score.

### PART XXXIII — IMMEDIATE IMPLEMENTATION PRIORITIES

### 94\. Highest-priority improvements

1

Repository protection

Inspect actual rulesets, required checks, administrator bypass and deployment environments.

2

Code ownership

Establish valid ownership and appropriate review requirements for critical components.

3

Agent governance

Establish bounded assignments, work coordination, verification and Repository Manager integration.

4

Dependency management

Expand the existing Dependabot configuration to applicable verified ecosystems.

5

Contribution management

Introduce structured issues, pull requests and evidence requirements.

6

Automation safety

Prevent stale automation from closing protected engineering work.

7

Workflow reconciliation

Implement the existing workflow design without duplicating its responsibilities.

8

Repository security

Establish private vulnerability reporting, credential governance and supply-chain protections.

These improvements should precede creating the entire proposed directory hierarchy.

The objective is stronger repository governance, not a larger number of files.

### PART XXXIV — ACTUAL INSPECTION STATUS

### 95\. Repository verification status

| Item                                       | Status                                       |
| ------------------------------------------ | -------------------------------------------- |
| Repository access                          | Successful                                   |
| Pinned commit                              | Recorded                                     |
| Complete .github/ inventory                | Retrieved                                    |
| Existing Dependabot configuration          | Fully inspected                              |
| Existing .gitkeep                          | Inspected                                    |
| Existing repository management workflow    | Fully inspected                              |
| Existing workflow README                   | Fully inspected                              |
| Existing workflow design                   | Presence verified; opening section inspected |
| Root engineering constitution              | Opening sections inspected                   |
| Repository documentation index             | Relevant opening sections inspected          |
| Live GitHub rulesets                       | Not independently inspected                  |
| Live GitHub permissions                    | Not inspected                                |
| Registered runners                         | Not inspected                                |
| Actual repository environments             | Not inspected                                |
| Complete root documentation reconciliation | Pending                                      |
| Current branches, issues and work claims   | Further inspection required                  |
| Configuration validation                   | Not executed                                 |
| Repository modifications                   | None                                         |
| Formal D4 certification                    | Not established                              |

### 96\. Design decisions and limitations

The expanded directory hierarchy, ownership model, agent governance, desired-state configuration records, issue templates and release governance are proposed additions.

The current repository inventory does not establish that these capabilities already exist.

I have deliberately kept the parent design separate from the existing workflow design and from the authoritative financial implementations.

Before normative adoption, the remaining governance requirements, repository settings, existing root-level policies and full workflow design must be reconciled. No new files, pull requests or repository settings have been created or modified during this design task.

### PART XXXV — PERMANENT ARCHITECTURAL PRINCIPLE

### 97\. Final responsibility architecture

### AGENTS.md

Supreme repository engineering authority

### Architecture decisions and roadmap

### .github/

Governance · Protection · Contributions · Automation

Workflows

XTASK

Repository Manager

Engineering contributors

### Verified Vimbai components

Common · Domains · Platform · Runtime · Applications · Infrastructure

### Ledger Core

Protected authoritative financial posting

The `.github/` directory shall govern how Vimbai is developed and delivered, not how Vimbai performs its financial operations.

It shall enable Vimbai to accommodate additional crates, platforms, contributors, engineering agents, deployment environments and future institutional growth without requiring fundamental redesign of repository governance.

One engineering constitution. One authoritative implementation per responsibility. Protected contributions. Controlled automation. Independently verifiable releases. No duplication of financial authority.

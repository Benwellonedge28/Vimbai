Worked for 1m 23s

### Vimbai Native Intelligence — Comprehensive System Design

Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com) Architecture: Native, sovereign, distributed, modular intelligence Implementation language: Safe Rust Target design readiness: D4 Deployment: Offline, local, self-hosted, cloud and federated Mandatory external AI dependencies: None

### 1\. Repository baseline

I have accessed Vimbai through the Mukandara Repository Manager and established the following repository baseline:

| Property                  | Verified value                                          |
| ------------------------- | ------------------------------------------------------- |
| Branch                    | main                                                    |
| Commit                    | 461947fda30397864fff08de38afe3f9a46d7907                |
| Latest commit description | Strengthen ledger posting and prepayment reconciliation |
| Merged pull request       | #98                                                     |

[Inspect the pinned repository commit](https://github.com/Benwellonedge28/Vimbai/commit/461947fda30397864fff08de38afe3f9a46d7907?utm_source=chatgpt.com)

The intelligence architecture must extend Vimbai's existing accounting, ledger, security and infrastructure capabilities rather than introduce competing implementations.

### 1.1 Existing architectural components

The actual `rust/Cargo.toml` confirms that Vimbai already contains numerous components relevant to native intelligence.

| Existing repository component       | Intended intelligence integration       |
| ----------------------------------- | --------------------------------------- |
| crates/common                       | Shared types and foundational contracts |
| crates/domains/analytics            | Analytical capabilities                 |
| crates/domains/automation           | Automation                              |
| crates/application/automation-hands | Application-level automation            |
| crates/domains/accounting           | Accounting knowledge and operations     |
| crates/domains/budgeting            | Budgeting                               |
| crates/domains/finance              | Financial operations                    |
| crates/domains/security             | Security policies                       |
| crates/domains/audit                | Auditing                                |
| crates/domains/compliance           | Compliance                              |
| crates/domains/taxation             | Taxation                                |
| crates/domains/workflow             | Workflow coordination                   |
| crates/platform/events              | Event integration                       |
| crates/platform/offline-sync        | Offline synchronisation                 |
| crates/platform/tenancy             | Tenant boundaries                       |
| crates/platform/access-control/rbac | Role-based access control               |
| crates/platform/access-control/abac | Attribute-based access control          |
| crates/kernel/ledger-core           | Trusted ledger invariants               |
| crates/kernel/ledger-services       | Ledger services                         |
| crates/calculations/advisory        | Advisory calculations                   |
| crates/calculations/assurance       | Assurance calculations                  |
| crates/calculations/market_risk     | Market-risk calculations                |
| crates/calculations/variance        | Variance calculations                   |

These paths are verified workspace members. Their presence does not establish that all their intended functionality is implemented.

The workspace manifest does not currently declare a dedicated intelligence crate.

Repository references:

* [Rust workspace manifest](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/Cargo.toml?utm_source=chatgpt.com)

* [Repository engineering constitution — AGENTS.md](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/AGENTS.md?utm_source=chatgpt.com)

* [Accounting crate](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/crates/domains/accounting/src/lib.rs?utm_source=chatgpt.com)

* [Trusted ledger kernel](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/crates/kernel/ledger-core/src/lib.rs?utm_source=chatgpt.com)

The repository constitution requires dependency-first development, explicit file ownership, complete file-level specifications, roadmap compliance and independent verification. Accordingly, this document is an unclaimed architectural draft, not an approved implementation contract.

### 1.2 Verified existing intelligence-related behaviour

Further inspection establishes that Vimbai already possesses some foundational intelligence mechanisms.

| Existing source                         | Verified finding                                                                                      |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| domains/analytics/src/lib.rs            | Exposes performance benchmarking                                                                      |
| domains/automation/src/lib.rs           | Exposes an automation engine, triggers, task definitions, execution and step handlers                 |
| application/automation-hands/src/lib.rs | Implements automated depreciation posting and accounting-period closure                               |
| calculations/advisory/src/lib.rs        | Exposes treasury, portfolio, contractual, auditing and household analysis                             |
| domains/accounting/src/lib.rs           | Exposes accounting standards, reconciliation, financial statements and numerous accounting operations |
| domains/security/src/lib.rs             | Exposes zero-trust data policies                                                                      |
| kernel/ledger-core/src/lib.rs           | Exposes double-entry validation, hash-chain verification and reversal validation                      |

### 1.3 Architectural issues requiring attention

The inspected source also establishes several specific integration concerns:

* The existing automation action runner uses a fixed two-action catalogue. Future intelligence integration should support extensible, authorised action registration.

* The advisory calculation crate contains helpers that substitute zero for missing or invalid monetary inputs. Intelligence must distinguish missing information from actual zero balances.

* Existing advisory interfaces use JSON values. Native reasoning should use validated, typed internal contracts without unnecessarily breaking existing public interfaces.

* Existing automation supports caller-supplied time, which is valuable for deterministic execution and should be preserved.

* The ledger kernel already owns financial integrity. Intelligence must not create a second ledger or alternative posting authority.

Relevant source references:

[Automation](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/crates/domains/automation/src/lib.rs?utm_source=chatgpt.com) · [Automation hands](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/crates/application/automation-hands/src/lib.rs?utm_source=chatgpt.com) · [Advisory calculations](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/crates/calculations/advisory/src/lib.rs?utm_source=chatgpt.com) · [Roadmap](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/docs/ROADMAP.md?utm_source=chatgpt.com)

### 2\. Institutional purpose

Vimbai Intelligence SHALL provide native computational capabilities that enable Vimbai to:

* Understand structured financial and operational information.

* Discover relationships and inconsistencies.

* Reason using evidence, mathematics and logic.

* Evaluate possible future outcomes.

* Construct feasible plans.

* Optimise resource allocation.

* Identify risks and opportunities.

* Coordinate independent components.

* Execute explicitly authorised actions.

* Verify its conclusions.

* Adapt within governed boundaries.

* Recover from supported operational failures.

* Recognise uncertainty and its own limitations.

Vimbai Intelligence SHALL NOT require generative AI, trained neural networks, external inference providers, GPUs or continuous internet connectivity.

Symbolic reasoning, statistical inference and optimisation are permitted. Some of these techniques are academically classified as classical AI, but they do not require trained AI models.

### 3\. Fundamental intelligence guarantees

| ID     | Guarantee           | Mandatory behaviour                                                   |
| ------ | ------------------- | --------------------------------------------------------------------- |
| VI-001 | Financial integrity | Never bypass ledger invariants                                        |
| VI-002 | Determinism         | Reproduce deterministic conclusions from identical execution contexts |
| VI-003 | Explainability      | Preserve the reasoning behind conclusions                             |
| VI-004 | Verifiability       | Support independent result verification                               |
| VI-005 | Sovereignty         | No mandatory external intelligence provider                           |
| VI-006 | Privacy             | Process only authorised information                                   |
| VI-007 | Isolation           | Prevent cross-tenant information leakage                              |
| VI-008 | Bounded autonomy    | Never exceed delegated authority                                      |
| VI-009 | Extensibility       | Add capabilities without redesigning the core                         |
| VI-010 | Resource awareness  | Respect dynamically allocated resource budgets                        |
| VI-011 | Uncertainty         | Distinguish facts, estimates and assumptions                          |
| VI-012 | Abstention          | Refuse unsupported conclusions                                        |
| VI-013 | Provenance          | Identify evidence and knowledge origins                               |
| VI-014 | Resilience          | Preserve essential operations during failures                         |
| VI-015 | Compatibility       | Support versioned contracts and knowledge                             |
| VI-016 | Offline operation   | Execute supported local workloads without connectivity                |
| VI-017 | Governed adaptation | Prevent unauthorised modification of rules                            |
| VI-018 | Accountability      | Record consequential decisions and actions                            |
| VI-019 | Human authority     | Preserve enforceable approval and intervention mechanisms             |
| VI-020 | Exact money         | Reuse canonical monetary arithmetic                                   |

### 4\. Target architecture

Vimbai applications

Personal · Household · Enterprise · Institutions · Government

Application intelligence orchestration

Objectives · Authorisation · Workflows · Capability discovery

Native intelligence engines

Context and evidence

Knowledge and memory

Logic and reasoning

Discovery and patterns

Mathematics and statistics

Planning and optimisation

Simulation and forecasting

Decisions and explanations

Verification and proofs

Governed adaptation

Existing authoritative domains and calculations

Accounting · Finance · Analytics · Automation · Taxation · Risk · Compliance

Trusted foundations

Ledger · Common types · Security · Access control · Tenancy

Infrastructure

Database · Events · Offline synchronisation · Worker · Local runtime · API server

### 4.1 Architectural ownership

Intelligence must be distributed throughout Vimbai, but common reasoning mechanisms must have one authoritative implementation.

The proposed intelligence crate owns general-purpose reasoning. Existing domain crates retain ownership of financial knowledge, domain rules and business operations.

Application orchestration connects them through explicit interfaces. Intelligence must not become a mandatory central service or a single point of failure.

### 4.2 Dependency direction

```text
Applications
    |
Application orchestration
    |
    +-- Intelligence engines
    +-- Existing domain capabilities
    +-- Existing automation
    +-- Authorised infrastructure adapters
            |
        Trusted foundations
```

The intelligence engine must not import API-server, Flutter, database-specific implementations or worker internals.

Foundational components must not depend on intelligence.

### 5\. Proposed comprehensive directory structure

The following is a proposed target structure, not a listing of existing files.

I propose `rust/crates/platform/intelligence/` as the initial candidate location because native intelligence is a cross-cutting platform capability rather than an individual financial domain. Its final placement requires reconciliation with the repository's dependency rules and ADR-003.

No existing crate should be replaced merely to accommodate this structure.

### 5.1 Crate root

```text
rust/crates/platform/intelligence/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── src/
│   ├── lib.rs
│   ├── core/
│   ├── contracts/
│   ├── context/
│   ├── evidence/
│   ├── knowledge/
│   ├── memory/
│   ├── reasoning/
│   ├── mathematics/
│   ├── statistics/
│   ├── discovery/
│   ├── relationships/
│   ├── temporal/
│   ├── causality/
│   ├── uncertainty/
│   ├── constraints/
│   ├── optimisation/
│   ├── forecasting/
│   ├── simulation/
│   ├── planning/
│   ├── decisions/
│   ├── adaptation/
│   ├── metacognition/
│   ├── verification/
│   ├── explanations/
│   ├── governance/
│   ├── capabilities/
│   ├── coordination/
│   ├── federation/
│   ├── resources/
│   ├── resilience/
│   ├── observability/
│   └── ports/
├── tests/
├── benches/
└── examples/
```

Every directory below is proposed. Files must only be introduced after confirming that their responsibilities are not already owned by an existing component.

### 6\. Intelligence core

```text
src/core/
├── mod.rs
├── engine.rs
├── identity.rs
├── lifecycle.rs
├── configuration.rs
├── errors.rs
├── invariants.rs
├── execution_context.rs
├── execution_mode.rs
├── result.rs
├── version.rs
└── compatibility.rs
```

| File                 | Responsibility                                                            |
| -------------------- | ------------------------------------------------------------------------- |
| engine.rs            | Coordinate native reasoning requests                                      |
| identity.rs          | Intelligence-specific identifiers using canonical shared identifier types |
| lifecycle.rs         | Initialisation, execution, suspension and shutdown                        |
| configuration.rs     | Validated runtime configuration                                           |
| errors.rs            | Typed intelligence failure classifications                                |
| invariants.rs        | Intelligence-wide correctness guarantees                                  |
| execution_context.rs | Immutable execution inputs and environmental conditions                   |
| execution_mode.rs    | Deterministic, approximate and simulation execution modes                 |
| result.rs            | Typed reasoning outcomes                                                  |
| version.rs           | Engine and reasoning-method versions                                      |
| compatibility.rs     | Version compatibility evaluation                                          |

The core must not become a global mutable singleton. Independent books and organisations must be capable of maintaining isolated execution contexts.

### 7\. Intelligence contracts

```text
src/contracts/
├── mod.rs
├── request.rs
├── response.rs
├── objective.rs
├── observation.rs
├── fact.rs
├── assumption.rs
├── hypothesis.rs
├── conclusion.rs
├── recommendation.rs
├── decision.rs
├── action.rs
├── constraint.rs
├── proof.rs
├── confidence.rs
├── capability.rs
├── schema.rs
└── validation.rs
```

These contracts establish the shared vocabulary used by every intelligence engine.

A conclusion must never be represented as an unqualified fact merely because a reasoning engine produced it.

### 7.1 Proposed knowledge classifications

```rust
pub enum KnowledgeStatus {
    Verified,
    Derived,
    Estimated,
    Probable,
    Assumed,
    Unknown,
    Contradictory,
    Unverifiable,
    Unsupported,
}
```

### 7.2 Proposed reasoning outcomes

```rust
pub enum ReasoningOutcome<T> {
    Established(T),
    Conditional(T),
    Alternatives(Vec<T>),
    InsufficientEvidence,
    ContradictoryEvidence,
    Infeasible,
    Unsupported,
    ResourceExhausted,
    Cancelled,
    Unauthorised,
}
```

These are proposed interfaces, not existing repository symbols.

The final contracts must use existing canonical identifiers, monetary types and error conventions where applicable.

### 8\. Context intelligence

```text
src/context/
├── mod.rs
├── resolver.rs
├── scope.rs
├── snapshot.rs
├── inheritance.rs
├── isolation.rs
├── freshness.rs
├── validation.rs
├── dimensions/
│   ├── mod.rs
│   ├── financial.rs
│   ├── organisational.rs
│   ├── jurisdictional.rs
│   ├── regulatory.rs
│   ├── temporal.rs
│   ├── operational.rs
│   ├── environmental.rs
│   └── resource.rs
└── composition/
    ├── mod.rs
    ├── merge.rs
    ├── precedence.rs
    └── conflicts.rs
```

Context intelligence determines which information and rules are applicable to a particular request.

It must understand the book, authorised principal, organisation, currency, accounting period, jurisdiction, applicable standards, available resources and permitted operations.

The `scope.rs` module must reference existing tenancy and book-scope contracts rather than introduce competing organisational identifiers.

Context inheritance must never expand permissions automatically.

### 9\. Evidence intelligence

```text
src/evidence/
├── mod.rs
├── record.rs
├── source.rs
├── provenance.rs
├── integrity.rs
├── quality.rs
├── freshness.rs
├── completeness.rs
├── contradiction.rs
├── corroboration.rs
├── classification.rs
├── chain.rs
├── redaction.rs
└── collection/
    ├── mod.rs
    ├── request.rs
    ├── filtering.rs
    ├── aggregation.rs
    └── validation.rs
```

Every material conclusion must identify the evidence supporting it.

Evidence intelligence SHALL detect incomplete, contradictory, stale, duplicated, corrupted or unauthorised information.

It must distinguish:

* A verified zero balance.

* A missing balance.

* An inaccessible balance.

* An estimated balance.

* An outdated balance.

* A disputed balance.

This directly addresses the risk identified in the inspected advisory calculation interfaces.

### 10\. Knowledge intelligence

```text
src/knowledge/
├── mod.rs
├── registry.rs
├── catalogue.rs
├── ontology.rs
├── vocabulary.rs
├── namespace.rs
├── versioning.rs
├── compatibility.rs
├── resolution.rs
├── precedence.rs
├── dependencies.rs
├── conflicts.rs
├── validation.rs
├── lifecycle.rs
├── packages/
│   ├── mod.rs
│   ├── manifest.rs
│   ├── loader.rs
│   ├── signature.rs
│   ├── trust.rs
│   ├── activation.rs
│   ├── revocation.rs
│   ├── rollback.rs
│   └── migration.rs
└── rules/
    ├── mod.rs
    ├── definition.rs
    ├── expression.rs
    ├── predicate.rs
    ├── evaluator.rs
    ├── priority.rs
    ├── applicability.rs
    ├── exceptions.rs
    ├── composition.rs
    └── validation.rs
```

Knowledge packages must allow Vimbai to acquire new domain knowledge without rewriting its reasoning engines.

A package must contain its identity, version, authority, jurisdiction, validity period, dependencies, rules, evidence requirements, compatibility constraints, signature and verification fixtures.

Existing accounting and taxation domains remain the authoritative owners of their respective financial semantics.

### 10.1 Knowledge package families

```text
Knowledge packages — logical catalogue
├── accounting/
│   ├── ifrs/
│   ├── ipsas/
│   └── national/
├── taxation/
│   ├── income/
│   ├── consumption/
│   ├── payroll/
│   └── cross_border/
├── economics/
├── jurisdictions/
├── industries/
├── contracts/
├── financial_instruments/
├── risk/
├── governance/
├── security/
├── sustainability/
└── operational_policies/
```

This is a logical package catalogue, not a verified physical repository location.

Knowledge packages must not become unrestricted executable extensions or prematurely introduce the developer platform deferred by ADR-006.

### 11\. Institutional memory

```text
src/memory/
├── mod.rs
├── record.rs
├── index.rs
├── retrieval.rs
├── retention.rs
├── expiration.rs
├── correction.rs
├── redaction.rs
├── consolidation.rs
├── decision_memory/
│   ├── mod.rs
│   ├── history.rs
│   ├── outcomes.rs
│   └── rationale.rs
├── operational_memory/
│   ├── mod.rs
│   ├── incidents.rs
│   ├── recoveries.rs
│   └── observations.rs
└── knowledge_memory/
    ├── mod.rs
    ├── observations.rs
    ├── confirmed_rules.rs
    └── historical_versions.rs
```

Institutional memory preserves structured knowledge, historical decisions and verified outcomes.

It must not duplicate the accounting ledger, security audit trail or authoritative business records. Memory should retain authorised references to those records wherever possible.

Retention and deletion policies must respect applicable legal obligations and organisational governance.

### 12\. Native reasoning engines

```text
src/reasoning/
├── mod.rs
├── engine.rs
├── request.rs
├── strategy.rs
├── inference.rs
├── agenda.rs
├── termination.rs
├── contradiction.rs
├── composition.rs
├── deductive/
│   ├── mod.rs
│   ├── premises.rs
│   ├── inference_rules.rs
│   └── derivation.rs
├── inductive/
│   ├── mod.rs
│   ├── observations.rs
│   ├── generalisation.rs
│   └── validation.rs
├── abductive/
│   ├── mod.rs
│   ├── hypotheses.rs
│   ├── explanations.rs
│   └── ranking.rs
├── analogical/
│   ├── mod.rs
│   ├── similarity.rs
│   ├── mapping.rs
│   └── transfer.rs
├── defeasible/
│   ├── mod.rs
│   ├── defaults.rs
│   ├── exceptions.rs
│   └── revision.rs
├── deontic/
│   ├── mod.rs
│   ├── obligations.rs
│   ├── permissions.rs
│   ├── prohibitions.rs
│   └── conflicts.rs
├── modal/
│   ├── mod.rs
│   ├── possibility.rs
│   └── necessity.rs
├── hierarchical/
│   ├── mod.rs
│   ├── decomposition.rs
│   └── aggregation.rs
└── adversarial/
    ├── mod.rs
    ├── threat_hypotheses.rs
    ├── defensive_options.rs
    └── evaluation.rs
```

### 12.1 Reasoning contracts

| Engine        | Required behaviour                                |
| ------------- | ------------------------------------------------- |
| Deductive     | Derive conclusions from validated premises        |
| Inductive     | Produce provisional generalisations               |
| Abductive     | Generate plausible explanations                   |
| Analogical    | Compare structurally similar situations           |
| Defeasible    | Revise conclusions when stronger evidence emerges |
| Deontic       | Reason about obligations and prohibitions         |
| Modal         | Evaluate necessity and possibility                |
| Hierarchical  | Reason across levels of an organisation           |
| Adversarial   | Evaluate threats and defensive alternatives       |
| Compositional | Combine independently available capabilities      |

Reasoning engines must support cancellation, termination detection, cycle detection and configurable computational budgets.

No engine may claim that a hypothesis is proven solely because it is the highest-ranked explanation.

### 13\. Mathematical intelligence

```text
src/mathematics/
├── mod.rs
├── precision.rs
├── numerical_policy.rs
├── validation.rs
├── symbolic/
│   ├── mod.rs
│   ├── expressions.rs
│   ├── simplification.rs
│   └── evaluation.rs
├── intervals/
│   ├── mod.rs
│   ├── bounds.rs
│   ├── operations.rs
│   └── propagation.rs
├── linear_algebra/
│   ├── mod.rs
│   ├── vectors.rs
│   ├── matrices.rs
│   ├── decomposition.rs
│   └── solvers.rs
├── numerical/
│   ├── mod.rs
│   ├── convergence.rs
│   ├── root_finding.rs
│   ├── integration.rs
│   └── approximation.rs
└── probability/
    ├── mod.rs
    ├── distributions.rs
    ├── conditional.rs
    ├── bayesian.rs
    └── sampling.rs
```

The mathematics layer must provide general mathematical primitives that are genuinely absent from existing calculation crates.

It must not recreate Vimbai's monetary arithmetic.

The verified workspace already declares `bigdecimal`, and the roadmap identifies canonical `Money` as the authoritative monetary representation.

### Numerical requirements

Exact monetary calculations must use canonical money types. Statistical approximations must be explicitly distinguished from posted financial amounts.

Approximate calculations must expose precision, rounding, convergence and uncertainty information. Conversion into monetary values must use the applicable canonical rounding policy.

### 14\. Statistical intelligence

```text
src/statistics/
├── mod.rs
├── descriptive/
│   ├── mod.rs
│   ├── central_tendency.rs
│   ├── dispersion.rs
│   ├── quantiles.rs
│   └── distributions.rs
├── inferential/
│   ├── mod.rs
│   ├── estimation.rs
│   ├── hypothesis_testing.rs
│   └── confidence_intervals.rs
├── regression/
│   ├── mod.rs
│   ├── linear.rs
│   ├── multiple.rs
│   └── diagnostics.rs
├── time_series/
│   ├── mod.rs
│   ├── decomposition.rs
│   ├── seasonality.rs
│   ├── smoothing.rs
│   └── autocorrelation.rs
├── streaming/
│   ├── mod.rs
│   ├── incremental.rs
│   ├── windows.rs
│   └── summaries.rs
└── validation/
    ├── mod.rs
    ├── sample_quality.rs
    ├── bias.rs
    └── assumptions.rs
```

Statistical intelligence supports financial forecasting, benchmarking, anomaly detection, economic analysis and adaptive thresholds.

Statistical estimates must never be treated as guaranteed future outcomes.

### 15\. Discovery and anomaly intelligence

```text
src/discovery/
├── mod.rs
├── engine.rs
├── findings.rs
├── ranking.rs
├── patterns/
│   ├── mod.rs
│   ├── recurring.rs
│   ├── sequential.rs
│   ├── periodic.rs
│   ├── association.rs
│   └── structural.rs
├── anomalies/
│   ├── mod.rs
│   ├── baseline.rs
│   ├── deviations.rs
│   ├── outliers.rs
│   ├── change_points.rs
│   ├── multivariate.rs
│   └── contextual.rs
└── opportunities/
    ├── mod.rs
    ├── inefficiencies.rs
    ├── redundancies.rs
    ├── resource_gaps.rs
    └── evaluation.rs
```

Discovery intelligence identifies previously unrecognised patterns and relationships.

An unusual transaction is not automatically fraudulent. An anomaly must be presented with supporting evidence, applicable thresholds and alternative explanations.

### 16\. Relationship intelligence

```text
src/relationships/
├── mod.rs
├── graph.rs
├── nodes.rs
├── edges.rs
├── traversal.rs
├── indexing.rs
├── dependency.rs
├── reachability.rs
├── cycles.rs
├── connectivity.rs
├── centrality.rs
├── clustering.rs
├── network_flow.rs
├── impact.rs
└── temporal_graph.rs
```

Relationship intelligence provides graph algorithms for analysing dependencies between accounts, entities, obligations, resources and operational components.

This graph represents reasoning relationships. It must not replace the existing authoritative storage graph.

Cross-organisation graph traversal requires explicit authorisation at every relevant boundary.

### 17\. Temporal intelligence

```text
src/temporal/
├── mod.rs
├── timeline.rs
├── intervals.rs
├── ordering.rs
├── effective_time.rs
├── recorded_time.rs
├── historical_state.rs
├── recurrence.rs
├── deadlines.rs
├── dependencies.rs
├── temporal_constraints.rs
└── consistency.rs
```

Temporal intelligence must distinguish when something occurred, when it was recorded, when a policy became effective and when an obligation becomes due.

Time must be supplied through the execution context rather than implicitly obtained inside deterministic reasoning functions.

### 18\. Causal intelligence

```text
src/causality/
├── mod.rs
├── causal_graph.rs
├── assumptions.rs
├── confounding.rs
├── interventions.rs
├── counterfactuals.rs
├── identification.rs
├── estimation.rs
├── sensitivity.rs
└── validation.rs
```

Causal intelligence evaluates potential causes and consequences.

For example, Vimbai could evaluate whether declining profitability is associated with increased costs, declining sales, currency depreciation or changes in operational capacity.

Causal conclusions require explicit identification assumptions. Correlation alone is insufficient.

### 19\. Uncertainty intelligence

```text
src/uncertainty/
├── mod.rs
├── classification.rs
├── confidence.rs
├── probability.rs
├── bounds.rs
├── propagation.rs
├── ambiguity.rs
├── sensitivity.rs
├── missing_information.rs
├── contradictory_information.rs
├── calibration.rs
└── abstention.rs
```

This component must provide a consistent representation of uncertainty across every reasoning engine.

A confidence score must identify its meaning and derivation. Arbitrary percentages must not be generated to make conclusions appear scientific.

### 20\. Constraint-solving intelligence

```text
src/constraints/
├── mod.rs
├── model.rs
├── variables.rs
├── domains.rs
├── expressions.rs
├── hard_constraints.rs
├── soft_constraints.rs
├── propagation.rs
├── feasibility.rs
├── conflicts.rs
├── solver.rs
├── certificates.rs
├── sat/
│   ├── mod.rs
│   ├── clauses.rs
│   ├── propagation.rs
│   └── search.rs
├── smt/
│   ├── mod.rs
│   ├── theories.rs
│   └── integration.rs
└── search/
    ├── mod.rs
    ├── backtracking.rs
    ├── branch_and_bound.rs
    └── pruning.rs
```

Constraint solving determines whether proposed objectives and actions are feasible.

Hard constraints include financial invariants, legal restrictions, permissions and mandatory organisational policies.

Soft constraints include preferences, target profitability and discretionary resource allocations.

A soft constraint must never override a hard constraint.

### 21\. Optimisation intelligence

```text
src/optimisation/
├── mod.rs
├── problem.rs
├── objective.rs
├── solution.rs
├── strategy.rs
├── convergence.rs
├── optimality.rs
├── linear/
│   ├── mod.rs
│   ├── model.rs
│   └── solver.rs
├── integer/
│   ├── mod.rs
│   ├── model.rs
│   └── solver.rs
├── nonlinear/
│   ├── mod.rs
│   ├── model.rs
│   └── solver.rs
├── dynamic/
│   ├── mod.rs
│   ├── states.rs
│   └── transitions.rs
├── multi_objective/
│   ├── mod.rs
│   ├── pareto.rs
│   ├── weighting.rs
│   └── tradeoffs.rs
└── allocation/
    ├── mod.rs
    ├── resources.rs
    ├── scheduling.rs
    └── distribution.rs
```

Optimisation intelligence evaluates competing objectives such as profitability, liquidity, sustainability, operational resilience and risk.

It must distinguish a proven optimal solution from a feasible solution discovered before the computational budget was exhausted.

### 22\. Forecasting intelligence

```text
src/forecasting/
├── mod.rs
├── request.rs
├── horizon.rs
├── model.rs
├── selection.rs
├── assumptions.rs
├── baseline.rs
├── trend.rs
├── seasonal.rs
├── scenario.rs
├── probabilistic.rs
├── intervals.rs
├── backtesting.rs
├── evaluation.rs
└── drift.rs
```

Forecasting engines must support interchangeable forecasting methods, configurable horizons and historical validation.

Existing domain and calculation crates must supply authoritative financial measures.

The forecasting engine must not introduce separate implementations of financial statements, taxation calculations or account balances.

### 23\. Simulation and digital twins

```text
src/simulation/
├── mod.rs
├── engine.rs
├── scenario.rs
├── state.rs
├── transition.rs
├── assumptions.rs
├── isolation.rs
├── replay.rs
├── comparison.rs
├── monte_carlo/
│   ├── mod.rs
│   ├── sampling.rs
│   ├── execution.rs
│   └── aggregation.rs
├── discrete_event/
│   ├── mod.rs
│   ├── events.rs
│   ├── queue.rs
│   └── clock.rs
├── system_dynamics/
│   ├── mod.rs
│   ├── stocks.rs
│   ├── flows.rs
│   └── feedback.rs
└── digital_twin/
    ├── mod.rs
    ├── snapshot.rs
    ├── model.rs
    ├── interventions.rs
    ├── projections.rs
    └── validation.rs
```

Simulation must operate on isolated hypothetical state.

A simulation SHALL NOT post transactions, close periods, modify actual balances or change production policies.

A simulation may produce a proposal that subsequently enters the ordinary authorised workflow.

### 24\. Planning intelligence

```text
src/planning/
├── mod.rs
├── objective.rs
├── planner.rs
├── decomposition.rs
├── dependencies.rs
├── prerequisites.rs
├── milestones.rs
├── alternatives.rs
├── scheduling.rs
├── feasibility.rs
├── contingencies.rs
├── replanning.rs
├── progress.rs
└── validation.rs
```

Planning intelligence translates authorised objectives into feasible multistage plans.

Examples include debt reduction, business expansion, resource allocation, accounting-period completion and operational recovery.

Plans must identify prerequisites, risks, assumptions, expected outcomes and conditions requiring approval.

### 25\. Decision intelligence

```text
src/decisions/
├── mod.rs
├── engine.rs
├── alternatives.rs
├── evaluation.rs
├── criteria.rs
├── preferences.rs
├── ranking.rs
├── tradeoffs.rs
├── utility.rs
├── risk.rs
├── consequences.rs
├── sensitivity.rs
├── recommendation.rs
├── abstention.rs
├── approval_requirements.rs
└── decision_record.rs
```

Decision intelligence evaluates alternatives without assuming that every problem has one universally correct solution.

### 25.1 Decision lifecycle

01

Objective submitted

02

Context and authority validated

03

Evidence collected

04

Applicable constraints resolved

05

Alternatives generated

06

Alternatives evaluated

07

Conclusion independently checked

08

Decision proposed

09

Required approval obtained

10

Existing authorised workflow executes

11

Outcome recorded and evaluated

Intelligence produces recommendations and decision evidence. Existing domain operations remain responsible for executing financial changes.

### 26\. Governed adaptation

```text
src/adaptation/
├── mod.rs
├── observations.rs
├── feedback.rs
├── outcome_evaluation.rs
├── proposals.rs
├── validation.rs
├── approval.rs
├── activation.rs
├── rollback.rs
├── drift_detection.rs
├── calibration/
│   ├── mod.rs
│   ├── thresholds.rs
│   ├── baselines.rs
│   └── parameters.rs
└── rule_discovery/
    ├── mod.rs
    ├── candidates.rs
    ├── historical_validation.rs
    ├── conflicts.rs
    └── promotion.rs
```

Adaptation allows Vimbai to improve permitted rules and parameters using verified historical observations.

It must not autonomously rewrite its Rust source code, alter ledger invariants, weaken access control or install unrestricted executable packages.

Every adaptation must be versioned, attributable, testable and reversible where technically and legally possible.

### 27\. Computational metacognition

```text
src/metacognition/
├── mod.rs
├── capability_awareness.rs
├── knowledge_awareness.rs
├── resource_awareness.rs
├── limitation_detection.rs
├── reasoning_assessment.rs
├── contradiction_review.rs
├── strategy_selection.rs
├── failure_analysis.rs
├── escalation.rs
└── self_assessment.rs
```

Metacognition means computational awareness of available knowledge, resources, reasoning capabilities and limitations.

It does not imply consciousness.

Vimbai must be able to determine when it cannot safely answer a question, when additional evidence is necessary and when a qualified human must intervene.

### 28\. Verification and proof-carrying intelligence

```text
src/verification/
├── mod.rs
├── verifier.rs
├── certificate.rs
├── proof_record.rs
├── reproducibility.rs
├── independent_check.rs
├── invariant_check.rs
├── evidence_check.rs
├── policy_check.rs
├── numerical_check.rs
├── logical/
│   ├── mod.rs
│   ├── derivation.rs
│   ├── consistency.rs
│   └── proof_check.rs
└── optimisation/
    ├── mod.rs
    ├── feasibility.rs
    ├── bounds.rs
    └── optimality.rs
```

Every consequential decision must have a verifiable evidence package.

Where mathematical proof is unavailable, Vimbai must provide the appropriate verification record rather than falsely claim formal proof.

### Decision evidence package

```text
DecisionEvidence
├── decision_identity
├── execution_context
├── objective
├── evidence_references
├── evidence_digests
├── knowledge_versions
├── policy_versions
├── applicable_constraints
├── assumptions
├── reasoning_method
├── method_version
├── intermediate_results
├── alternatives
├── uncertainty
├── verification_results
├── authorisation_reference
└── integrity_digest
```

The verifier must not simply trust the reasoning engine's assertion that its own result is correct.

### 29\. Explanation intelligence

```text
src/explanations/
├── mod.rs
├── explanation.rs
├── rationale.rs
├── evidence_links.rs
├── reasoning_trace.rs
├── alternatives.rs
├── counterfactual.rs
├── uncertainty.rs
├── limitations.rs
├── redaction.rs
├── structured_output.rs
└── templates/
    ├── mod.rs
    ├── financial.rs
    ├── operational.rs
    ├── regulatory.rs
    └── security.rs
```

Vimbai can generate meaningful explanations without a language model by using structured reasoning results, localised templates and validated domain vocabulary.

Explanations must not disclose information that the requesting principal is not authorised to access.

### 30\. Intelligence governance

```text
src/governance/
├── mod.rs
├── constitution.rs
├── policy_reference.rs
├── authority.rs
├── delegation.rs
├── autonomy.rs
├── approval.rs
├── segregation.rs
├── consent.rs
├── restrictions.rs
├── accountability.rs
├── emergency_stop.rs
├── revocation.rs
└── compliance.rs
```

Governance must integrate with existing security, identity, RBAC and ABAC authorities.

It must not introduce a second access-control system.

### 30.1 Autonomy levels

| Level | Permitted capability                          |
| ----- | --------------------------------------------- |
| A0    | Observe authorised information                |
| A1    | Analyse and explain                           |
| A2    | Recommend actions                             |
| A3    | Prepare proposals                             |
| A4    | Execute individually approved actions         |
| A5    | Execute narrowly preauthorised workflows      |
| A6    | Coordinate preauthorised multistage workflows |

No autonomy level grants unrestricted authority.

Financial posting, period closure, policy changes and other consequential operations must satisfy their existing domain and security requirements.

### 31\. Capability registration and extensibility

```text
src/capabilities/
├── mod.rs
├── descriptor.rs
├── registry.rs
├── discovery.rs
├── provider.rs
├── requirements.rs
├── dependencies.rs
├── compatibility.rs
├── selection.rs
├── composition.rs
├── validation.rs
├── availability.rs
└── lifecycle.rs
```

This is one of the most important components of Vimbai Intelligence.

The architecture must support adding new books, domains, reasoning methods, knowledge packages and financial capabilities without rewriting the intelligence engine.

### Proposed provider interface

```rust
pub trait IntelligenceCapability {
    fn descriptor(&self) -> CapabilityDescriptor;

    fn evaluate(
        &self,
        request: &ReasoningRequest,
        context: &ExecutionContext,
        budget: &mut ResourceBudget,
    ) -> Result<ReasoningResult, IntelligenceError>;
}
```

All referenced types are proposed contracts.

Capability descriptors must identify supported operations, required evidence, dependencies, resource requirements, execution modes and compatible versions.

Capabilities should initially be registered through trusted Rust application composition. Runtime executable plugins require separate architectural approval.

### Adding a new book

Existing Vimbai Intelligence

Shared reasoning engines remain unchanged

Capability registry

Personal

Existing capability adapter

Household

Existing capability adapter

Enterprise

Existing capability adapter

New book

New capability adapter

Only the new book's capability registration, applicable policies, domain adapters, knowledge and integration tests should need to be added.

Existing books must not require modification merely because another book has been introduced.

### 32\. Compositional and distributed coordination

```text
src/coordination/
├── mod.rs
├── coordinator.rs
├── request_routing.rs
├── decomposition.rs
├── dependency_graph.rs
├── execution_graph.rs
├── delegation.rs
├── aggregation.rs
├── negotiation.rs
├── conflicts.rs
├── consistency.rs
├── cancellation.rs
├── checkpoint.rs
└── completion.rs
```

The coordinator allows multiple independent capabilities to cooperate on complex objectives.

It must support parallel evaluation where safe, deterministic aggregation where required, partial results, dependency-aware scheduling and cancellation.

The coordinator must not implement a competing task scheduler. Durable scheduling and execution should integrate with existing automation and worker infrastructure.

### 33\. Federated intelligence

```text
src/federation/
├── mod.rs
├── participant.rs
├── capability_exchange.rs
├── trust_reference.rs
├── consent.rs
├── query.rs
├── response.rs
├── evidence_exchange.rs
├── verification.rs
├── aggregation.rs
├── conflict_resolution.rs
├── replay_protection.rs
├── privacy/
│   ├── mod.rs
│   ├── selective_disclosure.rs
│   ├── commitments.rs
│   ├── differential_privacy.rs
│   ├── secure_aggregation.rs
│   └── privacy_budget.rs
└── protocols/
    ├── mod.rs
    ├── negotiation.rs
    ├── versioning.rs
    ├── envelopes.rs
    └── validation.rs
```

Federated intelligence enables independently operated Vimbai installations to cooperate without surrendering organisational sovereignty.

Secure multiparty computation, homomorphic encryption and zero-knowledge proofs may become optional future capabilities after cryptographic, performance and architectural review.

Vimbai must not invent proprietary cryptographic algorithms where established reviewed mechanisms are appropriate.

### 34\. Resource intelligence

```text
src/resources/
├── mod.rs
├── profile.rs
├── budget.rs
├── admission.rs
├── accounting.rs
├── allocation.rs
├── release.rs
├── backpressure.rs
├── cancellation.rs
├── strategy_selection.rs
├── degradation.rs
├── prioritisation.rs
└── limits/
    ├── mod.rs
    ├── computation.rs
    ├── memory.rs
    ├── storage.rs
    ├── energy.rs
    ├── concurrency.rs
    └── execution_time.rs
```

No arbitrary fixed operational capacity shall become an architectural limitation.

This does not mean unlimited resource consumption. Every computation must operate under explicit, configurable and enforceable budgets.

### Hardware-adaptive execution

| Environment                 | Suitable execution strategy                 |
| --------------------------- | ------------------------------------------- |
| Resource-constrained mobile | Incremental reasoning and lightweight rules |
| Ordinary mobile             | Local analytics and bounded forecasting     |
| Desktop                     | Larger simulations and optimisation         |
| Organisational server       | Concurrent reasoning workloads              |
| Distributed infrastructure  | Parallel computation and federated analysis |

Financial correctness must not be reduced to accommodate weaker hardware. Expensive optional analysis may be deferred, approximated with disclosure or refused.

### 35\. Resilience intelligence

```text
src/resilience/
├── mod.rs
├── health.rs
├── failure_classification.rs
├── checkpoint.rs
├── resume.rs
├── retry_policy.rs
├── isolation.rs
├── fallback.rs
├── degradation.rs
├── recovery_plan.rs
├── reconciliation.rs
└── integrity_check.rs
```

Resilience intelligence enables self-diagnosis, controlled recovery and graceful degradation.

Failure of an optional reasoning capability must not prevent authorised ordinary bookkeeping.

Recovery must reuse existing infrastructure recovery mechanisms through ports rather than duplicate database or synchronisation recovery.

### 36\. Observability

```text
src/observability/
├── mod.rs
├── metrics.rs
├── events.rs
├── traces.rs
├── diagnostics.rs
├── performance.rs
├── resource_usage.rs
├── reasoning_quality.rs
├── audit_projection.rs
└── redaction.rs
```

Observability must measure execution duration, resource consumption, failure classifications, abstention rates, verification results, forecasting quality and capability availability.

Sensitive financial evidence must not be copied indiscriminately into logs.

The existing audit domain remains authoritative for audit records.

### 37\. Infrastructure ports

```text
src/ports/
├── mod.rs
├── evidence_source.rs
├── knowledge_store.rs
├── memory_store.rs
├── decision_store.rs
├── checkpoint_store.rs
├── capability_provider.rs
├── authorisation.rs
├── resource_provider.rs
├── event_publisher.rs
├── clock.rs
├── randomness.rs
├── verification_provider.rs
└── federation_transport.rs
```

Ports define infrastructure requirements without binding the intelligence engine to a particular database, transport, operating system or deployment.

The database adapter remains responsible for persistence. Existing security components remain responsible for access decisions. Existing event infrastructure remains responsible for event delivery.

### 38\. Integration with existing Vimbai components

The following are integration candidates based on verified workspace membership. Exact caller changes require further source inspection.

| Existing component                  | Required integration                             |
| ----------------------------------- | ------------------------------------------------ |
| crates/common                       | Reuse money, identifiers, dates and shared types |
| crates/domains/accounting           | Supply authoritative accounting evidence         |
| crates/domains/analytics            | Expose existing analytical capabilities          |
| crates/domains/budgeting            | Supply budgeting capabilities                    |
| crates/domains/finance              | Supply financial domain capabilities             |
| crates/domains/automation           | Execute authorised automation workflows          |
| crates/application/automation-hands | Adapt extensible action execution                |
| crates/application                  | Coordinate intelligence with domain operations   |
| crates/domains/security             | Enforce security policies                        |
| crates/domains/audit                | Preserve intelligence audit evidence             |
| crates/domains/taxation             | Supply taxation knowledge and calculations       |
| crates/domains/compliance           | Evaluate compliance obligations                  |
| crates/platform/tenancy             | Enforce organisational isolation                 |
| crates/platform/access-control/rbac | Enforce role permissions                         |
| crates/platform/access-control/abac | Enforce contextual permissions                   |
| crates/platform/events              | Deliver authorised intelligence events           |
| crates/platform/offline-sync        | Synchronise eligible intelligence records        |
| crates/adapters/database            | Persist intelligence state                       |
| crates/adapters/wire                | Integrate canonical wire representations         |
| crates/kernel/ledger-core           | Preserve ledger invariants                       |
| crates/kernel/ledger-services       | Supply authorised ledger operations              |
| apps/api-server                     | Expose authorised intelligence interfaces        |
| apps/local-runtime                  | Enable local intelligence                        |
| apps/worker                         | Execute eligible background workloads            |
| apps/sync-server                    | Support authorised synchronisation               |

### 38.1 Existing calculation crates

The verified workspace contains the following calculation families:

```text
rust/crates/calculations/
├── advisory/
├── assurance/
├── budgeting/
├── capital_valuation/
├── cost_accounting/
├── equity_payroll/
├── group_accounting/
├── ifrs/
├── market_risk/
├── performance_measures/
├── ratios_statements/
├── reporting/
├── tax/
├── tax_reporting/
├── treasury_fx/
└── variance/
```

Intelligence should discover and compose applicable existing calculations rather than reproduce them.

### 39\. Financial intelligence capabilities

Vimbai should progressively expose domain-owned intelligence capabilities for:

| Capability family  | Intended behaviour                                         |
| ------------------ | ---------------------------------------------------------- |
| Accounting         | Classification, reconciliation and inconsistency detection |
| Personal finance   | Financial health and authorised financial guidance         |
| Household finance  | Household resource and obligation analysis                 |
| Budgeting          | Budget evaluation and optimisation                         |
| Cash flow          | Liquidity forecasting and shortfall detection              |
| Treasury           | Exposure and working-capital analysis                      |
| Taxation           | Applicable obligation evaluation                           |
| Assets             | Asset utilisation and depreciation analysis                |
| Payroll            | Payroll consistency and obligation analysis                |
| Inventory          | Resource requirements and stock optimisation               |
| Auditing           | Evidence analysis and continuous verification              |
| Government finance | Budget execution and public resource analysis              |
| Economics          | Economic relationships and scenario analysis               |
| Compliance         | Policy and regulatory consistency evaluation               |
| Security           | Risk assessment and anomaly analysis                       |

These are intended capabilities, not verified current product features.

### 40\. Data ownership and logical schemas

Intelligence introduces derived information, not a replacement for authoritative financial records.

| Logical record      | Owner                      | Important fields                             |
| ------------------- | -------------------------- | -------------------------------------------- |
| Reasoning request   | Intelligence               | Identity, scope, objective, input references |
| Execution context   | Intelligence               | Snapshot, policies, versions, time           |
| Evidence reference  | Intelligence               | Source identity, digest, validity            |
| Knowledge package   | Knowledge registry         | Version, authority, dependencies             |
| Reasoning result    | Intelligence               | Conclusion, assumptions, uncertainty         |
| Decision record     | Intelligence               | Alternatives, rationale, verification        |
| Action execution    | Existing automation/domain | Authority, operation, outcome                |
| Adaptation proposal | Intelligence               | Proposed change, evidence, approval          |
| Simulation          | Intelligence               | Hypothetical state, assumptions, results     |
| Audit record        | Existing audit authority   | Actor, action, scope, evidence               |

All persisted records must be scoped to the appropriate owner, book and organisation.

Derived records must support invalidation when their underlying evidence or knowledge changes.

### 40.1 Persistence requirements

Persistence must support versioned schemas, transactional state changes, idempotency, integrity verification, retention, backup, recovery and authorised export.

No intelligence table should duplicate authoritative ledger balances.

Physical database tables, migrations and indexes must be designed after inspecting the existing storage contracts and database migration conventions.

### 41\. Concurrency and distributed execution

Intelligence must support concurrent workloads without compromising financial consistency.

| Concern                | Required behaviour                            |
| ---------------------- | --------------------------------------------- |
| Concurrent reasoning   | Isolated immutable input snapshots            |
| Shared knowledge       | Version-pinned read access                    |
| Policy updates         | Atomic activation of new versions             |
| Concurrent adaptations | Conflict detection and controlled activation  |
| Duplicate requests     | Idempotency and request identity              |
| Worker interruption    | Durable checkpoint and eligible resumption    |
| Distributed execution  | Explicit coordination and result verification |
| Stale decisions        | Revalidation before consequential execution   |
| Resource contention    | Admission control and backpressure            |
| Cancellation           | Cooperative cancellation and resource release |

A decision calculated against an old ledger state must not automatically execute against a changed ledger state.

The application must revalidate relevant assumptions, authority and financial preconditions before execution.

### 42\. Security and threat model

| Threat                       | Required mitigation                                 |
| ---------------------------- | --------------------------------------------------- |
| Malicious knowledge package  | Signature, schema and trust validation              |
| Rule injection               | Restricted declarative expressions                  |
| Evidence manipulation        | Provenance and integrity verification               |
| Cross-tenant leakage         | Scoped access and isolated execution                |
| Resource exhaustion          | Enforceable computational budgets                   |
| Privilege escalation         | Existing RBAC, ABAC and zero-trust enforcement      |
| Replay attacks               | Request identity and replay protection              |
| Stale authorisation          | Revalidation before execution                       |
| Unauthorised adaptation      | Approval and immutable version history              |
| Fraudulent reasoning results | Independent verification                            |
| Sensitive explanations       | Permission-aware redaction                          |
| Federated data poisoning     | Evidence validation and participant trust controls  |
| Confused-deputy attacks      | Explicit delegated authority                        |
| Dependency compromise        | Reviewed dependencies and supply-chain verification |

Intelligence must never possess unrestricted access to all Vimbai data merely because it performs analysis.

### 43\. Offline-first behaviour

Vimbai Intelligence must support local execution without mandatory remote services.

Offline installations must retain authorised knowledge packages, applicable policies, reasoning engines and local evidence.

When external information is unavailable, Vimbai must disclose the limitation and avoid pretending that cached information is current.

Offline execution of consequential actions must follow existing offline authorisation rules. Reconnection must not cause duplicate financial operations.

### 44\. Monetisation integration

Intelligence is a system-wide capability, but access to optional financial analysis can be governed by the applicable book's commercial entitlements.

Based on the previously established Personal policy:

| Capability                      | Personal Basic           |
| ------------------------------- | ------------------------ |
| Ledger integrity verification   | Available                |
| Essential security intelligence | Available                |
| Data validation                 | Available                |
| Essential recovery              | Available                |
| Budgeting intelligence          | Paid                     |
| Financial analysis              | Paid                     |
| Advanced forecasting            | Proposed paid capability |
| Advanced simulation             | Proposed paid capability |
| Advanced optimisation           | Proposed paid capability |

Commercial restrictions must never disable fundamental accounting correctness, security, data integrity or essential recovery.

Entitlements must be evaluated through the applicable monetisation architecture rather than hardcoded into reasoning algorithms.

### 45\. Error model

```text
IntelligenceError
├── InvalidRequest
├── InvalidContext
├── Unauthorised
├── CapabilityUnavailable
├── UnsupportedOperation
├── InsufficientEvidence
├── ContradictoryEvidence
├── StaleEvidence
├── KnowledgeUnavailable
├── KnowledgeConflict
├── InvalidKnowledgePackage
├── ConstraintViolation
├── InfeasibleObjective
├── NumericalFailure
├── VerificationFailure
├── ResourceExhausted
├── DeadlineExceeded
├── Cancelled
├── DependencyUnavailable
├── VersionIncompatible
├── PersistenceFailure
└── IntegrityViolation
```

| Error category       | Required response                                               |
| -------------------- | --------------------------------------------------------------- |
| Missing evidence     | Request evidence or abstain                                     |
| Unauthorised         | Refuse without disclosing protected information                 |
| Contradiction        | Preserve conflicting evidence and avoid unsupported conclusions |
| Infeasibility        | Explain conflicting constraints                                 |
| Resource exhaustion  | Return an explicitly incomplete result or defer                 |
| Verification failure | Block consequential execution                                   |
| Persistence failure  | Preserve atomicity and recover through the authoritative store  |
| Integrity violation  | Isolate affected state and initiate authorised investigation    |

Only transient failures should be automatically retried.

### 46\. Testing directory

```text
tests/
├── support/
│   ├── mod.rs
│   ├── fixtures.rs
│   ├── evidence.rs
│   ├── contexts.rs
│   └── capabilities.rs
├── contracts/
│   ├── request_validation.rs
│   ├── result_semantics.rs
│   └── version_compatibility.rs
├── reasoning/
│   ├── deductive.rs
│   ├── inductive.rs
│   ├── abductive.rs
│   ├── contradictory_evidence.rs
│   └── termination.rs
├── mathematics/
│   ├── precision.rs
│   ├── numerical_bounds.rs
│   └── reproducibility.rs
├── knowledge/
│   ├── package_validation.rs
│   ├── activation.rs
│   ├── revocation.rs
│   └── rollback.rs
├── security/
│   ├── tenant_isolation.rs
│   ├── unauthorised_evidence.rs
│   ├── rule_injection.rs
│   ├── replay_protection.rs
│   └── privilege_escalation.rs
├── decisions/
│   ├── approval_enforcement.rs
│   ├── stale_decision.rs
│   ├── proof_verification.rs
│   └── abstention.rs
├── concurrency/
│   ├── parallel_reasoning.rs
│   ├── knowledge_activation.rs
│   └── duplicate_requests.rs
├── resilience/
│   ├── interrupted_execution.rs
│   ├── resource_exhaustion.rs
│   ├── dependency_failure.rs
│   └── checkpoint_recovery.rs
├── simulation/
│   ├── state_isolation.rs
│   └── reproducible_scenarios.rs
├── federation/
│   ├── participant_authority.rs
│   ├── evidence_validation.rs
│   └── privacy_boundaries.rs
└── integration/
    ├── accounting.rs
    ├── ledger_integrity.rs
    ├── automation.rs
    ├── local_runtime.rs
    ├── book_extensibility.rs
    └── offline_operation.rs
```

The nested test structure must be connected through valid Cargo test entry points or module declarations. Merely placing Rust files under nested test directories does not guarantee Cargo executes them.

### 46.1 Mandatory acceptance tests

| Proposed test                                | Property established               |
| -------------------------------------------- | ---------------------------------- |
| identical_context_reproduces_conclusion      | Deterministic reasoning            |
| missing_amount_is_not_zero                   | Evidence correctness               |
| unauthorised_book_evidence_is_rejected       | Book isolation                     |
| cross_tenant_reasoning_is_denied             | Tenant isolation                   |
| simulation_cannot_modify_ledger              | Hypothetical-state isolation       |
| invalid_proof_blocks_execution               | Independent verification           |
| stale_decision_requires_revalidation         | Concurrency safety                 |
| revoked_authority_blocks_action              | Authorisation freshness            |
| new_book_does_not_modify_existing_engines    | Extensibility                      |
| interrupted_reasoning_releases_resources     | Resource safety                    |
| knowledge_rollback_restores_previous_version | Governed adaptation                |
| intelligence_failure_preserves_bookkeeping   | Failure isolation                  |
| offline_reasoning_requires_no_network        | Offline independence               |
| unentitled_analysis_cannot_execute           | Commercial entitlement enforcement |
| essential_security_ignores_commercial_tier   | Fundamental security availability  |

### 47\. Benchmarking

```text
benches/
├── reasoning.rs
├── evidence_resolution.rs
├── knowledge_lookup.rs
├── graph_traversal.rs
├── constraint_solving.rs
├── optimisation.rs
├── forecasting.rs
├── simulation.rs
├── concurrent_execution.rs
├── memory_consumption.rs
└── resource_degradation.rs
```

Benchmarking must establish measured performance rather than invent supported capacities.

Performance targets should derive from hardware profiles, deployment requirements and measured workloads.

### 48\. Canonical design documentation

Following the repository's verified documentation authority under `docs/architecture/`, I propose the following documentation hierarchy.

```text
docs/architecture/intelligence/
├── README.md
├── MASTER-DESIGN.md
├── INTELLIGENCE-CONSTITUTION.md
├── REPOSITORY-EVIDENCE.md
├── DEPENDENCY-MAP.md
├── IMPLEMENTATION-SEQUENCE.md
├── READINESS-ASSESSMENT.md
├── FILE-REGISTER.md
├── core/
├── contracts/
├── context/
├── evidence/
├── knowledge/
├── memory/
├── reasoning/
├── mathematics/
├── statistics/
├── discovery/
├── relationships/
├── temporal/
├── causality/
├── uncertainty/
├── constraints/
├── optimisation/
├── forecasting/
├── simulation/
├── planning/
├── decisions/
├── adaptation/
├── metacognition/
├── verification/
├── explanations/
├── governance/
├── capabilities/
├── coordination/
├── federation/
├── resources/
├── resilience/
├── observability/
├── ports/
├── integrations/
├── security/
├── persistence/
├── migration/
└── verification-programme/
```

Each distinct implementation work package must have an authoritative specification identifying every affected file.

For example:

```text
docs/architecture/intelligence/reasoning/
├── README.md
├── engine.rs.md
├── request.rs.md
├── strategy.rs.md
├── inference.rs.md
├── deductive/
│   ├── README.md
│   ├── premises.rs.md
│   ├── inference_rules.rs.md
│   └── derivation.rs.md
└── abductive/
    ├── README.md
    ├── hypotheses.rs.md
    ├── explanations.rs.md
    └── ranking.rs.md
```

This documentation mirroring convention is a proposal requiring reconciliation with the existing design-document hierarchy.

Every file-level specification must address the applicable requirements in sections 13–14 of the verified `AGENTS.md`, including exact paths, responsibilities, dependencies, interfaces, invariants, error behaviour, security, resources, migration, integration, verification and acceptance criteria.

### 49\. Dependency-first implementation programme

VI-P0

Repository discovery

Complete source, architecture, ADR and ownership reconciliation.

VI-P1

Foundational contracts

Core types, errors, context, resource budgets and ports.

VI-P2

Evidence and knowledge

Validated evidence, provenance and versioned rules.

VI-P3

Native reasoning

Logic, inference, uncertainty and explanations.

VI-P4

Mathematical intelligence

Statistics, graphs, constraints and optimisation.

VI-P5

Predictive intelligence

Forecasting, simulation and causal analysis.

VI-P6

Decision intelligence

Planning, alternatives, verification and governance.

VI-P7

Domain integration

Accounting, analytics, automation and book capabilities.

VI-P8

Governed adaptation

Institutional memory, feedback and metacognition.

VI-P9

Distributed intelligence

Coordination, federation and privacy-preserving computation.

VI-P10

Production verification

Security, resilience, performance and end-to-end conformance.

These are proposed intelligence work packages, not replacements for the existing Vimbai P0–P11 roadmap.

Implementation eligibility must be reconciled with the accepted roadmap before runtime changes are introduced.

### 50\. Migration strategy

Existing Vimbai installations must continue operating without requiring intelligence activation.

Migration should initially introduce read-only reasoning capabilities and versioned contracts. Persistence and optional execution capabilities should follow after compatibility and security verification.

Existing financial records must remain unchanged.

The introduction of intelligence must not require:

* Reposting historical transactions.

* Rebuilding the ledger.

* Replacing existing books.

* Changing monetary precision.

* Migrating to a mandatory cloud service.

* Installing an AI model.

* Rewriting existing financial calculators.

Any necessary schema migration must follow the existing database authority and preserve recoverability.

### 51\. Intelligence maturity framework

| Level | Intelligence maturity                                   |
| ----- | ------------------------------------------------------- |
| I0    | Recording                                               |
| I1    | Rule-based validation                                   |
| I2    | Contextual understanding                                |
| I3    | Diagnostic reasoning                                    |
| I4    | Predictive reasoning                                    |
| I5    | Prescriptive reasoning                                  |
| I6    | Governed autonomous execution                           |
| I7    | Governed adaptation                                     |
| I8    | Federated intelligence                                  |
| I9    | Self-managing and independently verifiable intelligence |

Intelligence maturity must remain separate from Vimbai's D0–D7 engineering readiness framework.

A component may possess sophisticated reasoning capabilities while remaining insufficiently verified for production.

### 52\. Definition of completion

Vimbai Intelligence must not be declared complete until its approved scope satisfies the following conditions.

Acceptance checklist

0/16

Repository evidence and architectural decisions reconciled

Every implementation file has an authoritative specification

No duplicate accounting, ledger or security authorities

Canonical monetary arithmetic preserved

Reasoning contracts independently verified

Knowledge packages validated and versioned

Tenant and book isolation demonstrated

Offline execution demonstrated

Resource budgets and cancellation verified

Consequential actions independently authorised

New books supported without core redesign

Simulation cannot modify authoritative records

Concurrency and recovery tests pass

Existing Vimbai regression tests pass

Repository preflight and required checks pass

Implementation readiness independently reviewed

Interactive review checklist. Checking an item here does not constitute repository verification.

### 53\. Repository verification status and outstanding work

The design is grounded in the actual pinned repository, but the repository discovery is not yet exhaustive.

| Verification                                   | Status                                              |
| ---------------------------------------------- | --------------------------------------------------- |
| Repository access                              | Verified                                            |
| Main commit                                    | Verified                                            |
| Rust workspace membership                      | Verified                                            |
| Root engineering constitution                  | Retrieved; further detailed reconciliation required |
| Roadmap                                        | Partially inspected                                 |
| Accounting crate public module structure       | Verified                                            |
| Ledger-core public module structure            | Verified                                            |
| Security crate public module structure         | Verified                                            |
| Analytics crate entry point                    | Verified                                            |
| Automation crate entry point                   | Verified                                            |
| Automation action runner                       | Inspected                                           |
| Advisory calculation entry point               | Inspected                                           |
| Complete recursive repository inventory        | Outstanding                                         |
| Applicable nested AGENTS.md files              | Outstanding                                         |
| All architectural decisions                    | Outstanding                                         |
| Open PRs and overlapping work claims           | Outstanding                                         |
| Complete source and test inspection            | Outstanding                                         |
| Individual file-level implementation contracts | Outstanding                                         |
| D4 certification                               | Not established                                     |
| Implementation                                 | Not performed                                       |
| Repository modifications                       | None                                                |

The Repository Manager rejected an initial bulk read because of its output budget. I recovered by reading individual files, but that does not establish complete repository coverage.

The proposed crate location, new directory structure, intelligence contracts, autonomy levels and implementation phases are architectural proposals I made for this design. They are not existing repository decisions.

This document should therefore serve as the master architectural draft, with detailed repository reconciliation and file-level specifications required before implementation.

### 54\. Final architectural mandate

Vimbai Intelligence SHALL be:

Native. Sovereign. Distributed. Deterministic where required. Adaptive where permitted. Mathematically governed. Evidence-driven. Independently verifiable. Resource-aware. Offline-capable. Secure by design. Extensible without fundamental redesign.

Its intelligence must enhance Vimbai without compromising the trusted financial infrastructure beneath it.

Vimbai should be capable of understanding structured information, discovering relationships, anticipating consequences, constructing solutions, evaluating decisions, protecting itself and recovering from failures — without mandatory dependence on artificial intelligence models or external intelligence providers.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/intelligence/INTELLIGENCE-DESIGN.md:94](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/intelligence/INTELLIGENCE-DESIGN.md#L94).

Observed source: Pinned master assigns financial integrity to the existing ledger kernel, not derived Intelligence findings.

Required boundary: A recommendation descriptor carries source cut, evidence class and completeness separately from any independently established financial effect. The Intelligence report does not authorize, post or move money.

**File-specific proposed acceptance (NotRun):** Two mock derived financial findings show the same recommendation label; one references complete source observations and the other explicitly incomplete source data. Preserve the distinct evidence status and do not label either a posted transaction.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns explainable derived findings and recommendations.

## Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

## Invariants

Revision 42 source observation at 2187ba166dcc (blob c267a194f9514a33a0174e0cff6738d8d637766f): Directory is design-only at this commit.
Proposed protected behavior: Expose source cut, rule version, evidence class and reason. A recommendation cannot make a ledger, payment or access decision or broaden collection scope.

## Integration

```text
authorized source evidence and policy cut
   ↓
explainable derived findings and recommendations
   ↓
authorized scoped readers and projections
```

## Scalability

No semantic limit is imposed on eligible datasets, rows or editions. Apply explicit work and privacy budgets.

## Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

## Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

## Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

## Serialization

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

## Testing

Proposed acceptance IDs AR04, AR11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

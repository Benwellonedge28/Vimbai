# Accounting design reconciliation — normative amendment

Baseline: `52af7233644e0a6cd5dc25a01d3f62e918fb094b`, original blob `45404e67b84fb97a78f2ea72f032278400e48935`.

This amendment is intended to be merged into the existing ACCOUNTING-DESIGN.md. It is not a replacement for the original. All existing requirements remain unless explicitly superseded by the authority boundaries below. Proposed interfaces must be checked against existing workspace contracts before implementation.

## Authority Boundaries

Accounting owns recognition, derecognition, classification, measurement policy, posting intent, reconciliation, consolidation and statement semantics. Use common types, calculations engines, regulatory requirements and ledger services; originating domains retain operational facts. Reject competing authoritative balances or accounting decisions outside the domain.

## Consumer Independence

Accept any authorized caller, including sibling domains, through versioned commands, queries and events. Use neutral fact envelopes and injected evidence ports; never dispatch on consumer identity or industry. Test a previously unknown consumer without modifying accounting.

## Common Reuse

Use authoritative money, currency, units, identifiers, classifications, standards and time types. Inventory existing common APIs before adding any adapter; adapters may translate but not redefine semantics. Reject duplicate primitives and lossy monetary conversions.

## Calculations Reuse

Select calculation capability, inputs, policy and accounting interpretation. Delegate depreciation, discounting, allocation, valuation, actuarial, statistical, FX and aggregation algorithms to their authoritative shared owner. Missing capability is an explicit dependency gap. Compare invocation receipts and verify no parallel reusable formula implementation.

## Economic Facts

Accept immutable fact identifiers, revisions, effective times, evidence references, scope and typed quantities. Validate provenance and completeness; deduplicate by scope and fact revision; distinguish corrections from retries. Unknown fact schema or missing evidence yields explicit unsupported or pending outcome.

## Accounting Principles

Apply recognition, derecognition, measurement, classification, presentation, materiality and faithful representation. Resolve applicable framework and policy before treatment; preserve reasons and evidence. Test conflicting principles and unsupported treatments without silent defaults.

## Accounting Policies

Version policies with effective intervals, scope, precedence, exceptions, approvals and transition rules. Resolve conflicts deterministically or return indeterminate; retain historical versions. Replay historical decisions using their original policy references.

## Accounting Treatments

Cover accruals, deferrals, inventory, assets, revenue, tax, payroll, equity, leases, instruments, impairment, insurance, pensions, agriculture, extraction, environmental obligations, hyperinflation, digital assets, public sector, nonprofit, joint arrangements and Islamic finance. Use neutral facts and framework-specific treatment definitions; delegate operational facts and reusable computation. Maintain a feature-to-treatment-to-test mapping; unsupported treatments fail explicitly.

## Accounting Lifecycle

Track received, validated, evaluated, prepared, authorized, committed and reported states. Support pending, deferred, rejected, failed, reversed and superseded outcomes; only ledger receipts establish commitment. Inject failures at each transition and verify retry safety.

## Accounting Standards

Apply versioned IFRS, IPSAS, national and extensible frameworks. Reuse common standards definitions and regulatory rules; own interpretation and treatment application only. Verify framework applicability and effective dates; do not claim compliance without evidence.

## Continuous Accounting

Provide statements at any supported instant without mandatory close. Use consistent ledger revision and explicit pending adjustments; formal close is governance, not a calculation prerequisite. Verify reports before and after close and during concurrent posting.

## Temporal Accounting

Distinguish effective, recording, knowledge and reporting time. Use authoritative calendar and time primitives; preserve historical revisions and distinguish forecasts from actuals. Test late facts, backdated corrections and as-known-at queries.

## Parallel Accounting

Apply multiple frameworks and cash, accrual or modified bases to shared facts. Isolate policy contexts and ledger scopes; link alternative treatments without double counting. Reconcile each framework independently and test cross-framework isolation.

## Accounting Dimensions

Support extensible dimensions, entities, currencies, funds and jurisdictions. Resolve dimension definitions and hierarchies from authoritative references; enforce policy-driven resource budgets. Test unknown dimensions, hierarchy changes and scoped aggregation.

## Financial Statements

Own statement semantics, comparative periods, classifications, disclosures and restatements. Read consistent ledger snapshots; delegate reusable arithmetic and presentation delivery. Reconcile statement totals to ledger evidence and identify incomplete data.

## Consolidation

Own consolidation scope, eliminations, non-controlling interests and acquisition accounting. Consume authoritative ownership and entity facts; apply versioned translation and valuation policies. Test reciprocal eliminations, ownership changes and consolidated reconciliation.

## Ledger Integration

Construct accounting posting intents and interpret receipts. Ledger services execute operations; ledger core owns invariants, commitments and authoritative balances. Test duplicate requests, rejected postings and ambiguous commit recovery.

## Decision Traceability

Record fact, evidence, policy, framework, calculation and ledger references for each decision. Retain versions and assumptions; expose authorized explanations without leaking sensitive evidence. Reproduce a decision from its recorded dependencies.

## Extensibility

Support versioned treatment, policy, statement and disclosure packages. Validate extension schemas and capabilities; forbid bypass of authorization or ledger validation. Load a new treatment without consumer-specific changes and reject incompatible versions.

## Dependency Rules

Maintain an acyclic dependency graph with accounting independent of concrete consumers. Use existing neutral contracts or composition-root injection; do not create duplicate shared abstractions. Check Cargo dependency graph and semantic duplication during CI.

## Security

Enforce scope, evidence access and accounting approval requirements. Delegate identity, authorization and cryptography to authoritative services; fail closed on missing authorization. Test cross-book access, revoked permissions and unauthorized posting.

## Recovery

Recover accounting decisions and pending intents without duplicate effects. Use runtime and persistence guarantees, durable correlation and ledger receipt lookup; never assume timeout means failure. Inject crash before and after commitment and verify reconciliation.

## Scalability

Support local, offline and distributed workloads with bounded resource use. Use pagination, streaming, backpressure and policy-driven budgets; delegate scheduling and concurrency infrastructure. Test large datasets, concurrent requests and explicit resource exhaustion.

## Feature Preservation

Retain every original accounting capability or migrate it to its authoritative owner. Maintain per-file and per-public-interface migration mapping with compatibility and regression evidence. No deletion without verified replacement or explicit approved retirement.

## Migration

Reconcile existing crate in place rather than introduce a second engine. Inventory original design and source, classify ownership, migrate incrementally, reconcile consumers and remove duplicates only after parity. Verify old and new results and rollback compatibility.

## Verification

Verify determinism, policy replay, ownership, security, accounting correctness and recovery. Use unit, integration, property, concurrency and failure-injection tests with authoritative fixtures. Require recorded test results; design alone is not implementation evidence.

## Production Acceptance

Require all ownership, compatibility, correctness and operational gates before production readiness. Track unresolved dependency gaps and standards coverage; prohibit fabricated data and placeholder success. Release only after feature parity, verified tests and reviewed migration evidence.



## Batch 002 — advanced accounting reconciliation

All following specifications are normative design proposals subject to repository reconciliation. They extend rather than replace existing features. No new shared engine or consumer-specific adapter is authorized.

| Specification | Accounting responsibility | Reused capabilities |
|---|---|---|
| [ACCOUNTING-INVARIANTS](docs/ACCOUNTING-INVARIANTS.md) | Accounting-specific consistency across recognition, measurement, classification and statement mapping | ledger integrity and common exact money |
| [ACCOUNTING-ASSERTIONS](docs/ACCOUNTING-ASSERTIONS.md) | Existence, completeness, rights, obligations, accuracy, valuation, cutoff and classification assertions | audit evidence and domain facts |
| [ACCOUNTING-SIMULATION](docs/ACCOUNTING-SIMULATION.md) | Isolated hypothetical treatments and branches | runtime isolation, calculations and ledger read snapshots |
| [ACCOUNTING-FINALITY](docs/ACCOUNTING-FINALITY.md) | Accounting decision and reporting finality | ledger commitment, workflow approval and security |
| [ACCOUNTING-TRANSFORMATIONS](docs/ACCOUNTING-TRANSFORMATIONS.md) | Framework and basis transformations and treatment equivalence | common standards and calculations |
| [POLICY-TRANSITIONS](docs/POLICY-TRANSITIONS.md) | Effective-dated framework and policy changes | standards, regulatory requirements and workflow |
| [POLICY-SIMULATION](docs/POLICY-SIMULATION.md) | Compare candidate policies against pinned baseline | ACCOUNTING-SIMULATION and calculations |
| [ACCOUNTING-JUDGMENTS](docs/ACCOUNTING-JUDGMENTS.md) | Professional accounting judgments and alternatives | identity, workflow and evidence storage |
| [ACCOUNTING-ESTIMATES](docs/ACCOUNTING-ESTIMATES.md) | Estimate selection and revisions | statistics, actuarial, valuation and calculations |
| [MEASUREMENT-UNCERTAINTY](docs/MEASUREMENT-UNCERTAINTY.md) | Uncertainty treatment and disclosure semantics | valuation, statistics and risk calculations |
| [MATERIALITY](docs/MATERIALITY.md) | Contextual accounting materiality judgments | common money, calculations and governance approvals |
| [SUBSEQUENT-EVENTS](docs/SUBSEQUENT-EVENTS.md) | Adjusting versus non-adjusting event treatment | domain facts, calendar and workflow |
| [GOING-CONCERN](docs/GOING-CONCERN.md) | Accounting basis and disclosure assessment | risk, finance, forecasts and workflow |
| [ADVANCED-CONSOLIDATION](docs/ADVANCED-CONSOLIDATION.md) | Group accounting, control, equity method and eliminations | ownership facts, currency, calculations and ledger services |
| [INFORMATION-QUALITY](docs/INFORMATION-QUALITY.md) | Relevance, faithful representation, comparability, verifiability, timeliness and understandability | audit, reporting and evidence services |
| [STATEMENT-DEFINITIONS](docs/STATEMENT-DEFINITIONS.md) | Extensible statement semantics and schedules | reporting rendering, common classifications and calculations |
| [ACCOUNTING-AUTOMATION](docs/ACCOUNTING-AUTOMATION.md) | Semantic triggers for accrual, reversal, allocation, recognition, remeasurement and reconciliation | automation scheduler, runtime and ledger services |
| [ACCOUNTING-INTEROPERABILITY](docs/ACCOUNTING-INTEROPERABILITY.md) | Consumer-neutral versioned accounting contracts and capability negotiation | integrations, bindings, transport and offline sync |
| [ACCOUNTING-PORTABILITY](docs/ACCOUNTING-PORTABILITY.md) | Accounting meaning during migration | integrations, data migration, documents and ledger services |
| [ACCOUNTING-OBSERVABILITY](docs/ACCOUNTING-OBSERVABILITY.md) | Accounting semantic indicators | monitoring, tracing and runtime |
| [ACCOUNTING-DEPENDENCIES](docs/ACCOUNTING-DEPENDENCIES.md) | Semantic dependency graph of facts, treatments and statement lines | runtime graph execution and storage |
| [IMPACT-ANALYSIS](docs/IMPACT-ANALYSIS.md) | Consequences of correction, policy or evidence changes | ACCOUNTING-DEPENDENCIES, simulation and calculations |
| [INCREMENTAL-ACCOUNTING](docs/INCREMENTAL-ACCOUNTING.md) | Semantic invalidation and incremental evaluation | runtime, cache, ledger snapshots and calculations |
| [COMPUTATIONAL-EFFICIENCY](docs/COMPUTATIONAL-EFFICIENCY.md) | Accounting workload decomposition and semantic reuse | runtime scheduling, cache, streaming and calculation engines |
| [ACCOUNTING-GOVERNANCE](docs/ACCOUNTING-GOVERNANCE.md) | Accounting policy, judgment, exception and adjustment approval semantics | identity, security, access control and workflow |
| [ACCOUNTING-CERTIFICATION](docs/ACCOUNTING-CERTIFICATION.md) | Statement certification semantics and scope | identity, workflow, cryptographic signing and documents |


## Batch 003 — additional accounting perspectives

All perspectives share one accounting engine. Dimensions are configurable and may overlap; aggregation must declare scope and avoid double counting. Distributed processing delegates consensus, replication, transport and synchronization to their owners.

| Capability | Accounting scope | Dependency authority | Acceptance |
|---|---|---|---|
| [PROJECT-ACCOUNTING-DESIGN](docs/project_accounting/PROJECT-ACCOUNTING-DESIGN.md) | Project lifecycle, nested scopes, multiple entities and funding sources | project facts, ownership and ledger snapshots | Project hierarchy changes must not rewrite historical attribution |
| [PROJECT-RECOGNITION](docs/project_accounting/PROJECT-RECOGNITION.md) | Recognize project assets, liabilities, revenue and expenses under effective policies | contract and project evidence | Unapproved milestone alone cannot establish revenue |
| [PROJECT-MEASUREMENT](docs/project_accounting/PROJECT-MEASUREMENT.md) | Select measurement basis, currency and estimate revisions | calculations, valuation and currency | Missing valuation returns pending evidence |
| [PROJECT-WORK-IN-PROGRESS](docs/project_accounting/PROJECT-WORK-IN-PROGRESS.md) | Classify eligible unfinished work, capitalization, impairment and completion transfers | costing and operational progress | Completion transfers carrying value once without duplicate expense |
| [PROJECT-CONTRACT-ACCOUNTING](docs/project_accounting/PROJECT-CONTRACT-ACCOUNTING.md) | Determine performance obligations, contract assets and liabilities and recognition timing | contracts, invoicing and calculations | Billing alone does not establish earned revenue |
| [PROJECT-FUNDING](docs/project_accounting/PROJECT-FUNDING.md) | Treat grants, contributions, restrictions and funding conditions | funding agreements and regulatory facts | Restricted funding is not automatically unrestricted income |
| [PROJECT-PROFITABILITY](docs/project_accounting/PROJECT-PROFITABILITY.md) | Attribute recognized revenue, expenses and shared costs to project dimensions | costing, calculations and ledger queries | Project totals reconcile to authorized statement scope without double counting |
| [PROJECT-CONSOLIDATION](docs/project_accounting/PROJECT-CONSOLIDATION.md) | Aggregate project scopes, eliminate internal transfers when applicable | ownership, calculations and ledger snapshots | Overlapping project membership cannot inflate totals |
| [PROJECT-FINANCIAL-STATEMENTS](docs/project_accounting/PROJECT-FINANCIAL-STATEMENTS.md) | Define project position, performance, cash flow and commitments views | reporting and ledger queries | Unrecognized commitments are separately identified |
| [PRODUCT-ACCOUNTING-DESIGN](docs/product_accounting/PRODUCT-ACCOUNTING-DESIGN.md) | Goods, services, subscriptions, digital products, commodities and bundles across configurable granularity | catalogue, inventory, manufacturing and costing | New product type requires no consumer-specific engine |
| [PRODUCT-RECOGNITION](docs/product_accounting/PRODUCT-RECOGNITION.md) | Recognize sales, inventory, returns, warranties and obligations | sales, inventory and contract facts | Return creates appropriate refund and recovery treatment without duplicate revenue |
| [PRODUCT-MEASUREMENT](docs/product_accounting/PRODUCT-MEASUREMENT.md) | Select inventory and other measurement bases, currency and valuation treatment | valuation, calculations and costing | Unsupported valuation basis fails explicitly |
| [PRODUCT-LIFECYCLE-ACCOUNTING](docs/product_accounting/PRODUCT-LIFECYCLE-ACCOUNTING.md) | Research, development, production, sale, retirement and disposal treatments | catalogue, assets and manufacturing | Research expense cannot be capitalized merely because a product exists |
| [PRODUCT-REVENUE](docs/product_accounting/PRODUCT-REVENUE.md) | Recognize bundled, subscription and service revenue and deferred amounts | contracts, invoicing and calculations | Advance billing remains deferred where performance is outstanding |
| [PRODUCT-COST-TREATMENT](docs/product_accounting/PRODUCT-COST-TREATMENT.md) | Apply authoritative cost allocations, joint costs and cost of sales to raw materials, WIP and finished goods | costing, manufacturing and inventory | Inventory transfer does not duplicate cost of sales |
| [PRODUCT-PROFITABILITY](docs/product_accounting/PRODUCT-PROFITABILITY.md) | Attribute recognized revenue and costs across product dimensions | costing, ledger queries and calculations | Portfolio totals reconcile without counting variants twice |
| [PRODUCT-IMPAIRMENT](docs/product_accounting/PRODUCT-IMPAIRMENT.md) | Apply write-down, reversal and impairment recognition policies | valuation and inventory facts | Reversal respects applicable carrying amount ceiling |
| [PRODUCT-FINANCIAL-STATEMENTS](docs/product_accounting/PRODUCT-FINANCIAL-STATEMENTS.md) | Define product performance, position and lifecycle schedules | reporting and ledger queries | Unallocated amounts remain visible rather than silently assigned |
| [DISTRIBUTED-ACCOUNTING-DESIGN](docs/distributed_accounting/DISTRIBUTED-ACCOUNTING-DESIGN.md) | Node-independent treatment across devices, branches and organizations | runtime, sync, ledger and security | Identical pinned facts and policies yield identical decisions |
| [DISTRIBUTED-ACCOUNTING-CONTRACT](docs/distributed_accounting/DISTRIBUTED-ACCOUNTING-CONTRACT.md) | Carry scope, fact identity, policy version, evidence and commitment receipt through neutral interfaces | common types, ledger and integrations | Unknown consumer can submit valid facts without registration in accounting code |
| [DISTRIBUTED-POLICIES](docs/distributed_accounting/DISTRIBUTED-POLICIES.md) | Pin effective policy versions and reject unauthorized or stale activation | policy governance, sync and security | Disconnected node cannot silently activate conflicting policy |
| [DISTRIBUTED-CONSISTENCY](docs/distributed_accounting/DISTRIBUTED-CONSISTENCY.md) | Define accounting completeness and consistency of authorized read cuts | ledger snapshots and runtime | Partitioned read cannot claim globally complete totals |
| [DISTRIBUTED-FINALITY](docs/distributed_accounting/DISTRIBUTED-FINALITY.md) | Distinguish local proposal, synchronized fact, committed posting and certified statement | ledger receipts and workflow | Sync acknowledgment alone never proves ledger commitment |
| [DISTRIBUTED-RECONCILIATION](docs/distributed_accounting/DISTRIBUTED-RECONCILIATION.md) | Compare scoped facts, intents and authoritative receipts; propose adjustments | ledger services and sync | Duplicate delivery does not create duplicate adjustment |
| [DISTRIBUTED-CONSOLIDATION](docs/distributed_accounting/DISTRIBUTED-CONSOLIDATION.md) | Combine authorized entity snapshots with elimination and currency policies | ownership, calculations and ledger | Missing entity snapshot marks group result incomplete |
| [DISTRIBUTED-SNAPSHOTS](docs/distributed_accounting/DISTRIBUTED-SNAPSHOTS.md) | Pin reporting cutoff, knowledge time, policy and ledger read versions | ledger and runtime | Mixed incompatible snapshots rejected or explicitly qualified |
| [DISTRIBUTED-RECOVERY](docs/distributed_accounting/DISTRIBUTED-RECOVERY.md) | Resume interrupted treatments by reconciling intent and receipt | runtime and ledger services | Crash after commit before acknowledgment cannot repost |
| [OFFLINE-ACCOUNTING](docs/distributed_accounting/OFFLINE-ACCOUNTING.md) | Evaluate within locally authorized scope and disclose stale evidence | offline sync, security and ledger | Offline proposal remains provisional absent authoritative receipt |
| [FEDERATED-ACCOUNTING](docs/distributed_accounting/FEDERATED-ACCOUNTING.md) | Exchange permitted accounting facts and aggregate evidence across independent entities | integrations, identity and security | Unauthorized cross-entity detail never enters consolidation |
| [ACCOUNTING-DATA-SOVEREIGNTY](docs/distributed_accounting/ACCOUNTING-DATA-SOVEREIGNTY.md) | Apply permitted accounting scope and disclose unavailable data | regulatory, security and tenancy | Prohibited transfer is blocked by authoritative enforcement |
| [DISTRIBUTED-VERIFICATION](docs/distributed_accounting/DISTRIBUTED-VERIFICATION.md) | Test partitions, retries, reordered facts, stale policies, recovery and incomplete reports | runtime test harness and ledger | Partition healing reconciles without duplicate postings |
| [CONTRACT-ACCOUNTING](docs/accounting_perspectives/CONTRACT-ACCOUNTING.md) | Performance obligations, contract balances and modifications | contracts and invoicing | Modification preserves prior treatment history |
| [PROGRAMME-ACCOUNTING](docs/accounting_perspectives/PROGRAMME-ACCOUNTING.md) | Programme-level attribution across projects | programme and project facts | Overlapping membership is not double counted |
| [FUND-ACCOUNTING](docs/accounting_perspectives/FUND-ACCOUNTING.md) | Restricted and unrestricted fund treatment | fund governance and regulatory facts | Restricted resources remain separately presented |
| [GRANT-ACCOUNTING](docs/accounting_perspectives/GRANT-ACCOUNTING.md) | Conditions, recognition, deferred balances and clawbacks | grant agreements and regulatory facts | Unmet conditions remain visible |
| [SERVICE-ACCOUNTING](docs/accounting_perspectives/SERVICE-ACCOUNTING.md) | Service delivery, deferred revenue and obligations | service and contract facts | Incomplete performance is not automatically recognized |
| [DEPARTMENTAL-ACCOUNTING](docs/accounting_perspectives/DEPARTMENTAL-ACCOUNTING.md) | Departmental attribution and shared expense treatment | organizational facts and costing | Unallocated expense remains visible |
| [BRANCH-ACCOUNTING](docs/accounting_perspectives/BRANCH-ACCOUNTING.md) | Branch positions, transfers and reconciliation | organization and ledger | Internal transfers eliminated only in applicable scope |
| [SEGMENT-ACCOUNTING](docs/accounting_perspectives/SEGMENT-ACCOUNTING.md) | Segment definitions and disclosure reconciliation | organizational facts and regulatory | Segment totals reconcile to entity totals |
| [RESPONSIBILITY-ACCOUNTING](docs/accounting_perspectives/RESPONSIBILITY-ACCOUNTING.md) | Attribution to accountable scopes and controllability classification | identity, organization and budgeting | Responsibility changes preserve historical attribution |
| [INTERCOMPANY-ACCOUNTING](docs/accounting_perspectives/INTERCOMPANY-ACCOUNTING.md) | Reciprocal balances and elimination treatments | ownership and ledger | Unmatched reciprocal balances remain exceptions |
| [JOINT-VENTURE-ACCOUNTING](docs/accounting_perspectives/JOINT-VENTURE-ACCOUNTING.md) | Joint operation and equity method treatments | ownership, contracts and calculations | Classification follows rights and obligations, not label |
| [ACTIVITY-BASED-ACCOUNTING](docs/accounting_perspectives/ACTIVITY-BASED-ACCOUNTING.md) | Apply calculated activity cost allocations to accounting treatments | costing and calculations | Allocation results reconcile to source amounts |
| [LIFECYCLE-ACCOUNTING](docs/accounting_perspectives/LIFECYCLE-ACCOUNTING.md) | Recognition through acquisition, use and retirement | assets and operational facts | Retirement derecognizes only eligible carrying amounts |
| [PORTFOLIO-ACCOUNTING](docs/accounting_perspectives/PORTFOLIO-ACCOUNTING.md) | Portfolio attribution, valuation and performance treatment | investment, valuation and calculations | Overlapping portfolios do not inflate entity totals |
| [VALUE-CHAIN-ACCOUNTING](docs/accounting_perspectives/VALUE-CHAIN-ACCOUNTING.md) | Financial attribution across stages and entities | logistics, costing and contracts | External and internal flows distinguished |
| [ENVIRONMENTAL-ACCOUNTING](docs/accounting_perspectives/ENVIRONMENTAL-ACCOUNTING.md) | Environmental assets, obligations and financial disclosures | environmental domain and regulatory | Physical emissions are not automatically monetary liabilities |
| [SOCIAL-ACCOUNTING](docs/accounting_perspectives/SOCIAL-ACCOUNTING.md) | Financial and nonfinancial social disclosures with evidence | domain facts and regulatory | Nonmonetary measures remain distinct from money |
| [MANAGEMENT-ACCOUNTING](docs/accounting_perspectives/MANAGEMENT-ACCOUNTING.md) | Internal accounting views, variance interpretation and decision support | budgeting, costing, analytics and calculations | Management views never mutate statutory ledger by themselves |


## Batch 004 — Universal domain conformance

All authorized existing, external and future producers use the same accounting semantics. The 20 profiles and seven cross-cutting specifications in `docs/universal_domains/` are normative design supplements, not separate engines or consumer allowlists. Unsupported treatments fail explicitly; resource limits are policy-governed. No new crate or upstream duplicate is authorized.


## Batch 005
Repository tree, Cargo manifest and public module surface verified at commit 2d52888d0b9532e0b9586e251aad44dc9bfca575. See docs/reconciliation/ for evidence and pending review gates. Original design merge and source body review remain pending.


## Batch 006
18 source openings reviewed at pinned commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. See `docs/reconciliation/SOURCE-RECONCILIATION-REGISTER.md` under accounting for evidence, preservation requirements and acceptance tests. No new competing engines; verify upstream contracts before implementation. Full source review and original master merge remain pending.

## Batch 007
All 44 Rust files now have preliminary source inspection (including lib.rs). Apply the four new reconciliation specifications; full bodies and upstream contracts remain pending. Historical corrections require versioned migration.


## Batch 008 — upstream design-only reconciliation
Baseline: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Design-only upstream review; no Common or Calculations Rust files read. No upstream changes authorized.
Common owns generic shared mathematics; Calculations may own only admitted unique cross-domain pure compositions. Accounting owns accounting decisions and treatments. Missing upstream APIs block implementation; no duplicate fallback. See four new reconciliation documents.


## Batch 009 controlling clarification
Common Economic Events owns universal event representation; Accounting owns accounting interpretation only. Common Valuation owns generic economic measurement capabilities; Accounting selects the accounting basis. Calculations candidates require admission evidence. No upstream Rust implementation used. See reconciliation/SPECIALIST-COMMON-AUTHORITY.md, CALCULATIONS-ADMISSION-RECONCILIATION.md and ACCOUNTING-EVENT-BOUNDARY.md under accounting/docs/.


## Batch 010
All 17 Common designs now have preliminary coverage. See reconciliation/REMAINING-COMMON-SPECIALIST-AUTHORITY.md and MEASUREMENT-EVIDENCE-BOUNDARY.md for ten additional design boundaries. Full design and API verification remain pending; no Common or Calculations Rust source was used.


## Batch 011
See accounting/docs/reconciliation/CALCULATIONS-ACCOUNTING-MIGRATION-BOUNDARY.md (relative to domains). Revision 8 controls; no residual Calculations model certified. Design-only evidence; canonical API availability and migration parity remain open.


## Batch 012
Ledger authority and tax/reporting boundaries refined; see docs/reconciliation/LEDGER-AUTHORITY-RECONCILIATION.md and TAX-REPORTING-AUTHORITY-RECONCILIATION.md under accounting. Design excerpts only; no implementation or repository changes.


## Batch 013
Eight domain design excerpts reconciled provisionally. See `docs/reconciliation/ASSET-LIABILITY-EQUITY-BOUNDARY.md` and `docs/reconciliation/PAYROLL-TAX-TRADE-BOUNDARY.md` relative to accounting. Accounting owns accounting semantics; domain evidence remains authoritative at source. No Common or Calculations Rust source used. Full review and migration verification pending.


## Batch 014 — operational and financial domain boundaries

Eight design excerpts reconciled provisionally. See `docs/reconciliation/OPERATIONAL-ACCOUNTING-BOUNDARY.md` and `docs/reconciliation/FINANCIAL-OPERATIONS-BOUNDARY.md` relative to accounting. Preserve operational authorities; Accounting owns financial treatment. No implementation or migration certified.


## Batch 015 — specialist economic domains
Eight domain design openings reviewed at `2d52888d0b9532e0b9586e251aad44dc9bfca575`: insurance, pensions, risk, finance, partnerships, npo, budgeting and environmental. See the two new boundary documents. Domain operations remain external; Accounting owns recognition and treatment. No upstream source changes; full contract verification pending.


## Batch 016
Eight preliminary domain design reviews: reporting, audit, analytics, compliance, catalogue, transport, logistics, maintenance. See ASSURANCE-REPORTING-BOUNDARY.md and COMMERCIAL-OPERATIONS-BOUNDARY.md. Full contracts and migration verification pending. No upstream implementation changes.


## Batch 017
Five commercial domain design openings reconciled; see COMMERCIAL-TRANSACTION-AUTHORITY.md and CROSS-DOMAIN-RECOGNITION-IDENTITY.md. 37 domain designs preliminarily inspected. No Common or Calculations Rust read; no repository writes. Original master merge and full contract verification pending.


## Batch 018
Platform and distributed execution boundaries: see PLATFORM-AUTHORITY-RECONCILIATION.md and DISTRIBUTED-EXECUTION-ACCEPTANCE.md under accounting/docs/reconciliation/. Six preliminary design reviews; Regulatory and access-control locations unresolved. No upstream changes.


## Batch 019
Regulatory root and hyphenated Access Control location verified. See reconciliation/REGULATORY-ACCESS-AUTHORITY.md and UNIVERSAL-ACCOUNTING-INTERFACE-SPECIFICATION.md for binding boundary proposals and logical interfaces; actual upstream signatures remain unverified. No Common or Calculations source inspection or modification.


## Batch 020
Proposed implementation module architecture and 44-file preservation matrix added under docs/reconciliation/. All migration gates remain open pending full source and caller verification. No Rust changes.


## Batch 021
Added 21 proposed individual foundation file contracts and eight dependency verification gates. No executable verification or upstream API certification claimed.


## Batch 022
Added 22 proposed file contracts across statements, perspectives, execution, extensions and compatibility. These supplement the 21 foundation contracts. No upstream signatures certified; no implementation or repository changes.


Batch 023: added 20 acceptance scenarios and six migration evidence work packages. All gates remain unexecuted; full source/caller inspection and upstream contract resolution are outstanding.


## Batch 024
Four Accounting source files inspected more deeply (one complete, three partial); see SOURCE-LEVEL-RECONCILIATION-024 and SOURCE-REGRESSION-FIXTURES-024. Sixteen proposed regression fixtures; no executable tests or repository changes.


## Batch 025
Four partial accounting source inspections; 18 proposed regression fixtures. See SOURCE-LEVEL-RECONCILIATION-025 and SOURCE-REGRESSION-FIXTURES-025. Correct legacy defects through controlled migration; no upstream implementation changes.


## Batch 026
Recognition, accrual, depreciation and bad-debt source excerpts reconciled; 19 regression specifications added. See SOURCE-LEVEL-RECONCILIATION-026.md and SOURCE-REGRESSION-FIXTURES-026.md. Full source/caller and upstream contract verification remain open.


## Batch 027
Impairment, tax, payroll and equity source reconciliation: see SOURCE-LEVEL-RECONCILIATION-027.md and SOURCE-REGRESSION-FIXTURES-027.md. Preserve valid legacy capabilities; require authoritative evidence and explicit migration of defects.


## Batch 028
Fund, tax ledger and FX source reconciliation: preserve opening versus current positions, use typed tax treatment, explicit currency precision and authoritative rate/balance evidence. See SOURCE-LEVEL-RECONCILIATION-028.md and SOURCE-REGRESSION-FIXTURES-028.md. Twenty proposed regression scenarios; partial source inspection only.


## Batch 029
Opening balances, suspense, stock adjustments and expenses: see SOURCE-LEVEL-RECONCILIATION-029.md and SOURCE-REGRESSION-FIXTURES-029.md. Twenty-two proposed regression scenarios; partial source inspection only. No upstream Rust inspection or repository writes.


Batch 030: currency conversion, exchange classification and cash-flow reconciliation; 20 additional regression specifications. See SOURCE-LEVEL-RECONCILIATION-030 and SOURCE-REGRESSION-FIXTURES-030. No implementation or test execution.


## Batch 031
Receivables, payables, bank reconciliation and bookkeeping: see SOURCE-LEVEL-RECONCILIATION-031 and SOURCE-REGRESSION-FIXTURES-031. Preserve capabilities; correct legacy defects through versioned migration. 22 proposed fixtures; not executed.


## Batch 032
Standards, IFRS reports, chart and fiscal closure reconciled in docs/reconciliation/SOURCE-LEVEL-RECONCILIATION-032.md; 22 proposed regression fixtures. Preserve historical outputs, require evidence, configurable fiscal intervals and statement definitions. No implementation or test execution.


## Batch 033
Trading, measures, search and continuous progress reconciled in SOURCE-LEVEL-RECONCILIATION-033.md and SOURCE-REGRESSION-FIXTURES-033.md. Preserve historical outputs; delegate calendar, generic arithmetic and search mechanics; require scoped complete snapshots. 40/44 deeper excerpt reviews, 221 specified scenarios. No execution or upstream Rust inspection.


## Batch 034
Tax determination delegated to Taxation; universal operation identity and durable receipt binding through ledger authorities; preserve public interfaces and historical behavior. See reconciliation 034 and 22 regression specifications. All 44 source files have deeper excerpt coverage, not full audit. 243 scenarios specified, none executed.


## Batch 035
Detailed account lifecycle and posting helper reconciliation; 22 additional regression specifications (265 cumulative). See LEDGER-EXECUTION-DETAILED-035.md and LEDGER-EXECUTION-FIXTURES-035.md. Full posting body and adapter guarantees remain unverified.


## Batch 036
Detailed ledger read, exact validation, historical hash and tax treatment reconciliation; 24 additional regression specifications. See docs/reconciliation/LEDGER-EXECUTION-DETAILED-036.md and LEDGER-EXECUTION-FIXTURES-036.md. No upstream changes or executed tests.


## Batch 037
Offsets 25001–35000 reconciled; preserve protected recovery and purpose resolution, verify atomic preconditions and companion writes, generalize operation identity. See LEDGER-EXECUTION-DETAILED-037.md and LEDGER-EXECUTION-FIXTURES-037.md. 24 scenarios specified, not executed.


## Batch 038

Preserve specialized receipt effects, protected append, draft isolation and atomic promotion, indexed posting reads and settlement recognition. Require extensible commitment contracts, scoped lookup, complete snapshot semantics and authoritative carrying evidence. See reconciliation documents 038. 24 new unexecuted regression specifications.


## Batch 039
Reversal integrity, snapshot pagination, returns and vendor bill reconciliation: see LEDGER-EXECUTION-DETAILED-039.md and LEDGER-EXECUTION-FIXTURES-039.md under docs/reconciliation. 24 new unexecuted regression specifications; cumulative 361. No upstream Rust inspection or repository writes.


## Batch 040
Subsidiary balances, historical assets, correction identity, chain completeness and snapshot report reconciliation: see LEDGER-EXECUTION-DETAILED-040.md and LEDGER-EXECUTION-FIXTURES-040.md. 24 additional unexecuted regression specifications. No upstream authority changes.


## Batch 041
General ledger, trial balance and inventory snapshot reconciliation; preserve exact balances, delegate ledger aggregation, require complete snapshots and distinguish unavailable quantities from zero. See LEDGER-EXECUTION-DETAILED-041.md and LEDGER-EXECUTION-FIXTURES-041.md. 24 new unexecuted scenarios.


Batch 042: statement signed-class semantics, existing unclosed-profit preservation, cash flow policy and historical cash scope; 24 proposed regression fixtures. See reconciliation/LEDGER-EXECUTION-DETAILED-042.md.


Batch 043: cash flow classification, historical reconciliation and regression preservation. See docs/reconciliation/LEDGER-EXECUTION-DETAILED-043.md and LEDGER-EXECUTION-FIXTURES-043.md. 24 new unexecuted scenarios; cumulative 457. No upstream Rust inspection or repository writes.


## Batch 044
Existing regression definitions reconciled; 24 acceptance scenarios added. Preserve exact amounts, draft isolation, settlement, period cutoffs and book isolation; correct ageing and historical asset evidence. See LEDGER-EXECUTION-DETAILED-044.md and LEDGER-EXECUTION-FIXTURES-044.md. Tests not executed.


## Batch 045
Preserve canonical journal lines, indexed account relationships and exact validation; correct signed statement omissions and inventory evidence completeness. See LEDGER-EXECUTION-DETAILED-045.md and LEDGER-EXECUTION-FIXTURES-045.md in docs/reconciliation. 24 new specified scenarios, not executed. Subsidiary journal EOF reached; ledger inspection continues.


## Batch 046
General ledger regression preservation and snapshot equivalence; 24 new specified scenarios (529 cumulative). See LEDGER-EXECUTION-DETAILED-046.md and LEDGER-EXECUTION-FIXTURES-046.md. No implementation or upstream changes; tests not executed.


## Batch 047
Ledger EOF reached; preserve immutable history, scoped account identity and legacy verification; replace consumer-specific reference checks with universal operation and recognition identity. See LEDGER-EXECUTION-DETAILED-047 and LEDGER-EXECUTION-FIXTURES-047 (24 new specifications; 553 cumulative). Adapter verification and master consolidation pending.


## Batch 048
Accrual, expense and revenue source reconciliation: preserve protected receipts and reversal evidence; require atomic or recoverable commitment, allocation conservation and complete scoped reads. See SOURCE-LEVEL-RECONCILIATION-048 and SOURCE-REGRESSION-FIXTURES-048. 24 new unexecuted scenarios.


## Batch 049
Accrual reversal evidence, prepayment precision, stable revenue recognition identity and conditional expense tax treatment reconciled. See SOURCE-LEVEL-RECONCILIATION-049.md and SOURCE-REGRESSION-FIXTURES-049.md. 24 new proposed scenarios; no implementation or test execution.


## Batch 050
Preserve verified prepayment evidence and original receipts; separate payment and coverage dates; generalise precision and recognition identity. Expenses and revenue source EOF reached. See reconciliation 050 and 24 unexecuted fixtures.


## Batch 051
Prepayment atomicity, release evidence, FX settlement and revaluation reconciliation: see `docs/reconciliation/SOURCE-LEVEL-RECONCILIATION-051.md` and corresponding fixtures. 24 additional proposed scenarios; no upstream changes.


## Batch 052
See reconciliation SOURCE-LEVEL-RECONCILIATION-052 and SOURCE-REGRESSION-FIXTURES-052: verified release versus reservation, settlement conservation, canonical obligation identity and cross-source deduplication. 24 new unexecuted scenarios; no upstream changes.


## Batch 053
Preserve interrupted prepayment discovery and verified recovery; separate metadata repair from financial correction. Bind FX settlement to canonical obligation identity and disclose overpayment and incomplete evidence. See SOURCE-LEVEL-RECONCILIATION-053 and SOURCE-REGRESSION-FIXTURES-053.


## Batch 054
Preserve evidence-bound register preview and paginated recovery; distinguish proposed bank matches from verified evidence; require interval snapshots and exact currency provenance. See SOURCE-LEVEL-RECONCILIATION-054.md and SOURCE-REGRESSION-FIXTURES-054.md. 24 new unexecuted scenarios; 721 cumulative.


## Batch 055
Preserve atomic register restoration, original receipt replay, deterministic opening identity and exact reconciliation residuals. Separate arithmetic agreement from verified matching and completeness. See SOURCE-LEVEL-RECONCILIATION-055.md and SOURCE-REGRESSION-FIXTURES-055.md. 24 additional unexecuted scenarios; cumulative 745.


### Batch 056
Preserve exact accrual reversal, prepayment allocation, atomic opening receipts and reconciliation diagnostics. Require obligation-scoped identity, explicit opening evidence states and snapshot-bound reconciliation. See SOURCE-LEVEL-RECONCILIATION-056.md and SOURCE-REGRESSION-FIXTURES-056.md.


Batch 057: preserve opening and prepayment validation; bind suspense clearing to authoritative unresolved item and remaining balance, with atomic allocation and equivalent retry recovery. See SOURCE-LEVEL-RECONCILIATION-057.md and SOURCE-REGRESSION-FIXTURES-057.md.


## Batch 058
Suspense correction derives from verified effects; impairment and write-off use scoped exposure, allowance and revision evidence. Preserve exact arithmetic, delta adjustments and historical receipts. See SOURCE-LEVEL-RECONCILIATION-058 and SOURCE-REGRESSION-FIXTURES-058 (24 unexecuted scenarios).


## Batch 059
Suspense, bad debt and doubtful debt EOF milestones; item-bound clearing, stable claim identity, zero allowance release, no-change outcomes and revision-based assessment. See reconciliation 059 and 24 proposed fixtures. Cumulative scenarios: 841.


Batch 060: settlement identity, credit-only positions, consistent snapshots and cash metadata/financial balance separation. See SOURCE-LEVEL-RECONCILIATION-060.md and SOURCE-REGRESSION-FIXTURES-060.md. 24 proposed fixtures; no implementation or execution claim.


Batch 061: cashbook lifecycle, atomic commitment, credit-only counterparties and snapshot completeness; see SOURCE-LEVEL-RECONCILIATION-061.md and SOURCE-REGRESSION-FIXTURES-061.md. 889 cumulative unexecuted scenarios.


## Batch 062
Historical interval opening, settlement evidence and atomic reconciliation certification: see docs/reconciliation/SOURCE-LEVEL-RECONCILIATION-062.md and SOURCE-REGRESSION-FIXTURES-062.md. 24 new unexecuted scenarios; no upstream or repository changes.


## Batch 063
See docs/reconciliation/SOURCE-LEVEL-RECONCILIATION-063.md and SOURCE-REGRESSION-FIXTURES-063.md. Preserve exact ageing, require unambiguous fact resolution, snapshot-bound reconciliation and distinct actual/expected/variance semantics. 24 additional unexecuted scenarios.


## Batch 064
Facts, cash positions and period governance reconciled in SOURCE-LEVEL-RECONCILIATION-064.md; 24 unexecuted regression specifications. Preserve rehearsal and settlement semantics, require authoritative historical positions, explicit currency denomination and revision-bound period decisions. No upstream changes.


## Batch 065
Cashbook repeated reversal defect confirmed by existing test; replace with receipt-bound idempotency. Preserve exact FX, rehearsal and period reopening. Generalise compound/noncash facts and noncontiguous period governance. See SOURCE-LEVEL-RECONCILIATION-065.md and SOURCE-REGRESSION-FIXTURES-065.md (24 unexecuted scenarios).


## Batch 066
See docs/reconciliation/SOURCE-LEVEL-RECONCILIATION-066.md and SOURCE-REGRESSION-FIXTURES-066.md. Preserve simulation, currency grouping, query compatibility and period history; require authoritative historical positions, extensible treatment and revision-bound lifecycle decisions. 24 new unexecuted fixtures. Cashbook and periods reached EOF.


## Batch 067
Recognition identity before reevaluation; fund projections from complete committed evidence; exact statement integrity distinct from rounding; ratios without denominator floors. See SOURCE-LEVEL-RECONCILIATION-067.md and SOURCE-REGRESSION-FIXTURES-067.md. 24 new unexecuted scenarios.


## Batch 068
Entity and equity facts remain upstream-owned; preserve exact capital, stable dimensions, complete ownership snapshots, explicit patch semantics and validated allocation evidence. Balance sheet EOF; company and departments continue at 11501. See SOURCE-LEVEL-RECONCILIATION-068.md and SOURCE-REGRESSION-FIXTURES-068.md (24 unexecuted scenarios).


## Batch 069
Capital recognition, approved allocation evidence and reciprocal intercompany elimination reconciled in SOURCE-LEVEL-RECONCILIATION-069.md. 24 new unexecuted regression specifications; 1081 cumulative. Preserve upstream ownership and receipt boundaries.


## Batch 070
Dividend entitlement and settlement evidence, immutable allocation runs, internal dimensional billing, intercompany filtering. See reconciliation 070 and 24 unexecuted fixtures. Accounting owns treatment; Taxation, Ownership, Costing and ledger authorities remain independent.


## Batch 071
Equity roll-forward, historical share-class and reserve snapshots, dimensional interval and cache identity, revision-bound statement certification. See SOURCE-LEVEL-RECONCILIATION-071.md and SOURCE-REGRESSION-FIXTURES-071.md. 24 additional unexecuted scenarios.


## Batch 072
Capital and dividend history, exact dimensional comparison, and versioned standards configuration reconciled. See SOURCE-LEVEL-RECONCILIATION-072.md and SOURCE-REGRESSION-FIXTURES-072.md. 24 new unexecuted scenarios; 1153 cumulative.


## Batch 073
Policy revision history, atomic configuration transitions, authoritative equity evidence and typed budget variance reconciled. See SOURCE-LEVEL-RECONCILIATION-073.md and SOURCE-REGRESSION-FIXTURES-073.md. 24 new unexecuted scenarios; company accounting EOF. Standards and departments remain in progress.


## Batch 074
Compliance assessments require evidence and immutable revision history; currency resolution fails explicitly rather than defaulting USD; chart roles and templates are extensible; departmental undefined ratios and allocation supersession are corrected. See SOURCE-LEVEL-RECONCILIATION-074.md and SOURCE-REGRESSION-FIXTURES-074.md. 24 new unexecuted scenarios; cumulative 1201.


## Batch 075
Preserve signed closing effects and non-destructive chart provisioning; require versioned compliance evidence, complete account discovery, atomic uniqueness, fiscal interval snapshots and receipt-bound closing recovery. See SOURCE-LEVEL-RECONCILIATION-075.md and SOURCE-REGRESSION-FIXTURES-075.md. 24 new unexecuted scenarios; cumulative 1225.


## Batch 076
Preserve stable account identity and scoped extensible roles, immutable policy revisions and exact closing transfers. Separate closing movements from operating performance; require explicit integrity evidence. See SOURCE-LEVEL-RECONCILIATION-076.md and SOURCE-REGRESSION-FIXTURES-076.md. 24 proposed fixtures; not executed.


## Batch 077
Closing and cash-flow reconciliation: preserve exact amounts, scoped idempotency, immutable closing revisions, authoritative cash snapshots and explicit investment/forecast semantics. See SOURCE-LEVEL-RECONCILIATION-077.md and SOURCE-REGRESSION-FIXTURES-077.md. 24 new unexecuted scenarios; cumulative 1273.


## Batch 078
Cash flow EOF; depreciation and stock adjustment receipt, identity, precision and recovery reconciliation. See SOURCE-LEVEL-RECONCILIATION-078.md and SOURCE-REGRESSION-FIXTURES-078.md. 24 new unexecuted scenarios; 1297 cumulative reported.


## Batch 079
See docs/reconciliation/SOURCE-LEVEL-RECONCILIATION-079.md and SOURCE-REGRESSION-FIXTURES-079.md. Preserve verified depreciation receipts, exact batch totals, stable inventory occurrence identities and extensible payroll obligations. Stock adjustments reached EOF; 24 additional unexecuted scenarios (1,321 cumulative).


### Batch 080
Depreciation, payroll and tax reconciliation: verified outcome, exact totals, beneficiary obligations, scoped tax evidence and complete retrieval. See SOURCE-LEVEL-RECONCILIATION-080.md and SOURCE-REGRESSION-FIXTURES-080.md. 24 unexecuted scenarios; cumulative 1345. Tax EOF milestone.


## Batch 081

- depreciation.rs, blob 8ec58c8f229b71fc9bf9186a4fcfa673663b2f91, 24501–29335 EOF: preserve single-row posting, missing-role refusal, asset name enrichment and outstanding-charge report. Replace legacy repeat refusal with equivalent retry outcome; never infer commitment from link alone. Asset names are display metadata, not recognition identity.
- payroll.rs, blob 077e60047c87a447f5d664bfcf186f88b59ad704, 18001–23000: exact 11000 cost, 7050 staff payable, 3950 third-party payable. Preserve aggregate and detailed obligations; notes are not beneficiary evidence. Valid zero net pay requires authoritative payroll evidence, not blanket refusal. Next 23001.
- tax_ledger.rs, blob 6dd7bab7151b1687656b7060d1582df4a88effe6, 5001–10000: running starts zero and excludes opening, while buckets include opening. Bind all rows to one snapshot and include opening in running. First tax name/rate per account loses identities; preserve tax-specific obligation allocations, currency and jurisdiction. Posted status alone is not verified evidence. Use Ledger Services for complete ordered movement queries, not another ledger. Next 10001.
- taxes.rs, blob d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d, 5001–10000: tax expense provisioning scans 6900..7000; gross revenue plus tax expense is not universal treatment. Require authorised account provisioning and agent/principal treatment. Date checks allow day 31 regardless of month; delegate declared Common calendar. Rule list 500 and filter_map may hide invalid records; require complete versioned rule evidence. Traversal returns on visiting nodes, relying on save validation; reject cycles and missing dependencies on evaluation too. Taxation owns rule evaluation; Regulatory owns applicable requirements; Accounting consumes authoritative obligation facts and determines treatment. Next 10001.

No upstream Rust inspected or modified. No implementation or tests executed. Proposed contracts require verification against actual interfaces before migration.

24 new unexecuted regression specifications; cumulative reported 1369.


## Batch 082
Payroll and trading account reached EOF; tax ledger and taxes continue at offset 15001. Preserve exact trading and payroll treatment, authoritative tax settlement, extensible statutory applicability and immutable policy evidence. See source reconciliation and 24 unexecuted fixtures 082. Cumulative scenarios: 1393.


## Batch 083
Tax settlement revision binding, immutable tax rule references, fund-account binding and protected reconciliation. See detailed reconciliation and 24 regression specifications in docs/reconciliation. No upstream implementation changes.


## Batch 084
Tax jurisdiction independence, receipt-first settlement recovery and evidence-based bank reconciliation. See SOURCE-LEVEL-RECONCILIATION-084.md and SOURCE-REGRESSION-FIXTURES-084.md. 24 new unexecuted scenarios; cumulative 1441. EOF milestones unchanged at 35/44.


## Batch 085
Capital movements independent of profitability; immutable statement revisions; evidenced tax applicability and settlement. See SOURCE-LEVEL-RECONCILIATION-085 and SOURCE-REGRESSION-FIXTURES-085. Three source ranges reviewed; 24 new unexecuted scenarios. Next offsets: bookkeeping 20001, taxes 30001, tax_ledger 30001.


## Batch 086
Control account consistent signed movements, compound tax dependency and pure evaluation boundaries, distinct tax obligation identity. Tax ledger EOF; next taxes 35001, bookkeeping 25001. 24 new unexecuted scenarios; 1489 cumulative. See reconciliation batch 086.


## Batch 087
Account-specific cash movements, contra conservation, shared configurable ageing and exact tax split preservation. See reconciliation 087 and its 24 unexecuted fixtures. Taxation owns statutory determination; Accounting owns treatment; Common owns reusable primitives. Ageing EOF; bookkeeping next 30001; taxes next 40001.

## Batch 088
Preserve incomplete-record evidence, historical tax revisions and evidence-based exchange classification. See reconciliation 088 and 24 unexecuted regression specifications. No new EOF milestones.


## Batch 089
# Batch 089 — source reconciliation
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575.

- bookkeeping.rs, blob 983a9285e96cae8dc042f0d7b786034143fca058, characters 35001–40000; next 40001. Tests explicitly expect unchanged capital despite contributions and withdrawals, pre-movement running balances, and bank-only receipts/payments. Correct these expectations; preserve exact large amounts and exclusion of evidenced non-credit sales from debtor control.
- taxes.rs, blob d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d, characters 45001–50000; next 50001. Preserve idempotent provisioning and exact gross/net discount conservation. Replace default zero tax with explicit applicability evidence; fully discounted transactions may be valid. Taxation owns statutory determination; Accounting owns recognition; Common owns reusable arithmetic.
- exchange.rs, blob e42bd492c01c6bf26602139aa5dbd83784e7f7ba, characters 5001–8468, EOF. Opposite signed movements are counted as opposite gain/loss; retain original correction lineage and applicable realisation and presentation policy. Preserve exact signed net, period validation and account-number independence. Historical classifications must be bound to snapshot and policy revisions. Ledger Services owns complete query evidence; no separate balance engine.

Tests are specifications, not executed. No upstream implementation inspection or repository writes.

24 proposed regression scenarios; preserve correct behaviour, correct defective expectations, generalise restrictive assumptions and strengthen evidence. Exchange reached EOF.


## Batch 090
Continuous accounting delegates calendar primitives to Common; financial measure semantics stay in Accounting, generic analytics in Analytics, ledger retrieval in Ledger Services. See SOURCE-LEVEL-RECONCILIATION-090.md and SOURCE-REGRESSION-FIXTURES-090.md. Taxes reached EOF; 24 new unexecuted scenarios.


## Batch 091
Historical snapshot consistency, measure tombstones, explicit comparison durations, receipt-bound vouchers and authorised search. See reconciliation batch 091 and its 24 regression specifications.


## Batch 092
# Source reconciliation 092
Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Read-only.
- find.rs blob de1be055ecc52582b15f1f61e20f5b059b2568fe, 10001–10165, EOF: preserve draft status and not-posted label, subject to authorization.
- measures.rs blob dc3b7145293f51943be5b280100db4183e46ec63, 10001–15000, next 15001: explicit account numbers may repeat; period aggregation loops over them. As-of balances use separate reads. Document and tax parse failures become zero. Entry counts exclude other statuses. Require canonical scope, unique selection, typed outcomes, snapshot and complete lifecycle evidence. Delegate arithmetic to declared Common capabilities; no upstream implementation inspected.
- progress.rs blob 2897593088cd6ecdf41b3c31551d45945e927a63, 10001–15000, next 15001: parse failures become zero for obligations and tax, missing count becomes zero, zero revenue yields zero margin, no drafts implies all posted. Require explicit unknown/undefined/partial states and authoritative completeness. Preserve continuous reporting and draft visibility. No consumer-specific dispatch.
No Rust changes or tests executed. Adapter guarantees remain unverified.
24 new regression specifications; see docs/reconciliation/SOURCE-REGRESSION-FIXTURES-092.md.


Batch 093: typed dependency-ordered financial measures; historical progress completeness; agency tax treatment; 24 proposed fixtures. See reconciliation documents 093.


## Batch 094
Measure governance, typed failures, atomic identity and revision validation, continuous reporting and public API preservation: see SOURCE-LEVEL-RECONCILIATION-094.md and SOURCE-REGRESSION-FIXTURES-094.md. 24 proposed scenarios; progress.rs EOF. No upstream changes or executed tests.


## Batch 095
Measure lifecycle, dependency-safe retirement, typed definitions and legacy public API preservation: see docs/reconciliation/DETAILED-RECONCILIATION-095.md and REGRESSION-FIXTURES-095.md. 24 proposed scenarios; not executed.


## Batch 096
Final measures source EOF reached; preserve configurable measures, draft exclusion, versioned retirement and authorised definition provenance. See reconciliation batch 096. 24 additional unexecuted scenarios; cumulative reported 1729. EOF milestones are not contiguous coverage certification.


## Batch 097
Consolidation precedence and input inventory added under docs/reconciliation/. Earlier broad reconciliation and calculation ownership clauses are qualified by explicit authority rules. Original master merge, contiguous source coverage and caller verification remain pending. No new regression scenarios claimed.


## Batch 098
Partial master clause reconciliation and foundation path crosswalk added under docs/reconciliation/. Remaining master clauses and caller verification outstanding.


## Batch 099
Original master characters 10001-30000 reconciled at section level; see MASTER-CLAUSE-RECONCILIATION-099.md and TREATMENT-PATH-CROSSWALK-099.md. Section 5.20 is partial. Proposed paths remain subject to file-level and caller verification.


## Batch 100
Original master section-level coverage reached EOF (51,626 characters). See MASTER-CLAUSE-RECONCILIATION-100.md and FINAL-TREATMENT-PATH-CROSSWALK-100.md under docs/reconciliation/. Physical master merge and individual path verification remain pending. No new executed tests or regression scenarios.


Revision 101: standalone ACCOUNTING-DESIGN.md added as controlling proposed synthesis; earlier conflicting wording is superseded by its authority rules. Detailed clause and caller verification remains open.

## Batch 104
Reconciled 12 advanced treatment and policy documents; corrected exact obsolete posting-authority wording in 26 subordinate documents. Added 12 unexecuted fixtures. See ADVANCED-TREATMENT-RECONCILIATION-104.md.


Revision 106: security, recovery, scalability, automation, incremental accounting and efficiency contracts strengthened. See docs/reconciliation/RESILIENCE-CONTRACT-RECONCILIATION-106.md and RESILIENCE-REGRESSION-FIXTURES-106.md. Six paired acceptance scenarios; execution pending.


Batch 107: proposed 18 specialised treatment files and one export-only module under src/treatments/. See docs/reconciliation/SPECIALISED-TREATMENT-FILE-CONTRACTS-107.md and TREATMENT-MIGRATION-GATES-107.md. Existing legacy paths retained pending function and caller verification.

## Batch 108
Fifteen proposed statement, policy, perspective and execution file contracts and fifteen unexecuted migration scenarios added. See docs/reconciliation/STATEMENT-POLICY-EXECUTION-FILE-CONTRACTS-108.md and STATEMENT-POLICY-MIGRATION-GATES-108.md. Existing shared authorities remain controlling; no upstream changes or new Rust implementation.

Batch 109: six lifecycle/correction file contracts, ten proposed asset/test paths, six acceptance cases and cutover gates. No upstream implementation inspection or repository writes.


Batch 111: eleven public API families mapped to proposed owners; symbol-level and caller verification remain open. See PUBLIC-API-FAMILY-MIGRATION-111.md and SYMBOL-CALLER-VERIFICATION-111.md.


## Batch 112
Fresh pinned lib.rs read verifies 135 root reexports; individual signatures and callers remain pending. See ROOT-REEXPORT-SYMBOL-INVENTORY-112.md and SYMBOL-AUTHORITY-GATES-112.md.


Batch 113: four pinned source reads, 26 public functions inventoried, including module-public recorded_investment. See reconciliation inventory and signature gates 113. Caller verification remains open.


## Batch 115
Cashbook and standards: 41 public declarations inventoried; cumulative 80 across eight modules. See PUBLIC-FUNCTION-INVENTORY-115.md and SIGNATURE-MIGRATION-GATES-115.md. Caller verification pending.


Batch 116: 41 company and departmental public signatures verified at pinned commit; see PUBLIC-FUNCTION-INVENTORY-116.md and SIGNATURE-MIGRATION-GATES-116.md. Eight proposed acceptance gates; caller verification pending.


## Batch 117
Expense and accrual source signatures: 13 new, 134 cumulative across 12 modules. Eight proposed regression cases. See reconciliation inventory and gates 117. Caller and compiler verification pending.


## Batches 118-119
Six source modules, sixteen additional public functions inventoried; 150 cumulative across 18 modules. See reconciliation inventories and migration gates. Caller and executable verification pending.


## Batch 120
Four pinned Accounting modules, ten public signatures inventoried; see PUBLIC-FUNCTION-INVENTORY-120.md and SIGNATURE-MIGRATION-GATES-120.md. No upstream Rust inspection or repository writes.


Batch 122: 19 public free functions inventoried across chart, payroll, periods, stock_adjustments and year_end_close; cumulative 209 across 31/42 modules. See reconciliation documents 122. Eight unexecuted migration gates added.

Batch 123: eight complete module reads, 15 additional public functions; see reconciliation inventory and gates.


Batch 124: facts and measures complete source declaration inventory; six additional public functions, cumulative 230 across 41/43 non-root modules. See reconciliation documents 124. Eight proposed acceptance gates, not executed.


Batch 129: consolidated batches 125-128; 277 top-level public functions identified across 43 non-root modules. Caller discovery started, incomplete. No implementation or upstream changes. See reconciliation inventories 128 and 129.


## Revision 142 — implementation handoff
See `docs/reconciliation/FINAL-IMPLEMENTATION-HANDOFF-142.md` and `docs/reconciliation/UNIVERSAL-INTERFACE-ACCEPTANCE-142.md` under the Accounting crate. Staged implementation planning may proceed; outstanding evidence gates remain mandatory. No D4 certification.

Worked for 1m 42s

### VIMBAI — Universal Analytics and Performance Intelligence Infrastructure

### ANALYTICS-DESIGN.md

Target directory: `rust/crates/domains/analytics/` Existing package: `vimbai_service_analytics` Architecture layer: Specialist analytical domain Target design readiness: D4 Implementation language: Safe Rust

### 1\. Purpose

Vimbai Analytics shall become the authoritative domain for descriptive, diagnostic, predictive and prescriptive economic and financial analytics, performance measurement, benchmarking, comparative analysis, trend analysis, forecasting and decision-support information.

It shall support individuals, households, communities, sole traders, companies, financial institutions, pension funds, insurance organisations, governments and international organisations.

It shall operate from a single offline mobile device to distributed analytical workloads involving billions of financial and economic records.

Analytics shall enable users to understand:

* What has happened.

* What is happening.

* Why it happened.

* How performance compares with expectations.

* How performance compares with comparable organisations.

* What may happen under different assumptions.

* Which activities require attention.

* Which decisions could improve future outcomes.

Analytics shall interpret authoritative information. It shall not become another Accounting, Ledger Core, Statistics, Actuarial, Valuation, Risk, Reporting or Intelligence engine.

### 2\. Actual repository inspection

Unlike several of the previously proposed specialist domains, Analytics already exists as an implemented Rust crate.

I inspected the actual repository through the Repository Manager.

| Property                | Verified result                          |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Commit                  | efc536062b51dcdcc30b72a6e352d212758e25fd |
| Directory               | rust/crates/domains/analytics/           |
| Cargo package           | vimbai_service_analytics                 |
| Existing implementation | Performance benchmarking                 |
| Safe Rust enforcement   | Present                                  |
| Storage integration     | Present                                  |
| Existing source modules | One public module                        |

[View the inspected Analytics crate](https://github.com/Benwellonedge28/Vimbai/tree/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/domains/analytics?utm_source=chatgpt.com).

### 2.1 Existing directory structure

```text
rust/crates/domains/analytics/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── benchmarking.rs
```

### 2.2 Existing dependencies

The actual `Cargo.toml` declares:

```toml
[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name shall be preserved unless an approved repository-wide naming migration requires otherwise.

### 2.3 Existing crate entry point

The actual `src/lib.rs` contains:

```rust
#![forbid(unsafe_code)]

pub mod benchmarking;
```

The crate currently concentrates on comparing a Book's performance against industry metrics and peers.

Its existing records are scoped to the caller and Book through Vimbai's storage infrastructure.

### 2.4 Existing benchmarking records

The inspected source defines three record kinds:

| Record          | Purpose                                      |
| --------------- | -------------------------------------------- |
| BenchmarkMetric | Defines an industry performance metric       |
| BenchmarkResult | Places a Book's performance against a metric |
| PeerComparison  | Records another business's performance       |

These existing responsibilities shall be expanded rather than discarded.

### 2.5 Verified weaknesses in the existing benchmarking implementation

I inspected the complete 16,425-character `benchmarking.rs` source, including its existing tests.

[Actual benchmarking.rs source](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/domains/analytics/src/benchmarking.rs?utm_source=chatgpt.com).

| Existing behaviour                                 | Required improvement                                                 |
| -------------------------------------------------- | -------------------------------------------------------------------- |
| Four hardcoded metric categories                   | Extensible metric classification                                     |
| Percentile ranks can exceed 100                    | Separate statistical percentiles from performance scores             |
| All higher values are considered better            | Metric-specific evaluation direction                                 |
| Values below the bottom quartile receive zero      | Statistically valid ranking or explicit rank uncertainty             |
| Division guard uses a fixed value of 1             | Dimension-aware handling of degenerate distributions                 |
| Records retrieved with a fixed limit of 500        | Cursor-based pagination and streaming                                |
| Default result limit of 50                         | Configurable query defaults without silent truncation                |
| Filtering occurs after limited retrieval           | Storage-level filtering before pagination                            |
| Peer observations accepted for undefined metrics   | Preserve unresolved observations without treating them as comparable |
| Benchmark values use f64                           | Typed monetary, quantitative and statistical representations         |
| Reporting periods represented as strings           | Canonical Calendar-based reporting intervals                         |
| Caller-supplied timestamps accepted directly       | Separate authoritative recording time from supplied observation time |
| No explicit quartile ordering validation           | Validate distribution summaries                                      |
| Results preserve only part of the benchmark inputs | Preserve complete versioned calculation evidence                     |

The current implementation intentionally preserves several behaviours inherited from earlier services. Its tests explicitly require percentile values greater than 100.

These behaviours must be migrated carefully rather than silently changed.

### Percentile correctness

A statistical percentile rank must remain within 0–100.

A performance index may exceed 100, but it must be labelled as a performance index rather than a percentile.

For example:

| Metric                   | Value                                       |
| ------------------------ | ------------------------------------------- |
| Organisation revenue     | $150,000                                    |
| Industry median revenue  | $100,000                                    |
| Performance index        | 150                                         |
| Performance above median | 50%                                         |
| Statistical percentile   | Cannot be established from the median alone |

Analytics shall never manufacture statistical certainty from insufficient information.

### 3\. Critical Ledger Core reconciliation

The repository already contains:

```text
rust/crates/kernel/ledger-core/src/analytics.rs
```

[Actual Ledger Core analytics source](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/kernel/ledger-core/src/analytics.rs?utm_source=chatgpt.com).

The opening source documentation explicitly identifies legacy analytical behaviours:

* Accounts payable ageing uses overlapping cumulative buckets, potentially producing negative amounts in the final bucket.

* Accounts receivable uses a hardcoded 45-day DSO.

* Collection actions use a hardcoded 30 days overdue.

* Journal analysis compares debit and credit totals derived from the same column.

* Financial analytics reports gross margin as net margin.

* Benchmark flags are represented as numeric values instead of Boolean values.

These are documented existing behaviours, not hypothetical weaknesses.

The Analytics expansion must therefore include reconciliation of analytical functionality currently located in Ledger Core.

### 3.1 Required ownership

| Capability                                   | Target authority                       |
| -------------------------------------------- | -------------------------------------- |
| Double-entry validation                      | Ledger Core                            |
| Journal integrity                            | Ledger Core                            |
| Hash-chain verification                      | Ledger Core                            |
| Reversal validation                          | Ledger Core                            |
| Authoritative financial balances             | Accounting and ledger infrastructure   |
| Accounts payable operational state           | Applicable payable authority           |
| Accounts receivable operational state        | Applicable receivable authority        |
| Financial performance analysis               | Analytics                              |
| Receivable and payable analytical indicators | Analytics consuming authoritative data |
| Statistical distributions                    | Statistics                             |
| General financial mathematics                | Financial Mathematics                  |
| Actuarial projections                        | Actuarial                              |
| Financial statement preparation              | Accounting                             |
| Report rendering                             | Reporting                              |

Ledger Core must remain focused on financial integrity.

Analytical calculations that do not protect ledger invariants should be considered for migration into their appropriate authoritative components, with compatibility adapters where required.

No second implementation of the financial ledger shall be introduced.

### 3.2 Additional verified analytical components

The repository already distributes analytical functionality across several calculation and domain crates.

| Existing source path relative to rust/crates/          | Responsibility                            |
| ------------------------------------------------------ | ----------------------------------------- |
| calculations/ratios_statements/src/ratio_analysis.rs   | Financial ratios and comparative analysis |
| calculations/ratios_statements/src/investor_metrics.rs | Investor performance metrics              |
| calculations/ratios_statements/src/working_capital.rs  | Working capital calculations              |
| calculations/ratios_statements/src/comparative.rs      | Comparative financial information         |
| calculations/performance_measures/src/scorecard.rs     | Balanced scorecards                       |
| calculations/performance_measures/src/profit.rs        | Profitability measurements                |
| calculations/performance_measures/src/inventory.rs     | Inventory performance                     |
| calculations/reporting/src/analysis.rs                 | Operational analytical calculations       |
| calculations/variance/                                 | Variance calculations                     |
| calculations/budgeting/src/forecasting.rs              | Forecasting calculations                  |
| calculations/treasury_fx/src/analytics.rs              | Treasury performance calculations         |
| domains/treasury/src/treasury_analytics.rs             | Treasury analytical snapshots             |
| domains/budgeting/src/rolling_forecast.rs              | Rolling forecast administration           |
| domains/budgeting/src/scenario_analysis.rs             | Budget scenario analysis                  |
| domains/budgeting/src/sensitivity_analysis.rs          | Budget sensitivity analysis               |
| domains/reporting/src/dashboards.rs                    | Dashboard definitions                     |
| common/statistics/STATISTICS-DESIGN.md                 | Proposed statistical foundation           |
| common/actuarial/ACTUARIAL-DESIGN.md                   | Proposed actuarial foundation             |

The paths above were verified in the repository directory inventory. Selected implementations were additionally inspected.

### 3.3 Financial ratio analysis weaknesses

Source: [ratio_analysis.rs](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/calculations/ratios_statements/src/ratio_analysis.rs?utm_source=chatgpt.com).

The inspected implementation contains the following behaviours.

| Existing behaviour                                                | Required correction                                                       |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------- |
| Missing market capitalisation defaults to three times book equity | Require observed market capitalisation or explicitly identified valuation |
| Missing EBIT defaults to net income                               | Preserve the distinction between earnings measures                        |
| Missing interest expense defaults to 1                            | Represent unavailable interest expense explicitly                         |
| Zero interest expense replaced with 1                             | Return an appropriate undefined or not-applicable result                  |
| Missing total assets defaults to 1                                | Require authoritative asset information                                   |
| Overall score uses fixed arithmetic weights                       | Versioned, explainable scoring methodology                                |
| Undefined ROCE becomes zero                                       | Distinguish undefined ratios from actual zero returns                     |

These defaults can produce plausible-looking but financially misleading analytical results.

### 3.4 Balanced scorecard weaknesses

Source: [scorecard.rs](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/calculations/performance_measures/src/scorecard.rs?utm_source=chatgpt.com).

The inspected source documents:

* Four fixed scorecard perspectives.

* Unknown perspectives assigned to financial.

* Zero or negative targets treated as achieved.

* Achievement capped at 100%.

* Percentage achievement multiplied by 100 again during perspective scoring.

* Equal weighting of the four perspectives.

A KPI with 80% achievement can consequently produce a perspective score of 8,000.

The new Analytics architecture must correct these semantics while preserving historical legacy results.

### 3.5 Operational analysis weaknesses

Source: [analysis.rs](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/calculations/reporting/src/analysis.rs?utm_source=chatgpt.com).

The inspected implementation contains fixed bank fee recommendation thresholds, KPI achievement thresholds, debt-service coverage classifications and a fixed industry benchmark.

These thresholds shall become configurable, evidence-based and versioned rather than universal financial assumptions.

### 3.6 Existing dashboard limitations

Source: [dashboards.rs](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/domains/reporting/src/dashboards.rs?utm_source=chatgpt.com).

The inspected dashboard implementation contains predefined widget layouts, zero-valued KPIs, predetermined trend directions and no underlying analytical query for those figures.

The requested period is echoed but does not drive data retrieval.

Analytics shall provide genuine analytical datasets to Reporting. Reporting shall retain ownership of dashboard presentation and distribution.

### 3.7 Treasury and Budgeting boundaries

The inspected [treasury_analytics.rs](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/domains/treasury/src/treasury_analytics.rs?utm_source=chatgpt.com) already delegates KPI mathematics to the Treasury FX calculation crate and stores analytical snapshots.

The inspected [rolling_forecast.rs](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/domains/budgeting/src/rolling_forecast.rs?utm_source=chatgpt.com) already supports rolling forecasts using the common Money type.

These are important existing capabilities.

Analytics shall not recreate treasury administration or rolling budget administration. It shall consume their authoritative outputs and provide cross-domain analytical interpretation.

### 4\. Fundamental architectural requirements

| Characteristic            | Requirement                                                |
| ------------------------- | ---------------------------------------------------------- |
| Universal                 | Applicable to every economic sector and Book type          |
| Continuous                | Analytics available without waiting for period closing     |
| Accurate                  | Authoritative financial and operational inputs             |
| Deterministic             | Reproducible under declared execution conditions           |
| Explainable               | Every material result has a calculation explanation        |
| Extensible                | New metrics without rewriting the entire crate             |
| Offline-first             | Local analytical execution without compulsory connectivity |
| Sovereign                 | Independent self-hosted deployments                        |
| Historically reproducible | Preserve original analytical inputs and methodologies      |
| Secure                    | Zero-trust access and scope enforcement                    |
| Private                   | No compulsory sharing of organisational information        |
| Scalable                  | From individual Books to national economies                |
| Resource-aware            | Adapt execution to available computing resources           |
| Interoperable             | Consume and produce canonical Vimbai information           |
| Modular                   | Independently maintainable analytical capabilities         |
| Resilient                 | Isolate analytical failures from financial operations      |
| Verifiable                | Independent reproduction of analytical results             |
| Safe                      | Safe Rust throughout the crate                             |

No arbitrary hardcoded limits shall govern the number of metrics, dimensions, analytical observations, organisations, scenarios, reporting periods or peer comparisons.

Configurable execution budgets and resource protections shall remain mandatory.

### 5\. Analytical capability model

Analytics shall support four complementary categories.

Descriptive analytics

What happened?

Revenue, expenditure, balances, performance and historical trends.

Diagnostic analytics

Why did it happen?

Variances, contributing factors, anomalies and performance drivers.

Predictive analytics

What might happen?

Forecasts, projected trends, uncertainty and future scenarios.

Prescriptive analytics

What options are available?

Decision alternatives, trade-offs and potential improvements.

Prescriptive analytics shall provide evidence-based alternatives. It shall not automatically execute financial transactions or make binding organisational decisions.

### 6\. Comprehensive proposed directory structure

All additions below are proposed target files, not claims that these files already exist.

### 6.1 Crate root

```text
rust/crates/domains/analytics/
├── Cargo.toml
├── README.md
├── ANALYTICS-DESIGN.md
├── CHANGELOG.md
├── SECURITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── CONFORMANCE.md
├── src/
├── schemas/
├── contracts/
├── data/
├── docs/
├── examples/
├── tests/
└── benches/
```

### 6.2 Main source structure

```text
src/
├── lib.rs
├── error.rs
├── types.rs
├── configuration.rs
├── capabilities.rs
├── version.rs
│
├── foundation/
├── context/
├── datasets/
├── dimensions/
├── measures/
├── metrics/
├── indicators/
├── formulas/
├── semantic_model/
├── query/
├── aggregation/
├── temporal/
├── snapshots/
├── descriptive/
├── diagnostic/
├── predictive/
├── prescriptive/
├── benchmarking/
├── comparative/
├── scorecards/
├── performance/
├── financial/
├── profitability/
├── liquidity/
├── solvency/
├── efficiency/
├── growth/
├── working_capital/
├── cash_flow/
├── receivables/
├── payables/
├── revenue/
├── expenditure/
├── inventory/
├── costing/
├── budgeting/
├── variance/
├── forecasting/
├── scenarios/
├── sensitivity/
├── investment/
├── treasury/
├── assets/
├── liabilities/
├── ownership/
├── insurance/
├── pensions/
├── actuarial_integration/
├── statistics_integration/
├── valuation_integration/
├── risk_integration/
├── environmental/
├── taxation/
├── workforce/
├── customer/
├── supplier/
├── operational/
├── productivity/
├── projects/
├── personal/
├── household/
├── community/
├── public_sector/
├── international/
├── industry/
├── economic/
├── anomalies/
├── attribution/
├── segmentation/
├── cohorts/
├── relationships/
├── materiality/
├── targets/
├── alerts/
├── recommendations/
├── intelligence_integration/
├── reporting_integration/
├── accounting_integration/
├── ledger_integration/
├── economic_events/
├── provenance/
├── evidence/
├── explainability/
├── model_governance/
├── data_quality/
├── reconciliation/
├── execution/
├── incremental/
├── streaming/
├── caching/
├── persistence/
├── concurrency/
├── security_integration/
├── privacy/
├── offline/
├── synchronisation/
├── federation/
├── recovery/
├── interoperability/
├── migration/
├── compatibility/
├── validation/
├── diagnostics/
└── verification/
```

### 7\. Foundation infrastructure

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── scope.rs
├── analytical_context.rs
├── analytical_value.rs
├── analytical_status.rs
├── precision.rs
├── uncertainty.rs
├── effective_dates.rs
├── versioning.rs
├── invariants.rs
├── result.rs
└── extensions.rs
```

Analytics shall introduce domain-specific identifiers backed by Vimbai's canonical identifier infrastructure.

```rust
pub struct MetricId(/* canonical identifier */);
pub struct MetricVersionId(/* canonical identifier */);
pub struct DatasetId(/* canonical identifier */);
pub struct AnalysisId(/* canonical identifier */);
pub struct BenchmarkId(/* canonical identifier */);
pub struct ScorecardId(/* canonical identifier */);
pub struct ForecastReferenceId(/* canonical identifier */);
pub struct AnalyticalSnapshotId(/* canonical identifier */);
```

The crate shall not implement another general identifier generator, currency registry, monetary arithmetic library or statistical mathematics engine.

### 8\. Analytical context

```text
src/context/
├── mod.rs
├── book_context.rs
├── organisation_context.rs
├── household_context.rs
├── community_context.rs
├── jurisdiction_context.rs
├── industry_context.rs
├── reporting_context.rs
├── accounting_context.rs
├── currency_context.rs
├── temporal_context.rs
├── consolidation_context.rs
├── methodology_context.rs
└── execution_context.rs
```

An analytical result must identify the context in which it was calculated.

For example, profitability calculated under cash-basis accounting must not be compared directly with accrual-based profitability without an appropriate reconciliation.

Similarly, the performance of a small sole trader must not automatically be benchmarked against a multinational corporation.

### 9\. Analytical datasets

```text
src/datasets/
├── mod.rs
├── dataset.rs
├── dataset_definition.rs
├── dataset_version.rs
├── dataset_reference.rs
├── dataset_schema.rs
├── dataset_partition.rs
├── dataset_snapshot.rs
├── dataset_lineage.rs
├── dataset_completeness.rs
├── dataset_freshness.rs
│
├── sources/
│   ├── mod.rs
│   ├── accounting_source.rs
│   ├── operational_source.rs
│   ├── budget_source.rs
│   ├── market_data_source.rs
│   ├── environmental_source.rs
│   ├── statistical_source.rs
│   ├── external_source.rs
│   └── user_supplied_source.rs
│
└── transformations/
    ├── mod.rs
    ├── selection.rs
    ├── projection.rs
    ├── filtering.rs
    ├── normalisation.rs
    ├── alignment.rs
    ├── deduplication.rs
    ├── missing_data.rs
    └── transformation_evidence.rs
```

Analytics shall consume authorised datasets rather than create competing operational databases.

An analytical dataset may be a projection, snapshot, aggregate or authorised view of authoritative domain information.

Source records shall remain under their respective owners.

### 10\. Analytical dimensions

```text
src/dimensions/
├── mod.rs
├── dimension.rs
├── dimension_definition.rs
├── dimension_registry.rs
├── dimension_member.rs
├── dimension_hierarchy.rs
├── dimension_mapping.rs
├── dimension_filter.rs
├── dimension_version.rs
│
├── types/
│   ├── mod.rs
│   ├── time.rs
│   ├── organisation.rs
│   ├── book.rs
│   ├── account.rs
│   ├── department.rs
│   ├── cost_centre.rs
│   ├── profit_centre.rs
│   ├── project.rs
│   ├── product.rs
│   ├── customer.rs
│   ├── supplier.rs
│   ├── employee.rs
│   ├── geography.rs
│   ├── industry.rs
│   ├── currency.rs
│   ├── channel.rs
│   ├── funding_source.rs
│   └── custom.rs
│
└── operations/
    ├── mod.rs
    ├── drill_down.rs
    ├── drill_up.rs
    ├── drill_through.rs
    ├── slice.rs
    ├── dice.rs
    ├── pivot.rs
    └── hierarchy_rollup.rs
```

Users shall be able to analyse information across multiple dimensions simultaneously.

For example, a company could examine profitability by product, branch, customer segment, currency and reporting period.

Dimension definitions shall reference authoritative organisational, accounting and classification identities.

### 11\. Measures

```text
src/measures/
├── mod.rs
├── measure.rs
├── measure_definition.rs
├── measure_registry.rs
├── measure_type.rs
├── measure_value.rs
├── measure_unit.rs
├── measure_precision.rs
├── measure_aggregation.rs
│
├── types/
│   ├── mod.rs
│   ├── monetary.rs
│   ├── quantity.rs
│   ├── count.rs
│   ├── ratio.rs
│   ├── percentage.rs
│   ├── duration.rs
│   ├── rate.rs
│   ├── index.rs
│   ├── probability.rs
│   └── custom.rs
│
└── semantics/
    ├── mod.rs
    ├── additive.rs
    ├── semi_additive.rs
    ├── non_additive.rs
    ├── stock.rs
    ├── flow.rs
    ├── weighted_average.rs
    └── distinct_count.rs
```

Not every analytical measure can be added.

| Measure            | Aggregation behaviour                                 |
| ------------------ | ----------------------------------------------------- |
| Revenue            | Additive across compatible periods and scopes         |
| Cash balance       | Generally not additive across time                    |
| Profit margin      | Recalculate from aggregated numerator and denominator |
| Customer count     | Distinct counting where populations overlap           |
| Exchange rate      | Methodology-dependent                                 |
| Inventory quantity | Additive only across compatible quantities            |
| Interest rate      | Not generally additive                                |
| Probability        | Depends on applicable probability relationships       |

Analytics must understand these differences.

### 12\. Universal metric registry

```text
src/metrics/
├── mod.rs
├── metric.rs
├── metric_id.rs
├── metric_definition.rs
├── metric_version.rs
├── metric_registry.rs
├── metric_classification.rs
├── metric_category.rs
├── metric_direction.rs
├── metric_unit.rs
├── metric_formula.rs
├── metric_dependencies.rs
├── metric_scope.rs
├── metric_applicability.rs
├── metric_threshold.rs
├── metric_target.rs
├── metric_validation.rs
├── metric_provenance.rs
│
├── registry/
│   ├── mod.rs
│   ├── registration.rs
│   ├── lookup.rs
│   ├── discovery.rs
│   ├── versioning.rs
│   ├── activation.rs
│   ├── deprecation.rs
│   ├── organisation_overlay.rs
│   └── custom_metric.rs
│
└── history/
    ├── mod.rs
    ├── definition_history.rs
    ├── calculation_history.rs
    ├── revisions.rs
    └── reconstruction.rs
```

The existing four categories shall become initial registry entries rather than permanent limits.

New metrics shall be introducible through approved declarative definitions without recompiling the entire application.

Every metric shall specify:

| Property      | Requirement                                  |
| ------------- | -------------------------------------------- |
| Identity      | Permanent canonical identity                 |
| Name          | Human-readable and localisable               |
| Formula       | Versioned calculation definition             |
| Unit          | Applicable measurement type                  |
| Direction     | Higher, lower, target range or informational |
| Inputs        | Required authoritative information           |
| Applicability | Relevant Book types and economic activities  |
| Aggregation   | Correct mathematical behaviour               |
| Precision     | Applicable numerical contract                |
| Missing data  | Explicit handling rules                      |
| Thresholds    | Configurable and versioned                   |
| Provenance    | Source and methodology                       |
| Dependencies  | Referenced measures and metrics              |

### 13\. Formula and expression infrastructure

```text
src/formulas/
├── mod.rs
├── formula.rs
├── formula_definition.rs
├── expression.rs
├── expression_type.rs
├── expression_validation.rs
├── dependency_graph.rs
├── cycle_detection.rs
├── evaluation_context.rs
├── evaluation_result.rs
├── dimensional_analysis.rs
├── precision_contract.rs
├── missing_value_propagation.rs
├── division_policy.rs
├── function_reference.rs
├── execution_budget.rs
└── calculation_trace.rs
```

Custom formulas shall be declarative and validated.

They must not permit arbitrary operating-system commands, unrestricted filesystem access, unauthorised network access or execution of untrusted native code.

Analytics shall reuse approved expression and mathematical infrastructure where available.

General numerical functions shall remain with their appropriate common foundations.

### 14\. Semantic analytical model

```text
src/semantic_model/
├── mod.rs
├── semantic_model.rs
├── semantic_entity.rs
├── semantic_measure.rs
├── semantic_dimension.rs
├── semantic_relationship.rs
├── semantic_hierarchy.rs
├── semantic_mapping.rs
├── fact_definition.rs
├── fact_grain.rs
├── join_contract.rs
├── cardinality.rs
├── relationship_validation.rs
├── aggregation_semantics.rs
├── semantic_version.rs
└── model_validation.rs
```

The semantic model shall establish what analytical information means.

For example, joining an invoice containing ten items with three payment records must not multiply the invoice revenue thirty times.

Relationship cardinality and fact granularity shall be explicit.

### 15\. Analytical query infrastructure

```text
src/query/
├── mod.rs
├── query.rs
├── query_request.rs
├── query_context.rs
├── query_filter.rs
├── query_projection.rs
├── query_ordering.rs
├── query_grouping.rs
├── query_window.rs
├── query_plan.rs
├── query_validation.rs
├── query_cost.rs
├── query_budget.rs
├── query_result.rs
├── pagination.rs
├── cancellation.rs
│
├── operations/
│   ├── mod.rs
│   ├── select.rs
│   ├── aggregate.rs
│   ├── compare.rs
│   ├── rank.rs
│   ├── partition.rs
│   ├── drill_down.rs
│   ├── drill_through.rs
│   └── explain.rs
│
└── planning/
    ├── mod.rs
    ├── logical_plan.rs
    ├── physical_requirements.rs
    ├── predicate_pushdown.rs
    ├── projection_pushdown.rs
    ├── partition_selection.rs
    └── execution_strategy.rs
```

Analytics shall define analytical query semantics.

Storage and approved execution infrastructure shall perform physical data access.

The crate must not become another general-purpose database engine.

### 16\. Aggregation infrastructure

```text
src/aggregation/
├── mod.rs
├── aggregation_request.rs
├── aggregation_context.rs
├── aggregation_result.rs
├── grouping.rs
├── hierarchical_rollup.rs
├── weighted_aggregation.rs
├── ratio_aggregation.rs
├── distinct_aggregation.rs
├── temporal_aggregation.rs
├── currency_aggregation.rs
├── consolidation_reference.rs
├── partial_aggregation.rs
├── merge_contract.rs
├── aggregation_precision.rs
└── aggregation_validation.rs
```

General mathematical aggregation functions shall consume Statistics and applicable exact arithmetic infrastructure.

Analytics shall own the economic meaning of aggregation.

Amounts denominated in different currencies must not be added without an explicit currency conversion policy.

### 17\. Continuous temporal analytics

```text
src/temporal/
├── mod.rs
├── analytical_period.rs
├── effective_time.rs
├── observation_time.rs
├── recording_time.rs
├── calculation_time.rs
├── knowledge_time.rs
├── reporting_interval.rs
├── rolling_window.rs
├── moving_window.rs
├── cumulative_period.rs
├── comparable_period.rs
├── fiscal_period_reference.rs
├── calendar_reference.rs
├── historical_cutoff.rs
├── period_alignment.rs
└── temporal_reconstruction.rs
```

Users shall be able to obtain analytical results for any supported instant or interval.

This includes minute-by-minute, hourly, daily, weekly, monthly, quarterly, annual, fiscal and custom intervals.

The system shall distinguish:

* What was economically effective at a given time.

* What had been recorded by that time.

* What was known when a report was originally produced.

* What is now known after subsequent corrections.

This shall allow users to reconstruct both original historical analytics and corrected historical analytics.

### 18\. Analytical snapshots

```text
src/snapshots/
├── mod.rs
├── snapshot.rs
├── snapshot_id.rs
├── snapshot_definition.rs
├── source_watermark.rs
├── snapshot_boundary.rs
├── snapshot_manifest.rs
├── snapshot_freshness.rs
├── snapshot_completeness.rs
├── snapshot_revision.rs
├── snapshot_comparison.rs
├── snapshot_invalidation.rs
├── snapshot_reconstruction.rs
└── snapshot_verification.rs
```

A snapshot shall identify the source revisions, metric definitions, exchange rates, assumptions and calculation versions used.

Historical snapshots must not silently change when new information becomes available.

### 19\. Descriptive analytics

```text
src/descriptive/
├── mod.rs
├── descriptive_request.rs
├── summary.rs
├── distribution_reference.rs
├── frequency_analysis.rs
├── composition_analysis.rs
├── concentration_analysis.rs
├── contribution_analysis.rs
├── period_summary.rs
├── cumulative_summary.rs
├── trend_summary.rs
├── comparative_summary.rs
└── descriptive_result.rs
```

Descriptive analytics shall summarise what has occurred using authoritative observations.

General means, medians, quantiles, variance and distributions shall be supplied by Statistics.

### 20\. Diagnostic analytics

```text
src/diagnostic/
├── mod.rs
├── diagnostic_request.rs
├── performance_gap.rs
├── contributing_factor.rs
├── driver_analysis.rs
├── variance_decomposition.rs
├── change_decomposition.rs
├── correlation_reference.rs
├── causal_evidence.rs
├── root_cause_hypothesis.rs
├── competing_explanation.rs
├── evidence_strength.rs
├── diagnostic_limitation.rs
└── diagnostic_result.rs
```

Diagnostic analytics must distinguish correlation, mathematical attribution and demonstrated causation.

A decline in revenue occurring at the same time as an increase in prices does not, by itself, establish that the price increase caused the decline.

### 21\. Predictive analytics

```text
src/predictive/
├── mod.rs
├── prediction_request.rs
├── prediction_context.rs
├── prediction_target.rs
├── feature_definition.rs
├── feature_reference.rs
├── historical_training_window.rs
├── model_reference.rs
├── model_selection.rs
├── prediction_result.rs
├── prediction_interval.rs
├── prediction_uncertainty.rs
├── prediction_validation.rs
├── prediction_revision.rs
├── model_drift.rs
└── prediction_explanation.rs
```

Statistics shall own general prediction and forecasting mathematics.

Actuarial shall own applicable actuarial prediction models.

Analytics shall define economic prediction objectives, select approved methodologies, coordinate inputs and interpret outputs.

Artificial intelligence shall not be compulsory for these capabilities.

### 22\. Prescriptive analytics

```text
src/prescriptive/
├── mod.rs
├── decision_context.rs
├── decision_objective.rs
├── decision_alternative.rs
├── decision_constraint.rs
├── decision_tradeoff.rs
├── decision_evaluation.rs
├── optimisation_request.rs
├── optimisation_result_reference.rs
├── feasible_alternative.rs
├── infeasible_alternative.rs
├── expected_outcome.rs
├── uncertainty_assessment.rs
├── recommendation.rs
└── decision_evidence.rs
```

Prescriptive analytics shall support decisions involving cost reduction, resource allocation, liquidity improvement, inventory optimisation, profitability and operational efficiency.

General optimisation mathematics shall remain with approved mathematical infrastructure.

The user or authorised organisational authority shall retain decision-making responsibility.

### 23\. Performance benchmarking

The existing `benchmarking.rs` shall be expanded into a structured module.

```text
src/benchmarking/
├── mod.rs
├── benchmark.rs
├── benchmark_definition.rs
├── benchmark_registry.rs
├── benchmark_version.rs
├── benchmark_methodology.rs
├── benchmark_source.rs
├── benchmark_period.rs
├── benchmark_distribution.rs
├── benchmark_comparability.rs
│
├── peers/
│   ├── mod.rs
│   ├── peer_reference.rs
│   ├── peer_observation.rs
│   ├── peer_group.rs
│   ├── peer_selection.rs
│   ├── peer_eligibility.rs
│   ├── peer_normalisation.rs
│   ├── unresolved_metric.rs
│   ├── anonymisation.rs
│   └── peer_comparison.rs
│
├── ranking/
│   ├── mod.rs
│   ├── percentile_request.rs
│   ├── percentile_reference.rs
│   ├── quartile_classification.rs
│   ├── decile_classification.rs
│   ├── tie_handling.rs
│   ├── rank_uncertainty.rs
│   └── rank_validation.rs
│
├── scoring/
│   ├── mod.rs
│   ├── performance_index.rs
│   ├── distance_from_target.rs
│   ├── distance_from_median.rs
│   ├── metric_direction.rs
│   ├── normalisation.rs
│   └── score_methodology.rs
│
├── results/
│   ├── mod.rs
│   ├── benchmark_result.rs
│   ├── benchmark_snapshot.rs
│   ├── benchmark_explanation.rs
│   ├── benchmark_limitation.rs
│   └── benchmark_history.rs
│
└── legacy/
    ├── mod.rs
    ├── legacy_metric.rs
    ├── legacy_placement.rs
    ├── legacy_peer.rs
    └── compatibility_adapter.rs
```

### 23.1 Benchmark comparability

A benchmark must consider relevant differences in industry, jurisdiction, organisation size, accounting basis, reporting period, currency, inflation, business model and economic conditions.

### 23.2 Correct statistical ranking

Given a peer population of size , one possible midrank percentile convention is:

P=100\\frac{L+0.5E}{N}

Where is the number of observations below the measured value and is the number equal to it.

The precise ranking convention shall be versioned.

When only quartile boundaries are available, Analytics shall return an appropriate quartile classification or explicitly qualified estimate rather than manufacture an exact percentile.

### 23.3 Illustrative benchmark

### Profit margin benchmarking

Illustrative industry quartiles: 5%, 10% and 20%

Organisation profit margin

### 18%

Quartile classification

### Third quartile

Difference from median

### +8 pp

Performance index

### 180

Exact percentile

Not established

Only quartile boundaries are available. An exact percentile cannot be inferred reliably.

### 24\. Comparative analytics

```text
src/comparative/
├── mod.rs
├── comparison.rs
├── comparison_context.rs
├── comparison_baseline.rs
├── comparison_period.rs
├── comparison_result.rs
├── absolute_change.rs
├── relative_change.rs
├── percentage_point_change.rs
├── constant_currency_comparison.rs
├── inflation_adjusted_comparison.rs
├── like_for_like_comparison.rs
├── peer_comparison.rs
├── historical_comparison.rs
├── scenario_comparison.rs
└── comparability_validation.rs
```

Analytics shall distinguish percentage change from percentage-point change.

An increase in profit margin from 10% to 15% represents five percentage points or a 50% relative increase.

These are not interchangeable.

### 25\. Balanced scorecards

```text
src/scorecards/
├── mod.rs
├── scorecard.rs
├── scorecard_definition.rs
├── scorecard_registry.rs
├── scorecard_version.rs
├── perspective.rs
├── objective.rs
├── indicator_reference.rs
├── weighting.rs
├── normalisation.rs
├── achievement.rs
├── scoring_methodology.rs
├── score_aggregation.rs
├── missing_indicator.rs
├── scorecard_result.rs
├── scorecard_explanation.rs
└── scorecard_history.rs
```

Scorecards shall support financial, customer, operational, workforce, environmental, governance, innovation and custom perspectives.

Weights and scoring rules shall be explicit.

A weighted average score may be calculated as:

S=\\frac{\\sum_i w_i s_i}{\\sum_i w_i}

The calculation must reject or explicitly handle an invalid total weight.

Percentage values must not be multiplied by 100 twice.

### 26\. Performance indicators

```text
src/indicators/
├── mod.rs
├── indicator.rs
├── indicator_definition.rs
├── indicator_registry.rs
├── indicator_type.rs
├── leading_indicator.rs
├── lagging_indicator.rs
├── key_performance_indicator.rs
├── key_risk_indicator_reference.rs
├── key_result_indicator.rs
├── indicator_direction.rs
├── indicator_threshold.rs
├── indicator_target.rs
├── indicator_status.rs
├── indicator_history.rs
└── indicator_evidence.rs
```

Indicators shall support higher-is-better, lower-is-better, exact-target, target-range and informational evaluation.

Zero or negative targets shall be interpreted according to the metric's methodology, not automatically treated as achieved.

### 27\. Financial analytics

```text
src/financial/
├── mod.rs
├── financial_analysis.rs
├── financial_context.rs
├── financial_statement_reference.rs
├── financial_position_analysis.rs
├── financial_performance_analysis.rs
├── financial_structure_analysis.rs
├── common_size_analysis.rs
├── horizontal_analysis.rs
├── vertical_analysis.rs
├── financial_trend_analysis.rs
├── earnings_quality.rs
├── cash_conversion_analysis.rs
├── capital_structure_analysis.rs
├── financial_health_profile.rs
└── financial_analysis_result.rs
```

Financial analytics shall consume authoritative financial statements and balances.

It shall not independently recognise transactions, construct competing financial statements or maintain another chart of accounts.

### 28\. Profitability analytics

```text
src/profitability/
├── mod.rs
├── gross_profit_margin.rs
├── operating_profit_margin.rs
├── net_profit_margin.rs
├── contribution_margin.rs
├── ebit_margin.rs
├── ebitda_margin.rs
├── return_on_assets.rs
├── return_on_equity.rs
├── return_on_capital_employed.rs
├── return_on_invested_capital.rs
├── economic_profit_reference.rs
├── dupont_analysis.rs
├── product_profitability.rs
├── customer_profitability.rs
├── segment_profitability.rs
├── project_profitability.rs
└── profitability_drivers.rs
```

Gross profit margin and net profit margin must remain distinct.

\\text{Gross margin}=\\frac{\\text{Gross profit}}{\\text{Revenue}}\\text{Net margin}=\\frac{\\text{Net profit}}{\\text{Revenue}}

Missing or zero denominators require explicit analytical status.

### 29\. Liquidity analytics

```text
src/liquidity/
├── mod.rs
├── current_ratio.rs
├── quick_ratio.rs
├── cash_ratio.rs
├── operating_cash_flow_ratio.rs
├── liquidity_gap.rs
├── liquidity_coverage_reference.rs
├── cash_runway.rs
├── cash_adequacy.rs
├── liquidity_trend.rs
├── liquidity_concentration.rs
├── short_term_obligation_coverage.rs
└── liquidity_profile.rs
```

Treasury shall own liquidity management and funding operations.

Analytics shall interpret liquidity measurements and historical performance.

### 30\. Solvency analytics

```text
src/solvency/
├── mod.rs
├── debt_to_equity.rs
├── debt_to_assets.rs
├── equity_ratio.rs
├── interest_coverage.rs
├── debt_service_coverage.rs
├── leverage_analysis.rs
├── capital_adequacy_reference.rs
├── obligation_maturity_profile.rs
├── covenant_reference.rs
├── solvency_trend.rs
└── solvency_profile.rs
```

Regulatory capital calculations and formal solvency assessments shall remain with their appropriate specialist components.

Analytics shall not claim that a single ratio establishes whether an organisation is legally solvent.

### 31\. Efficiency analytics

```text
src/efficiency/
├── mod.rs
├── asset_turnover.rs
├── inventory_turnover.rs
├── receivable_turnover.rs
├── payable_turnover.rs
├── capital_turnover.rs
├── operating_efficiency.rs
├── resource_efficiency.rs
├── cost_efficiency.rs
├── process_efficiency.rs
├── capacity_utilisation.rs
└── efficiency_profile.rs
```

Reusable ratio calculations already present in the calculations layer shall be reconciled and reused rather than copied.

### 32\. Growth analytics

```text
src/growth/
├── mod.rs
├── revenue_growth.rs
├── profit_growth.rs
├── asset_growth.rs
├── equity_growth.rs
├── customer_growth.rs
├── organic_growth.rs
├── acquisition_growth.rs
├── compound_growth.rs
├── sustainable_growth_reference.rs
├── growth_decomposition.rs
└── growth_profile.rs
```

Compound growth calculations shall consume Financial Mathematics.

Negative or zero starting values shall receive mathematically appropriate handling rather than invalid compound growth results.

### 33\. Working capital analytics

```text
src/working_capital/
├── mod.rs
├── working_capital_reference.rs
├── working_capital_analysis.rs
├── working_capital_trend.rs
├── operating_cycle.rs
├── cash_conversion_cycle.rs
├── inventory_days.rs
├── receivable_days.rs
├── payable_days.rs
├── working_capital_intensity.rs
├── working_capital_drivers.rs
└── working_capital_profile.rs
```

The cash conversion cycle may be expressed as:

CCC=DIO+DSO-DPO

Each component shall use compatible periods and appropriately defined denominators.

No universal 45-day DSO shall be hardcoded.

### 34\. Cash flow analytics

```text
src/cash_flow/
├── mod.rs
├── cash_flow_reference.rs
├── inflow_analysis.rs
├── outflow_analysis.rs
├── operating_cash_flow.rs
├── investing_cash_flow.rs
├── financing_cash_flow.rs
├── free_cash_flow_reference.rs
├── cash_flow_volatility.rs
├── cash_flow_seasonality.rs
├── cash_flow_concentration.rs
├── cash_flow_sustainability.rs
├── cash_flow_forecast_reference.rs
└── cash_flow_profile.rs
```

Accounting shall own authoritative cash flow statements.

Treasury shall own cash management.

Analytics shall interpret cash flow performance.

### 35\. Receivables analytics

```text
src/receivables/
├── mod.rs
├── receivable_dataset.rs
├── receivable_ageing.rs
├── ageing_policy.rs
├── overdue_analysis.rs
├── collection_performance.rs
├── days_sales_outstanding.rs
├── receivable_turnover.rs
├── customer_concentration.rs
├── payment_behaviour.rs
├── collection_trend.rs
├── disputed_receivables.rs
├── impairment_reference.rs
└── receivable_profile.rs
```

Receivable ageing shall use actual due dates and the requested effective date.

Expected credit loss models shall remain with the appropriate Accounting, Risk, Statistics and Valuation components.

### 36\. Payables analytics

```text
src/payables/
├── mod.rs
├── payable_dataset.rs
├── payable_ageing.rs
├── ageing_policy.rs
├── overdue_analysis.rs
├── payment_performance.rs
├── days_payable_outstanding.rs
├── payable_turnover.rs
├── supplier_concentration.rs
├── payment_term_analysis.rs
├── discount_utilisation.rs
├── payment_trend.rs
├── disputed_payables.rs
└── payable_profile.rs
```

Ageing buckets shall be mutually exclusive unless an explicitly labelled cumulative analysis is requested.

| Example ageing bucket     | Outstanding amount |
| ------------------------- | ------------------ |
| Not yet due               | $15,000            |
| 1–30 days overdue         | $20,000            |
| 31–60 days overdue        | $12,000            |
| 61–90 days overdue        | $8,000             |
| More than 90 days overdue | $5,000             |
| Total                     | $60,000            |

Bucket totals must reconcile to the applicable outstanding amount, including the appropriate treatment of tax, credits and adjustments.

### 37\. Revenue analytics

```text
src/revenue/
├── mod.rs
├── revenue_dataset.rs
├── revenue_composition.rs
├── revenue_growth.rs
├── revenue_concentration.rs
├── recurring_revenue.rs
├── non_recurring_revenue.rs
├── revenue_by_product.rs
├── revenue_by_customer.rs
├── revenue_by_channel.rs
├── revenue_by_region.rs
├── revenue_seasonality.rs
├── price_volume_mix.rs
├── revenue_quality.rs
└── revenue_profile.rs
```

Revenue recognition shall remain with Accounting.

Analytics shall not independently determine when revenue has been earned.

### 38\. Expenditure analytics

```text
src/expenditure/
├── mod.rs
├── expenditure_dataset.rs
├── expenditure_classification.rs
├── expenditure_composition.rs
├── expenditure_trend.rs
├── recurring_expenditure.rs
├── discretionary_expenditure.rs
├── committed_expenditure.rs
├── expenditure_concentration.rs
├── supplier_expenditure.rs
├── departmental_expenditure.rs
├── expenditure_variance.rs
├── expenditure_drivers.rs
└── expenditure_profile.rs
```

Expenditure analysis shall support personal spending, household expenses, business operating costs and government expenditure.

### 39\. Inventory analytics

```text
src/inventory/
├── mod.rs
├── inventory_dataset.rs
├── inventory_turnover.rs
├── inventory_days.rs
├── inventory_ageing.rs
├── slow_moving_inventory.rs
├── obsolete_inventory_reference.rs
├── stockout_analysis.rs
├── overstock_analysis.rs
├── inventory_concentration.rs
├── inventory_classification.rs
├── abc_analysis.rs
├── xyz_analysis.rs
├── demand_profile.rs
├── inventory_service_level.rs
└── inventory_performance.rs
```

Inventory authorities shall retain responsibility for stock movements, reservations, quantity balances and valuation.

Analytics shall interpret inventory performance.

### 40\. Costing analytics

```text
src/costing/
├── mod.rs
├── cost_dataset.rs
├── cost_structure.rs
├── fixed_variable_cost_analysis.rs
├── cost_driver_analysis.rs
├── unit_cost_analysis.rs
├── marginal_cost_reference.rs
├── contribution_analysis.rs
├── break_even_reference.rs
├── cost_volume_profit_analysis.rs
├── cost_centre_performance.rs
├── overhead_analysis.rs
├── activity_cost_analysis.rs
└── cost_performance.rs
```

Costing shall own cost allocation and cost calculation methodologies.

Analytics shall consume those results and provide comparative, diagnostic and decision-support analysis.

### 41\. Budget analytics

```text
src/budgeting/
├── mod.rs
├── budget_reference.rs
├── budget_dataset.rs
├── actual_vs_budget.rs
├── budget_utilisation.rs
├── budget_execution.rs
├── budget_remaining.rs
├── commitment_reference.rs
├── budget_trend.rs
├── budget_accuracy.rs
├── budget_performance.rs
├── budget_scenario_reference.rs
└── budget_analysis_result.rs
```

Budgeting shall retain ownership of budget creation, approval, revision, allocation, appropriation and administration.

Analytics shall provide performance analysis against approved budgets.

### 42\. Variance analytics

```text
src/variance/
├── mod.rs
├── variance_request.rs
├── variance_context.rs
├── variance_definition.rs
├── absolute_variance.rs
├── relative_variance.rs
├── favourable_unfavourable.rs
├── variance_materiality.rs
│
├── financial/
│   ├── mod.rs
│   ├── revenue_variance.rs
│   ├── expenditure_variance.rs
│   ├── profit_variance.rs
│   ├── cash_flow_variance.rs
│   └── exchange_rate_variance.rs
│
├── operational/
│   ├── mod.rs
│   ├── price_variance.rs
│   ├── volume_variance.rs
│   ├── mix_variance.rs
│   ├── yield_variance.rs
│   ├── efficiency_variance.rs
│   ├── material_variance.rs
│   ├── labour_variance.rs
│   └── overhead_variance.rs
│
└── explanation/
    ├── mod.rs
    ├── variance_decomposition.rs
    ├── contributing_factors.rs
    ├── unexplained_variance.rs
    └── reconciliation.rs
```

The existing `calculations/variance/` and Cost Accounting calculations shall remain authoritative for reusable variance mathematics until an approved consolidation establishes a different owner.

### 43\. Forecasting

```text
src/forecasting/
├── mod.rs
├── forecast_request.rs
├── forecast_objective.rs
├── forecast_context.rs
├── forecast_horizon.rs
├── forecast_frequency.rs
├── forecast_input.rs
├── forecast_model_reference.rs
├── forecast_assumptions.rs
│
├── applications/
│   ├── mod.rs
│   ├── revenue_forecast.rs
│   ├── expenditure_forecast.rs
│   ├── profit_forecast.rs
│   ├── cash_flow_forecast.rs
│   ├── demand_forecast.rs
│   ├── inventory_forecast.rs
│   ├── resource_forecast.rs
│   └── economic_forecast.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── backtesting_request.rs
│   ├── forecast_error_reference.rs
│   ├── forecast_bias.rs
│   ├── model_comparison.rs
│   ├── interval_coverage.rs
│   └── forecast_reliability.rs
│
└── results/
    ├── mod.rs
    ├── forecast_result.rs
    ├── forecast_interval.rs
    ├── forecast_snapshot.rs
    ├── forecast_explanation.rs
    └── forecast_revision.rs
```

Statistics shall own forecasting algorithms, including moving averages, exponential smoothing, regression, time-series models and applicable machine-learning mathematics.

Analytics shall coordinate their application to economic questions.

### Illustrative revenue forecast

Historical observations and projected outcomes · USD thousands Synthetic demonstration. Forecasts must remain distinguishable from actual transactions and authoritative financial balances.

### 44\. Scenario analytics

```text
src/scenarios/
├── mod.rs
├── scenario.rs
├── scenario_definition.rs
├── scenario_registry.rs
├── scenario_assumptions.rs
├── scenario_baseline.rs
├── scenario_variable.rs
├── scenario_dependency.rs
├── scenario_constraint.rs
├── scenario_execution.rs
├── scenario_result.rs
├── scenario_comparison.rs
│
├── types/
│   ├── mod.rs
│   ├── baseline.rs
│   ├── optimistic.rs
│   ├── adverse.rs
│   ├── stress_reference.rs
│   ├── counterfactual.rs
│   └── custom.rs
│
└── history/
    ├── mod.rs
    ├── scenario_snapshot.rs
    ├── scenario_revision.rs
    └── reconstruction.rs
```

Scenarios shall be isolated from authoritative financial records.

A simulated purchase, loan or expenditure must not create a real journal entry.

### 45\. Sensitivity analytics

```text
src/sensitivity/
├── mod.rs
├── sensitivity_request.rs
├── sensitivity_variable.rs
├── sensitivity_range.rs
├── sensitivity_methodology.rs
├── one_way_analysis.rs
├── multi_way_analysis.rs
├── elasticity_reference.rs
├── break_even_sensitivity.rs
├── scenario_sensitivity.rs
├── sensitivity_result.rs
└── sensitivity_explanation.rs
```

### Illustrative profitability sensitivity

Revenue

Variable costs as a share of revenue

55%

Fixed costs

Projected operating profit

Operating margin

### 15.0%

Break-even revenue

Illustrative scenario only. Changing these inputs does not change actual financial records.

### 46\. Investment analytics

```text
src/investment/
├── mod.rs
├── portfolio_reference.rs
├── investment_dataset.rs
├── investment_performance.rs
├── return_reference.rs
├── time_weighted_return_reference.rs
├── money_weighted_return_reference.rs
├── benchmark_comparison.rs
├── asset_allocation_analysis.rs
├── investment_concentration.rs
├── performance_attribution.rs
├── income_analysis.rs
├── realised_unrealised_analysis.rs
├── risk_adjusted_return_reference.rs
└── investment_profile.rs
```

Investment shall own portfolios, positions, holdings and investment lifecycle operations.

Financial Mathematics and Valuation shall own applicable return and measurement calculations.

Analytics shall provide comparative interpretation and cross-domain analysis.

### 47\. Treasury analytics

```text
src/treasury/
├── mod.rs
├── treasury_snapshot_reference.rs
├── cash_position_analysis.rs
├── liquidity_performance.rs
├── funding_cost_analysis.rs
├── debt_maturity_analysis.rs
├── foreign_exchange_exposure_reference.rs
├── bank_fee_analysis.rs
├── interest_expense_analysis.rs
├── treasury_investment_analysis.rs
├── cash_concentration.rs
└── treasury_performance.rs
```

The existing Treasury analytics functionality shall be consumed through approved contracts.

Analytics shall not maintain another treasury position register.

### 48\. Asset analytics

```text
src/assets/
├── mod.rs
├── asset_dataset.rs
├── asset_composition.rs
├── asset_age_profile.rs
├── asset_utilisation.rs
├── asset_turnover.rs
├── asset_condition_reference.rs
├── depreciation_analysis.rs
├── impairment_reference.rs
├── asset_replacement_profile.rs
├── capital_expenditure_analysis.rs
├── asset_concentration.rs
└── asset_performance.rs
```

Assets shall own asset administration, while Analytics shall interpret asset performance and utilisation.

### 49\. Liability analytics

```text
src/liabilities/
├── mod.rs
├── liability_dataset.rs
├── liability_composition.rs
├── liability_maturity.rs
├── liability_concentration.rs
├── financing_cost_analysis.rs
├── obligation_coverage.rs
├── provision_analysis.rs
├── contingent_exposure_reference.rs
├── liability_trend.rs
└── liability_profile.rs
```

Liabilities shall own obligation administration. Accounting shall own financial recognition.

### 50\. Ownership analytics

```text
src/ownership/
├── mod.rs
├── ownership_dataset.rs
├── ownership_structure.rs
├── ownership_concentration.rs
├── beneficial_interest_reference.rs
├── ownership_change_analysis.rs
├── dilution_analysis.rs
├── voting_concentration.rs
├── distribution_analysis.rs
└── ownership_profile.rs
```

Ownership shall remain authoritative for legal and beneficial ownership records.

### 51\. Insurance analytics

```text
src/insurance/
├── mod.rs
├── insurance_dataset.rs
├── premium_analysis.rs
├── claims_analysis.rs
├── loss_ratio_reference.rs
├── expense_ratio_reference.rs
├── combined_ratio_reference.rs
├── underwriting_performance.rs
├── claims_frequency_reference.rs
├── claims_severity_reference.rs
├── retention_analysis.rs
├── reinsurance_performance.rs
├── reserve_adequacy_reference.rs
└── insurance_profile.rs
```

Insurance shall own policy administration, underwriting, claims and reinsurance operations.

Actuarial shall own applicable insurance mathematics.

Analytics shall interpret their outputs without reproducing the actuarial engine.

### 52\. Pension analytics

```text
src/pensions/
├── mod.rs
├── pension_dataset.rs
├── contribution_analysis.rs
├── benefit_payment_analysis.rs
├── funding_position_reference.rs
├── funded_ratio_reference.rs
├── participant_profile.rs
├── demographic_projection_reference.rs
├── investment_performance_reference.rs
├── actuarial_result_reference.rs
├── pension_cost_analysis.rs
└── pension_performance.rs
```

Pensions shall own pension scheme administration.

Actuarial shall own mortality, longevity, benefit projections and actuarial funding mathematics.

Analytics shall interpret pension performance and identify material changes.

### 53\. Actuarial integration

The actual repository contains the previously drafted [ACTUARIAL-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md?utm_source=chatgpt.com).

Its opening sections establish actuarial mathematics as an independent common foundation.

```text
src/actuarial_integration/
├── mod.rs
├── actuarial_provider.rs
├── actuarial_request.rs
├── actuarial_result_reference.rs
├── actuarial_model_reference.rs
├── assumption_set_reference.rs
├── actuarial_snapshot.rs
│
├── insurance/
│   ├── mod.rs
│   ├── expected_claims.rs
│   ├── loss_distribution_reference.rs
│   ├── claims_development_reference.rs
│   ├── reserve_analysis.rs
│   └── underwriting_analysis.rs
│
├── pensions/
│   ├── mod.rs
│   ├── benefit_projection_reference.rs
│   ├── mortality_projection_reference.rs
│   ├── longevity_projection_reference.rs
│   ├── funding_analysis.rs
│   └── assumption_sensitivity.rs
│
├── obligations/
│   ├── mod.rs
│   ├── uncertain_obligation_reference.rs
│   ├── expected_cash_flow_reference.rs
│   ├── catastrophe_loss_reference.rs
│   └── long_term_exposure.rs
│
└── interpretation/
    ├── mod.rs
    ├── actual_vs_expected.rs
    ├── actuarial_variance.rs
    ├── assumption_change_analysis.rs
    ├── uncertainty_explanation.rs
    └── actuarial_evidence.rs
```

### 53.1 Authoritative responsibility

| Capability                        | Owner                 |
| --------------------------------- | --------------------- |
| Mortality tables                  | Actuarial             |
| Survival mathematics              | Actuarial             |
| Insurance loss distributions      | Actuarial             |
| Claims reserving mathematics      | Actuarial             |
| Pension actuarial projections     | Actuarial             |
| General probability distributions | Statistics            |
| Discounting mathematics           | Financial Mathematics |
| Financial measurement             | Valuation             |
| Insurance administration          | Insurance             |
| Pension administration            | Pensions              |
| Financial recognition             | Accounting            |
| Performance interpretation        | Analytics             |

Analytics shall never implement another mortality model, actuarial reserving engine or pension valuation engine.

### 54\. Statistics integration

The repository contains [STATISTICS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/efc536062b51dcdcc30b72a6e352d212758e25fd/rust/crates/common/statistics/STATISTICS-DESIGN.md?utm_source=chatgpt.com).

```text
src/statistics_integration/
├── mod.rs
├── statistical_provider.rs
├── statistical_request.rs
├── statistical_result_reference.rs
├── statistical_model_reference.rs
├── descriptive_statistics.rs
├── distribution_reference.rs
├── percentile_reference.rs
├── correlation_reference.rs
├── regression_reference.rs
├── hypothesis_test_reference.rs
├── sampling_reference.rs
├── confidence_interval_reference.rs
├── time_series_reference.rs
├── forecasting_reference.rs
├── simulation_reference.rs
├── uncertainty_reference.rs
└── statistical_evidence.rs
```

Statistics shall own general mathematical algorithms.

Analytics shall own their economic interpretation.

For example, Statistics calculates the median of a valid dataset. Analytics determines which organisations, periods, currencies and accounting definitions belong in the comparable dataset.

### 55\. Valuation integration

```text
src/valuation_integration/
├── mod.rs
├── valuation_request.rs
├── valuation_result_reference.rs
├── valuation_methodology_reference.rs
├── valuation_date.rs
├── market_value_analysis.rs
├── carrying_value_comparison.rs
├── valuation_change_analysis.rs
├── valuation_driver_analysis.rs
├── valuation_sensitivity.rs
├── valuation_uncertainty.rs
└── valuation_evidence.rs
```

Analytics shall not independently calculate an authoritative asset valuation when Valuation owns the applicable model.

It shall analyse the valuation results and their changes.

### 56\. Risk integration

```text
src/risk_integration/
├── mod.rs
├── risk_profile_reference.rs
├── risk_metric_reference.rs
├── risk_exposure_analysis.rs
├── risk_concentration_analysis.rs
├── risk_adjusted_performance.rs
├── risk_limit_reference.rs
├── risk_limit_utilisation.rs
├── stress_result_reference.rs
├── scenario_result_reference.rs
├── risk_trend.rs
├── emerging_risk_indicators.rs
└── risk_evidence.rs
```

Risk shall own formal risk models, risk assessments, risk appetite and risk governance.

Analytics shall provide performance interpretation, comparative exposure analysis and supporting indicators.

### 57\. Environmental analytics

```text
src/environmental/
├── mod.rs
├── environmental_dataset.rs
├── emission_performance.rs
├── energy_performance.rs
├── water_performance.rs
├── material_efficiency.rs
├── waste_performance.rs
├── biodiversity_indicator_reference.rs
├── natural_capital_reference.rs
├── environmental_cost_analysis.rs
├── environmental_target_performance.rs
├── sustainability_comparison.rs
└── environmental_profile.rs
```

Environmental shall own environmental observations, methodologies, resources, emissions and obligations.

Analytics shall interpret environmental performance and its relationships with economic and financial information.

It shall not reproduce greenhouse gas inventories, carbon credit administration or environmental measurement engines.

### 58\. Taxation analytics

```text
src/taxation/
├── mod.rs
├── taxation_dataset.rs
├── tax_expense_analysis.rs
├── effective_tax_rate.rs
├── cash_tax_analysis.rs
├── tax_payment_trend.rs
├── tax_jurisdiction_comparison.rs
├── tax_exposure_reference.rs
├── tax_variance.rs
└── taxation_profile.rs
```

Taxation shall determine legal tax calculations and obligations.

Analytics shall interpret taxation information without introducing another tax engine.

### 59\. Workforce analytics

```text
src/workforce/
├── mod.rs
├── workforce_dataset.rs
├── headcount_analysis.rs
├── labour_cost_analysis.rs
├── workforce_productivity.rs
├── overtime_analysis.rs
├── absence_analysis.rs
├── employee_turnover.rs
├── retention_analysis.rs
├── compensation_distribution.rs
├── benefits_cost_analysis.rs
├── workforce_capacity.rs
└── workforce_profile.rs
```

Payroll and applicable workforce components shall remain authoritative for employment, compensation, leave and benefit records.

Analytics shall enforce appropriate privacy restrictions on individual employee information.

### 60\. Customer analytics

```text
src/customer/
├── mod.rs
├── customer_dataset.rs
├── customer_segmentation.rs
├── customer_acquisition.rs
├── customer_retention.rs
├── customer_churn.rs
├── customer_lifetime_value_reference.rs
├── customer_profitability.rs
├── purchase_frequency.rs
├── average_transaction_value.rs
├── customer_concentration.rs
├── customer_payment_behaviour.rs
└── customer_profile.rs
```

Customer lifetime value shall identify its assumptions, time horizon and discounting methodology.

It must not be presented as a recognised financial asset merely because an analytical estimate exists.

### 61\. Supplier analytics

```text
src/supplier/
├── mod.rs
├── supplier_dataset.rs
├── supplier_expenditure.rs
├── supplier_concentration.rs
├── supplier_delivery_performance.rs
├── supplier_quality.rs
├── supplier_payment_analysis.rs
├── supplier_dependency.rs
├── procurement_efficiency.rs
├── supplier_risk_reference.rs
└── supplier_profile.rs
```

Supplier administration and procurement shall remain with their applicable authorities.

### 62\. Operational analytics

```text
src/operational/
├── mod.rs
├── operational_dataset.rs
├── process_performance.rs
├── transaction_throughput.rs
├── process_cycle_time.rs
├── service_delivery.rs
├── capacity_analysis.rs
├── resource_utilisation.rs
├── quality_analysis.rs
├── error_rate.rs
├── rework_analysis.rs
├── operational_bottleneck.rs
├── operational_cost.rs
└── operational_profile.rs
```

These are economic and organisational operational analytics.

Technical application telemetry, infrastructure monitoring and system observability shall remain with their appropriate infrastructure components.

### 63\. Productivity analytics

```text
src/productivity/
├── mod.rs
├── productivity_measure.rs
├── labour_productivity.rs
├── capital_productivity.rs
├── material_productivity.rs
├── energy_productivity.rs
├── resource_productivity.rs
├── total_factor_productivity_reference.rs
├── productivity_growth.rs
├── productivity_comparison.rs
└── productivity_profile.rs
```

Productivity measures shall identify the applicable outputs, inputs, measurement basis and economic context.

### 64\. Project analytics

```text
src/projects/
├── mod.rs
├── project_dataset.rs
├── project_cost_analysis.rs
├── project_revenue_analysis.rs
├── project_profitability.rs
├── schedule_performance.rs
├── cost_performance.rs
├── earned_value_reference.rs
├── project_budget_variance.rs
├── completion_forecast.rs
├── project_resource_utilisation.rs
└── project_performance.rs
```

Project administration shall remain with the appropriate project or operational authority.

### 65\. Personal analytics

```text
src/personal/
├── mod.rs
├── personal_financial_profile.rs
├── income_analysis.rs
├── spending_analysis.rs
├── spending_patterns.rs
├── savings_rate.rs
├── net_worth_analysis.rs
├── debt_burden.rs
├── emergency_fund_coverage.rs
├── recurring_expenses.rs
├── financial_goal_progress.rs
├── personal_cash_flow.rs
├── purchasing_power.rs
└── personal_financial_trends.rs
```

Personal Analytics shall support users without requiring company-oriented terminology.

It shall distinguish descriptive financial information from personalised investment or financial recommendations.

### 66\. Household analytics

```text
src/household/
├── mod.rs
├── household_financial_profile.rs
├── household_income.rs
├── household_expenditure.rs
├── shared_expense_analysis.rs
├── household_savings.rs
├── household_debt.rs
├── household_budget_performance.rs
├── household_resource_consumption.rs
├── household_goal_progress.rs
├── household_affordability.rs
└── household_financial_trends.rs
```

Household analytics shall respect individual member permissions and confidential personal Books.

Membership in a household must not automatically grant access to every member's private financial information.

### 67\. Community analytics

```text
src/community/
├── mod.rs
├── community_financial_profile.rs
├── contribution_analysis.rs
├── membership_participation.rs
├── community_fund_performance.rs
├── community_project_performance.rs
├── resource_distribution.rs
├── assistance_programme_analysis.rs
├── community_sustainability.rs
├── community_growth.rs
└── community_performance.rs
```

Community analytics shall support geographically distributed communities without requiring members to reside in one jurisdiction.

### 68\. Public-sector analytics

```text
src/public_sector/
├── mod.rs
├── government_dataset.rs
├── fiscal_performance.rs
├── public_revenue_analysis.rs
├── public_expenditure_analysis.rs
├── appropriation_performance.rs
├── public_debt_analysis.rs
├── fiscal_balance_reference.rs
├── public_asset_analysis.rs
├── public_service_efficiency.rs
├── programme_performance.rs
├── regional_performance.rs
├── public_investment_analysis.rs
├── social_protection_analysis.rs
├── environmental_account_reference.rs
└── public_sector_profile.rs
```

Government analytics shall support applicable IPSAS, Government Finance Statistics and national reporting methodologies.

Analytics shall not duplicate government accounting or national statistical compilation engines.

### 69\. International analytics

```text
src/international/
├── mod.rs
├── international_dataset.rs
├── multinational_comparison.rs
├── cross_border_performance.rs
├── currency_normalisation.rs
├── inflation_normalisation.rs
├── purchasing_power_reference.rs
├── jurisdiction_comparison.rs
├── international_programme_analysis.rs
├── regional_aggregation.rs
├── global_aggregation.rs
└── international_profile.rs
```

International comparisons shall identify exchange-rate, inflation, purchasing-power and accounting-basis assumptions.

### 70\. Industry analytics

```text
src/industry/
├── mod.rs
├── industry_reference.rs
├── industry_profile.rs
├── industry_metric_registry.rs
├── industry_benchmark.rs
├── industry_comparability.rs
│
├── profiles/
│   ├── mod.rs
│   ├── agriculture.rs
│   ├── mining.rs
│   ├── manufacturing.rs
│   ├── construction.rs
│   ├── retail.rs
│   ├── wholesale.rs
│   ├── transport.rs
│   ├── hospitality.rs
│   ├── healthcare.rs
│   ├── education.rs
│   ├── technology.rs
│   ├── banking.rs
│   ├── insurance.rs
│   ├── energy.rs
│   ├── telecommunications.rs
│   ├── professional_services.rs
│   ├── public_administration.rs
│   └── custom.rs
│
└── mappings/
    ├── mod.rs
    ├── classification_reference.rs
    ├── metric_applicability.rs
    └── sector_comparison.rs
```

The industry profiles above are illustrative starting modules, not an exhaustive list.

Industry classifications shall reference the common Classification foundation.

New industries and economic activities shall be supported through extensible profiles.

### 71\. Economic analytics

```text
src/economic/
├── mod.rs
├── economic_dataset.rs
├── economic_activity_analysis.rs
├── production_analysis.rs
├── consumption_analysis.rs
├── investment_analysis.rs
├── savings_analysis.rs
├── trade_analysis.rs
├── employment_indicator_reference.rs
├── inflation_indicator_reference.rs
├── productivity_indicator_reference.rs
├── national_accounts_reference.rs
├── economic_sector_analysis.rs
└── economic_profile.rs
```

Analytics shall consume authoritative economic statistics and applicable national accounts.

It shall not claim to measure an entire economy from an incomplete collection of Vimbai Books.

### 72\. Anomaly detection

```text
src/anomalies/
├── mod.rs
├── anomaly.rs
├── anomaly_definition.rs
├── anomaly_context.rs
├── anomaly_detection_request.rs
├── anomaly_methodology.rs
├── statistical_anomaly_reference.rs
├── threshold_anomaly.rs
├── trend_anomaly.rs
├── seasonal_anomaly.rs
├── relationship_anomaly.rs
├── duplicate_pattern.rs
├── anomaly_severity.rs
├── anomaly_evidence.rs
├── anomaly_review.rs
└── anomaly_resolution_reference.rs
```

An anomaly shall represent an observation requiring attention, not proof of fraud or misconduct.

Security, Audit and Risk shall handle applicable investigations and formal assessments.

### 73\. Performance attribution

```text
src/attribution/
├── mod.rs
├── attribution_request.rs
├── attribution_methodology.rs
├── contribution.rs
├── driver.rs
├── price_effect.rs
├── volume_effect.rs
├── mix_effect.rs
├── currency_effect.rs
├── inflation_effect.rs
├── allocation_effect.rs
├── selection_effect.rs
├── interaction_effect.rs
├── unexplained_effect.rs
└── attribution_reconciliation.rs
```

Attribution results shall reconcile to the total change under the declared methodology.

Unexplained differences must remain visible.

### 74\. Segmentation and cohorts

```text
src/segmentation/
├── mod.rs
├── segment.rs
├── segment_definition.rs
├── segment_membership.rs
├── segment_hierarchy.rs
├── segment_comparison.rs
├── segment_performance.rs
├── segment_contribution.rs
└── segment_validation.rs

src/cohorts/
├── mod.rs
├── cohort.rs
├── cohort_definition.rs
├── cohort_membership.rs
├── cohort_entry.rs
├── cohort_exit.rs
├── cohort_retention.rs
├── cohort_comparison.rs
├── cohort_performance.rs
└── cohort_history.rs
```

Segments and cohorts shall support customer groups, investment groups, product categories, organisational units and applicable economic populations.

Sensitive personal attributes shall not be used indiscriminately for profiling.

### 75\. Relationship analysis

```text
src/relationships/
├── mod.rs
├── relationship_definition.rs
├── relationship_graph_reference.rs
├── dependency_analysis.rs
├── concentration_analysis.rs
├── association_reference.rs
├── correlation_reference.rs
├── network_analysis_reference.rs
├── relationship_change.rs
└── relationship_evidence.rs
```

General graph infrastructure and statistical algorithms shall remain outside Analytics.

Analytics shall define the economic questions and interpret the resulting relationships.

### 76\. Materiality

```text
src/materiality/
├── mod.rs
├── analytical_materiality.rs
├── materiality_context.rs
├── materiality_threshold.rs
├── absolute_materiality.rs
├── relative_materiality.rs
├── qualitative_materiality.rs
├── cumulative_materiality.rs
├── materiality_assessment.rs
└── materiality_evidence.rs
```

Analytical materiality shall help users prioritise significant changes.

Formal accounting and audit materiality shall remain with Accounting and Audit.

A small monetary amount may still be significant because of its nature, recurrence or associated risk.

### 77\. Targets and objectives

```text
src/targets/
├── mod.rs
├── analytical_target.rs
├── target_definition.rs
├── target_registry.rs
├── target_baseline.rs
├── target_period.rs
├── target_direction.rs
├── target_range.rs
├── target_milestone.rs
├── target_progress.rs
├── target_variance.rs
├── target_trajectory.rs
├── target_revision.rs
└── target_history.rs
```

Targets shall preserve original baselines and subsequent approved revisions.

Users must be able to distinguish actual performance improvement from changes in the target definition.

### 78\. Analytical alerts

```text
src/alerts/
├── mod.rs
├── alert_definition.rs
├── alert_rule.rs
├── alert_condition.rs
├── alert_threshold.rs
├── alert_context.rs
├── alert_evaluation.rs
├── alert_severity.rs
├── alert_deduplication.rs
├── alert_suppression.rs
├── alert_evidence.rs
├── alert_lifecycle.rs
└── notification_request.rs
```

Analytics shall evaluate analytical alert conditions.

Notification delivery, scheduling and communication channels shall remain with their applicable infrastructure.

### 79\. Recommendations

```text
src/recommendations/
├── mod.rs
├── recommendation.rs
├── recommendation_context.rs
├── recommendation_rule.rs
├── recommendation_methodology.rs
├── recommendation_evidence.rs
├── recommendation_priority.rs
├── recommendation_alternative.rs
├── expected_benefit.rs
├── expected_cost.rs
├── recommendation_uncertainty.rs
├── recommendation_limitation.rs
├── recommendation_review.rs
└── recommendation_outcome.rs
```

Recommendations shall identify the observations, assumptions and reasoning supporting them.

They shall not guarantee financial outcomes.

### 80\. Vimbai Intelligence integration

```text
src/intelligence_integration/
├── mod.rs
├── analytical_fact.rs
├── analytical_finding.rs
├── analytical_signal.rs
├── analytical_pattern.rs
├── analytical_anomaly.rs
├── analytical_explanation.rs
├── analytical_recommendation.rs
├── intelligence_request.rs
├── intelligence_result_reference.rs
└── intelligence_evidence.rs
```

Analytics shall supply analytical facts to Vimbai Intelligence.

Intelligence shall coordinate reasoning across domains and identify relevant relationships.

| Analytics finding                               | Possible Intelligence interpretation                  |
| ----------------------------------------------- | ----------------------------------------------------- |
| Revenue growing but cash declining              | Investigate receivable collection and working capital |
| Inventory days increasing                       | Investigate slow-moving inventory                     |
| Gross margin improving but net margin declining | Investigate operating and financing expenses          |
| Household expenditure exceeding income          | Identify major spending drivers                       |
| Pension funding ratio declining                 | Examine actuarial and investment changes              |
| Environmental costs increasing                  | Examine resource use and remediation obligations      |
| Government budget execution below target        | Examine programme delivery and commitments            |

Analytics shall not duplicate the general Intelligence architecture.

### 81\. Reporting integration

```text
src/reporting_integration/
├── mod.rs
├── analytical_dataset_contract.rs
├── dashboard_data_request.rs
├── dashboard_data_result.rs
├── metric_card_data.rs
├── chart_dataset.rs
├── analytical_table.rs
├── comparative_dataset.rs
├── scorecard_dataset.rs
├── forecast_dataset.rs
├── drill_through_contract.rs
├── report_snapshot_reference.rs
└── presentation_metadata.rs
```

Analytics shall provide actual values and supporting datasets.

Reporting shall own report composition, document rendering, dashboard layouts, distribution and presentation.

### 81.1 Illustrative executive analytics

### Executive performance overview

Synthetic organisation · illustrative reporting period

Revenue

### $1,250,000

↑ 13.6%

Net profit

### $187,500

↑ 10.3%

Net profit margin

### 15.0%

Cash position

### $245,000

Current ratio

### 1.85

Receivable days

### 38 days

Revenue and expenditure

Illustrative presentation. The Analytics crate supplies data; Reporting and UI components render it.

Unlike the existing dashboard placeholders, production values shall originate from authorised analytical queries.

### 82\. Accounting integration

```text
src/accounting_integration/
├── mod.rs
├── accounting_dataset_contract.rs
├── accounting_basis_reference.rs
├── account_reference.rs
├── balance_reference.rs
├── trial_balance_reference.rs
├── financial_statement_reference.rs
├── income_statement_reference.rs
├── financial_position_reference.rs
├── cash_flow_statement_reference.rs
├── consolidation_reference.rs
├── accounting_adjustment_reference.rs
├── accounting_policy_reference.rs
├── restatement_reference.rs
└── accounting_reconciliation.rs
```

Accounting shall own recognition, classification, measurement application, financial statements and accounting adjustments.

Analytics shall consume authoritative accounting outputs.

Analytics must never silently change accounting information to make a performance result more favourable.

### 83\. Ledger Core integration

```text
src/ledger_integration/
├── mod.rs
├── ledger_dataset_contract.rs
├── ledger_snapshot_reference.rs
├── journal_reference.rs
├── posting_reference.rs
├── transaction_reference.rs
├── ledger_watermark.rs
├── ledger_integrity_reference.rs
├── reconciliation_reference.rs
├── analytical_drill_through.rs
└── ledger_evidence.rs
```

These shall be read-oriented analytical contracts.

They shall not implement financial posting.

The existing Ledger Core analytical endpoints require controlled reconciliation.

| Existing analytical responsibility | Proposed treatment                                    |
| ---------------------------------- | ----------------------------------------------------- |
| Payable ageing                     | Reconcile with payable analytics                      |
| Receivable ageing                  | Reconcile with receivable analytics                   |
| Financial dashboard calculations   | Reconcile with Analytics                              |
| General ledger summaries           | Consume authoritative accounting projections          |
| Journal integrity checks           | Retain in Ledger Core                                 |
| Debit and credit validation        | Correct and retain in authoritative ledger validation |
| Financial ratio interpretation     | Analytics                                             |
| Hash-chain verification            | Retain in Ledger Core                                 |

The migration must not weaken existing financial integrity guarantees.

### 84\. Economic event integration

```text
src/economic_events/
├── mod.rs
├── event_reference.rs
├── event_mapping.rs
├── financial_event.rs
├── operational_event.rs
├── environmental_event.rs
├── budget_event.rs
├── investment_event.rs
├── correction_event.rs
├── restatement_event.rs
├── metric_dependency_event.rs
├── projection_invalidation.rs
└── event_evidence.rs
```

Analytics shall consume authoritative economic events to maintain analytical projections.

It shall not create another universal event bus, event store or replication engine.

### 85\. Provenance and evidence

```text
src/provenance/
├── mod.rs
├── source_reference.rs
├── source_revision.rs
├── dataset_lineage.rs
├── transformation_lineage.rs
├── calculation_lineage.rs
├── methodology_reference.rs
├── assumption_reference.rs
├── external_data_reference.rs
├── source_licence.rs
└── provenance_manifest.rs

src/evidence/
├── mod.rs
├── evidence_reference.rs
├── observation_evidence.rs
├── accounting_evidence.rs
├── benchmark_evidence.rs
├── calculation_evidence.rs
├── forecast_evidence.rs
├── reconciliation_evidence.rs
└── evidence_completeness.rs
```

Every material analytical result shall be traceable to its authoritative sources.

### 86\. Explainability

```text
src/explainability/
├── mod.rs
├── explanation.rs
├── formula_explanation.rs
├── input_explanation.rs
├── assumption_explanation.rs
├── comparison_explanation.rs
├── benchmark_explanation.rs
├── forecast_explanation.rs
├── attribution_explanation.rs
├── uncertainty_explanation.rs
├── limitation_explanation.rs
├── calculation_trace.rs
└── drill_through_evidence.rs
```

A user viewing a net profit margin of 15% should be able to identify the formula, revenue amount, net profit amount, accounting period, currency and source statement.

Subject to authorisation, the user should be able to drill through to the underlying accounting records.

### 87\. Model governance

```text
src/model_governance/
├── mod.rs
├── model_reference.rs
├── model_registry_contract.rs
├── model_version.rs
├── model_purpose.rs
├── model_applicability.rs
├── model_assumptions.rs
├── model_validation_reference.rs
├── model_approval.rs
├── model_activation.rs
├── model_monitoring.rs
├── model_drift.rs
├── model_retirement.rs
└── model_history.rs
```

Analytics shall maintain the application context of analytical models.

General statistical and actuarial model implementations shall remain with their respective foundations.

### 88\. Data quality

```text
src/data_quality/
├── mod.rs
├── quality_assessment.rs
├── completeness.rs
├── accuracy.rs
├── consistency.rs
├── timeliness.rs
├── uniqueness.rs
├── comparability.rs
├── missing_observation.rs
├── invalid_observation.rs
├── stale_observation.rs
├── estimated_observation.rs
├── disputed_observation.rs
├── quality_threshold.rs
└── quality_report.rs
```

Analytical values shall distinguish actual zero from missing, undefined, unsupported, estimated, stale and unauthorised information.

An illustrative result contract is:

```rust
pub enum AnalyticalValue<T> {
    Observed(T),
    Derived(T),
    Estimated(T),
    Undefined,
    Missing,
    NotApplicable,
    InsufficientEvidence,
}
```

The final type shall follow the approved common value and error conventions.

### 89\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_request.rs
├── reconciliation_result.rs
├── accounting_reconciliation.rs
├── ledger_reconciliation.rs
├── budget_reconciliation.rs
├── dataset_reconciliation.rs
├── aggregation_reconciliation.rs
├── benchmark_reconciliation.rs
├── attribution_reconciliation.rs
├── forecast_reconciliation.rs
├── currency_reconciliation.rs
├── discrepancy.rs
└── reconciliation_evidence.rs
```

Analytical totals must reconcile with their authoritative source datasets.

Unresolved differences must be reported rather than concealed through undocumented balancing adjustments.

### 90\. Analytical execution

```text
src/execution/
├── mod.rs
├── execution_request.rs
├── execution_context.rs
├── execution_plan.rs
├── execution_strategy.rs
├── execution_budget.rs
├── execution_priority.rs
├── execution_checkpoint.rs
├── execution_progress.rs
├── execution_cancellation.rs
├── partial_result.rs
├── deterministic_reduction.rs
├── parallel_execution_contract.rs
├── distributed_execution_contract.rs
└── execution_result.rs
```

Analytics shall support local, parallel and distributed execution through approved runtime capabilities.

It shall not create another general task scheduler or distributed computing platform.

### 91\. Incremental analytics

```text
src/incremental/
├── mod.rs
├── dependency_index.rs
├── change_set.rs
├── affected_metric.rs
├── affected_partition.rs
├── incremental_aggregation.rs
├── incremental_projection.rs
├── delta_application.rs
├── correction_application.rs
├── projection_watermark.rs
├── projection_invalidation.rs
├── projection_rebuild.rs
└── incremental_verification.rs
```

When a transaction changes, Analytics shall identify the affected measures and update relevant projections.

It must not recalculate every metric across the entire organisation after every transaction.

### 91.1 End-to-end continuous processing

Authorised transaction

A transaction is entered into Vimbai.

Accounting and Ledger Core

Financial recognition, validation and durable recording occur.

Committed economic event

The authoritative change becomes available to downstream consumers.

Analytics dependency resolution

Identify affected measures, periods, dimensions and metrics.

Incremental analytical update

Recalculate only the affected analytical projections.

Reporting and Intelligence

Expose updated results with source watermarks and freshness information.

Financial recording shall not depend on every analytical projection succeeding.

If an analytical calculation fails, the authoritative transaction must remain correctly recorded. Analytics shall retry or rebuild the affected projection.

### 92\. Streaming analytics

```text
src/streaming/
├── mod.rs
├── analytical_stream.rs
├── stream_subscription.rs
├── stream_partition.rs
├── stream_window.rs
├── event_time.rs
├── processing_time.rs
├── watermark.rs
├── late_observation.rs
├── out_of_order_observation.rs
├── incremental_window.rs
├── backpressure_contract.rs
├── stream_checkpoint.rs
└── stream_recovery.rs
```

Streaming analytics shall support continuously arriving observations and financial events.

Late-arriving and corrected information must trigger appropriate analytical revisions.

### 93\. Caching

```text
src/caching/
├── mod.rs
├── analytical_cache_key.rs
├── cache_dependency.rs
├── cache_scope.rs
├── cache_version.rs
├── cache_freshness.rs
├── cache_invalidation.rs
├── cache_revalidation.rs
├── cache_consistency.rs
└── cache_policy.rs
```

Cached analytical results shall be invalidated when relevant source data, permissions, metric definitions or methodologies change.

General cache storage infrastructure shall remain outside the domain.

### 94\. Persistence

```text
src/persistence/
├── mod.rs
├── repository_contract.rs
├── metric_repository.rs
├── benchmark_repository.rs
├── peer_repository.rs
├── scorecard_repository.rs
├── analytical_snapshot_repository.rs
├── analytical_result_repository.rs
├── target_repository.rs
├── methodology_repository.rs
├── history_repository.rs
├── query_contract.rs
├── pagination.rs
├── streaming.rs
└── persistence_error.rs
```

The existing `vimbai_store` integration shall be preserved and progressively reconciled with approved storage contracts.

Database engines, physical indexing and transaction implementation shall remain with Storage.

### 95\. Concurrency

```text
src/concurrency/
├── mod.rs
├── concurrency_context.rs
├── expected_revision.rs
├── snapshot_consistency.rs
├── metric_revision_conflict.rs
├── benchmark_revision_conflict.rs
├── duplicate_calculation.rs
├── concurrent_projection_update.rs
├── idempotency_contract.rs
├── operation_ordering.rs
└── retry_classification.rs
```

Analytics shall prevent duplicated analytical effects and inconsistent source revisions.

Analytical queries must identify their consistency level and source watermark.

### 96\. Security integration

```text
src/security_integration/
├── mod.rs
├── security_context.rs
├── analytical_resource_descriptor.rs
├── dataset_access.rs
├── metric_access.rs
├── dimension_access.rs
├── field_access.rs
├── drill_through_access.rs
├── benchmark_access.rs
├── cross_book_access.rs
├── export_access.rs
├── sensitive_operation.rs
└── authorisation_reference.rs
```

Analytics must integrate with Vimbai's zero-trust architecture.

Access to an aggregate does not automatically grant access to its underlying individual records.

A user authorised to see total payroll expenditure may not be authorised to see individual salaries.

### 97\. Privacy-preserving analytics

```text
src/privacy/
├── mod.rs
├── privacy_context.rs
├── purpose_limitation.rs
├── data_minimisation.rs
├── sensitive_dimension.rs
├── personal_information.rs
├── confidential_metric.rs
├── cohort_disclosure.rs
├── small_group_suppression.rs
├── aggregation_disclosure.rs
├── reidentification_risk.rs
├── differencing_attack.rs
├── privacy_budget_reference.rs
├── anonymisation_reference.rs
└── privacy_evidence.rs
```

Industry benchmarking shall not require compulsory disclosure of private Book information.

Peer information may come from authorised public datasets, licensed providers, explicitly shared information or privacy-preserving aggregates.

The system shall guard against reconstructing confidential individual values through repeated aggregate queries.

General privacy mathematics and cryptography shall remain with approved foundations.

### 98\. Offline-first analytics

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── offline_capabilities.rs
├── local_dataset_snapshot.rs
├── local_metric_registry.rs
├── local_benchmark_snapshot.rs
├── local_analysis.rs
├── local_forecast.rs
├── local_scorecard.rs
├── deferred_analysis.rs
├── stale_external_data.rs
├── offline_result.rs
└── offline_reconciliation.rs
```

Users shall be able to perform supported analytical operations without an internet connection.

External benchmark data shall identify its freshness.

An offline device shall not pretend to possess current worldwide industry information when it only has an older local snapshot.

### 99\. Synchronisation and federation

```text
src/synchronisation/
├── mod.rs
├── synchronisation_contract.rs
├── analytical_change.rs
├── metric_revision.rs
├── benchmark_revision.rs
├── snapshot_revision.rs
├── projection_conflict.rs
├── dependency_conflict.rs
├── reconciliation_request.rs
└── synchronisation_evidence.rs

src/federation/
├── mod.rs
├── federation_context.rs
├── federated_dataset_reference.rs
├── federated_query_contract.rs
├── participating_scope.rs
├── aggregation_permission.rs
├── distributed_aggregate.rs
├── privacy_preserving_result.rs
├── incomplete_participation.rs
└── federation_evidence.rs
```

Independent organisations shall be able to participate in authorised federated analysis without surrendering unrestricted access to their databases.

Transport and replication shall remain with Synchronisation infrastructure.

### 100\. Recovery and resilience

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_query.rs
├── interrupted_calculation.rs
├── interrupted_import.rs
├── interrupted_projection.rs
├── checkpoint_recovery.rs
├── snapshot_recovery.rs
├── projection_rebuild.rs
├── cache_recovery.rs
├── reconciliation_recovery.rs
├── quarantine.rs
└── recovery_report.rs
```

Analytics shall recover from interrupted calculations, power failures, corrupted projections and incomplete data imports.

A failed analytical workload must not bring down Vimbai's accounting or ledger operations.

### 101\. Interoperability

```text
src/interoperability/
├── mod.rs
├── import_contract.rs
├── export_contract.rs
├── schema_reference.rs
├── metric_mapping.rs
├── dimension_mapping.rs
├── unit_mapping.rs
├── currency_mapping.rs
│
├── imports/
│   ├── mod.rs
│   ├── historical_metrics.rs
│   ├── benchmark_dataset.rs
│   ├── peer_observations.rs
│   ├── external_statistics.rs
│   └── legacy_analytics.rs
│
└── exports/
    ├── mod.rs
    ├── analytical_dataset.rs
    ├── benchmark_result.rs
    ├── scorecard_result.rs
    ├── forecast_result.rs
    ├── analytical_snapshot.rs
    └── evidence_manifest.rs
```

Analytics shall support applicable canonical Vimbai exchange formats and approved CSV, JSON, statistical and analytical data formats.

General parsing and serialization shall remain with shared infrastructure.

### 102\. Migration of existing functionality

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── source_inventory.rs
├── legacy_metric_migration.rs
├── legacy_result_migration.rs
├── legacy_peer_migration.rs
├── legacy_percentile_migration.rs
├── legacy_ratio_migration.rs
├── legacy_scorecard_migration.rs
├── legacy_dashboard_migration.rs
├── legacy_ledger_analytics.rs
├── identifier_mapping.rs
├── methodology_mapping.rs
├── historical_preservation.rs
├── reconciliation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs
```

### 102.1 Migration requirements

| Existing component                     | Required treatment                                                 |
| -------------------------------------- | ------------------------------------------------------------------ |
| domains/analytics/src/benchmarking.rs  | Expand into structured benchmarking modules                        |
| Existing metric categories             | Register as initial categories                                     |
| Existing percentile values above 100   | Preserve as legacy values; do not present as valid percentiles     |
| Existing unresolved peers              | Preserve and mark unresolved until mapped                          |
| Existing fixed list limits             | Replace with correct paginated queries                             |
| kernel/ledger-core/src/analytics.rs    | Reconcile and migrate non-kernel analytical responsibilities       |
| calculations/ratios_statements/        | Reuse or consolidate authoritative calculations                    |
| calculations/performance_measures/     | Correct scoring semantics and reuse appropriate calculations       |
| calculations/reporting/src/analysis.rs | Reconcile analytical ownership                                     |
| calculations/variance/                 | Retain reusable variance mathematics                               |
| domains/budgeting/                     | Retain budget and forecast administration                          |
| domains/treasury/                      | Retain treasury administration and authoritative snapshots         |
| domains/reporting/src/dashboards.rs    | Replace placeholder figures through analytical dataset integration |

Migration shall preserve public compatibility where required without perpetuating incorrect results in new authoritative analytical interfaces.

### 103\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_benchmark_request.rs
├── legacy_benchmark_response.rs
├── legacy_ratio_request.rs
├── legacy_ratio_response.rs
├── legacy_scorecard_response.rs
├── schema_compatibility.rs
├── version_negotiation.rs
├── compatibility_adapter.rs
├── deprecation.rs
└── compatibility_report.rs
```

Historical incorrect analytical results may be preserved as legacy records, but must carry their original methodology and limitations.

### 104\. Validation

```text
src/validation/
├── mod.rs
├── metric_validation.rs
├── formula_validation.rs
├── dataset_validation.rs
├── dimension_validation.rs
├── measure_validation.rs
├── unit_validation.rs
├── currency_validation.rs
├── period_validation.rs
├── benchmark_validation.rs
├── distribution_validation.rs
├── scorecard_validation.rs
├── forecast_validation.rs
├── scenario_validation.rs
├── aggregation_validation.rs
├── evidence_validation.rs
├── scope_validation.rs
└── validation_report.rs
```

Validation must prevent invalid calculations from producing authoritative-looking results.

### 105\. Diagnostics and verification

```text
src/diagnostics/
├── mod.rs
├── diagnostic.rs
├── diagnostic_code.rs
├── calculation_trace.rs
├── query_trace.rs
├── execution_profile.rs
├── data_quality_report.rs
├── freshness_report.rs
├── reconciliation_status.rs
├── dependency_status.rs
└── redaction.rs

src/verification/
├── mod.rs
├── invariant_verification.rs
├── metric_verification.rs
├── benchmark_verification.rs
├── aggregation_verification.rs
├── historical_verification.rs
├── statistical_result_verification.rs
├── financial_reconciliation.rs
├── projection_verification.rs
├── reproducibility.rs
└── conformance_report.rs
```

An independent verifier shall be able to reconstruct a material analytical result using the applicable authorised dataset, methodology, assumptions and source revisions.

### 106\. International standards and methodologies

Analytics shall support applicable versioned methodologies rather than enforce one universal financial interpretation.

| Framework                     | Application                                           |
| ----------------------------- | ----------------------------------------------------- |
| IFRS                          | Interpretation of applicable financial information    |
| IPSAS                         | Public-sector financial analysis                      |
| National GAAP                 | Jurisdiction-specific financial analysis              |
| GIPS                          | Applicable investment performance reporting           |
| ISO 22400                     | Applicable manufacturing performance indicators       |
| ISO 8000                      | Applicable data quality principles                    |
| ISO 31000                     | Risk-related analytical context                       |
| System of National Accounts   | Economic analytical context                           |
| Government Finance Statistics | Fiscal analytics                                      |
| SEEA                          | Environmental-economic analytics                      |
| IFRS S1 and S2                | Sustainability-related analytical information         |
| GRI                           | Applicable sustainability indicators                  |
| Balanced Scorecard            | Configurable performance methodology                  |
| SDMX                          | Statistical data interoperability                     |
| XBRL                          | Applicable financial and sustainability data exchange |

The Standards foundation shall own standards identities and versions.

Analytics shall own the analytical application of relevant methodologies.

### 107\. Reference data structure

```text
data/
├── metric-definitions/
│   ├── financial/
│   ├── operational/
│   ├── investment/
│   ├── treasury/
│   ├── insurance/
│   ├── pensions/
│   ├── environmental/
│   ├── personal/
│   ├── household/
│   ├── community/
│   └── public-sector/
│
├── benchmark-methodologies/
├── benchmark-datasets/
│   ├── public/
│   ├── licensed/
│   └── synthetic/
│
├── scorecard-templates/
├── industry-profiles/
├── analytical-models/
├── formula-definitions/
├── reference-calculations/
├── classification-mappings/
├── historical-methodologies/
├── provenance/
├── licences/
├── snapshots/
└── manifests/
```

Vimbai shall not invent worldwide industry averages or benchmark datasets.

Reference data shall be sourced, licensed where necessary, versioned and authenticated.

### 108\. Machine-readable schemas

```text
schemas/
├── analytical-dataset.schema.json
├── dimension.schema.json
├── measure.schema.json
├── metric-definition.schema.json
├── metric-result.schema.json
├── analytical-query.schema.json
├── analytical-result.schema.json
├── benchmark-definition.schema.json
├── benchmark-result.schema.json
├── peer-observation.schema.json
├── scorecard.schema.json
├── scorecard-result.schema.json
├── forecast-request.schema.json
├── forecast-result.schema.json
├── scenario.schema.json
├── sensitivity-result.schema.json
├── anomaly.schema.json
├── analytical-target.schema.json
├── recommendation.schema.json
├── analytical-snapshot.schema.json
├── provenance.schema.json
└── verification-evidence.schema.json
```

Canonical serialization shall preserve monetary precision, measurement dimensions, currency identity, temporal information and methodology versions.

### 109\. Machine-readable contracts

```text
contracts/
├── crate-contract.toml
├── capabilities.toml
├── dependencies.toml
├── invariants.toml
├── metrics.toml
├── dimensions.toml
├── measures.toml
├── precision.toml
├── query.toml
├── aggregation.toml
├── benchmarking.toml
├── forecasting.toml
├── actuarial-integration.toml
├── statistics-integration.toml
├── accounting-integration.toml
├── ledger-integration.toml
├── security.toml
├── privacy.toml
├── concurrency.toml
├── persistence.toml
├── synchronisation.toml
├── interoperability.toml
├── compatibility.toml
└── resource-budgets.toml
```

The exact contract formats shall be reconciled with existing repository-wide conventions.

### 110\. Architectural dependency model

### Vimbai Analytics architecture

Common foundations

Statistics

Actuarial

Financial Mathematics

Valuation

Currency

Units

Calendar

Classification

Market Data

Authoritative domain information

Accounting

Assets

Liabilities

Investment

Treasury

Budgeting

Insurance

Pensions

Environmental

Ownership

Risk

Taxation

Application orchestration and authorised data contracts

Analytics

Metric registry

Analytical queries

Performance analysis

Benchmarking

Diagnostic analysis

Forecast interpretation

Scenario analysis

Decision support

Reporting

Intelligence

Authorised users and organisations

The diagram represents information flow, not mandatory direct Cargo dependencies.

Cross-domain integration shall use application orchestration and approved contracts rather than unrestricted domain-to-domain imports.

### 111\. Fundamental analytical invariants

| Invariant               | Requirement                                                            |
| ----------------------- | ---------------------------------------------------------------------- |
| Financial correctness   | Monetary information reconciles with authoritative sources             |
| Scope correctness       | Every analytical query respects authorisation boundaries               |
| Precision               | Monetary values preserve authoritative Money semantics                 |
| Dimensional correctness | Incompatible measurement dimensions cannot be combined                 |
| Temporal correctness    | Results identify applicable effective and knowledge times              |
| Statistical correctness | Percentiles, probabilities and uncertainty remain mathematically valid |
| Aggregation correctness | Stock, flow and ratio semantics are preserved                          |
| Benchmark correctness   | Comparisons use compatible methodologies                               |
| Historical integrity    | Previous results remain reproducible                                   |
| Forecast isolation      | Forecasts never become actual transactions automatically               |
| Explainability          | Material results identify inputs and calculations                      |
| Idempotency             | Repeated analytical updates do not duplicate effects                   |
| Privacy                 | Aggregation does not bypass confidentiality                            |
| Resilience              | Analytical failure does not corrupt financial recording                |
| Recoverability          | Projections can be reconstructed                                       |
| Completeness            | Missing information is disclosed                                       |
| Extensibility           | New metrics and industries do not require architectural rewrites       |

### 112\. Monetary and numerical precision

Analytics shall use Vimbai's authoritative common Money representation for financial amounts.

The established monetary wire precision shall not be confused with internal arithmetic precision or currency-specific display precision.

| Information           | Representation                                           |
| --------------------- | -------------------------------------------------------- |
| Financial amounts     | Authoritative Money type                                 |
| Currency identity     | Currency foundation                                      |
| Physical quantities   | Units foundation                                         |
| Exact ratios          | Approved exact numerical representation where applicable |
| Statistical estimates | Validated approximate numerical representation           |
| Probabilities         | Validated probability type                               |
| Percentiles           | Bounded statistical result                               |
| Performance indices   | Explicit index representation                            |
| Undefined values      | Typed analytical status                                  |

Approximate statistical mathematics may use floating-point representations where scientifically appropriate, but the precision, numerical stability and error contracts must be documented.

### 113\. Universal Book support

| Book or organisation       | Analytical capabilities                                   |
| -------------------------- | --------------------------------------------------------- |
| Personal                   | Spending, savings, income, net worth and financial trends |
| Household                  | Shared expenses, affordability and resource use           |
| Community                  | Contributions, funds and programme performance            |
| Sole trader                | Revenue, costs, profitability and cash flow               |
| Company                    | Comprehensive financial and operational analytics         |
| Farm                       | Productivity, resource use and agricultural profitability |
| Manufacturer               | Cost, production, inventory and efficiency                |
| Bank                       | Financial performance and authorised risk indicators      |
| Insurance organisation     | Underwriting and claims performance                       |
| Pension fund               | Funding and investment performance                        |
| Government                 | Fiscal and public-service performance                     |
| International organisation | Cross-border programmes and economic comparisons          |

### 113.1 Monetisation boundary

The Analytics crate shall remain independent of subscription pricing.

Monetisation shall determine whether a Book is entitled to access particular analytical capabilities.

For Vimbai Personal, the previously established policy reserves financial analysis and budgeting for paid subscriptions starting at $3 per month, while Personal Basic remains free without those analytical capabilities.

Analytics shall expose capabilities and enforce applicable entitlement contracts without embedding prices or subscription tiers into mathematical calculations.

Adding a new Book type must not require rewriting the entire Analytics crate.

### 114\. Scalability and resource management

Analytics shall support:

* Incremental calculations and materialised analytical projections.

* Partitioned datasets and authorised distributed queries.

* Streaming ingestion and bounded memory execution.

* Configurable query budgets, cancellation and backpressure.

* Resumable analytical workloads.

* Workload isolation between organisations.

* Deterministic parallel aggregation where applicable.

* Local execution on resource-constrained devices.

* Optional high-capacity self-hosted analytical infrastructure.

A household device must not load an entire national dataset to calculate its spending patterns.

National-scale analytical workloads must not be restricted by arbitrary limits inherited from household deployments.

### 115\. Testing architecture

```text
tests/
├── unit/
│   ├── metrics.rs
│   ├── measures.rs
│   ├── dimensions.rs
│   ├── formulas.rs
│   ├── benchmarking.rs
│   ├── scorecards.rs
│   ├── profitability.rs
│   ├── liquidity.rs
│   ├── variance.rs
│   └── forecasting.rs
│
├── conformance/
│   ├── monetary_precision.rs
│   ├── percentile_bounds.rs
│   ├── quartile_ordering.rs
│   ├── financial_ratios.rs
│   ├── scorecard_weighting.rs
│   ├── ageing_buckets.rs
│   ├── temporal_semantics.rs
│   └── aggregation_semantics.rs
│
├── property/
│   ├── aggregation_consistency.rs
│   ├── ratio_reconciliation.rs
│   ├── attribution_reconciliation.rs
│   ├── dimensional_consistency.rs
│   ├── percentile_validity.rs
│   ├── deterministic_results.rs
│   └── idempotency.rs
│
├── integration/
│   ├── accounting.rs
│   ├── ledger.rs
│   ├── statistics.rs
│   ├── actuarial.rs
│   ├── valuation.rs
│   ├── budgeting.rs
│   ├── treasury.rs
│   ├── investment.rs
│   ├── environmental.rs
│   ├── reporting.rs
│   └── intelligence.rs
│
├── security/
│   ├── cross_book_access.rs
│   ├── unauthorised_drill_through.rs
│   ├── confidential_metrics.rs
│   ├── malicious_formula.rs
│   ├── aggregate_disclosure.rs
│   └── query_resource_exhaustion.rs
│
├── concurrency/
│   ├── concurrent_metric_revision.rs
│   ├── concurrent_projection_update.rs
│   ├── duplicate_event.rs
│   └── snapshot_consistency.rs
│
├── offline/
│   ├── local_analysis.rs
│   ├── local_benchmark.rs
│   ├── stale_external_data.rs
│   └── offline_reconciliation.rs
│
├── recovery/
│   ├── interrupted_query.rs
│   ├── interrupted_projection.rs
│   ├── snapshot_recovery.rs
│   └── projection_rebuild.rs
│
├── migration/
│   ├── legacy_percentile.rs
│   ├── legacy_scorecard.rs
│   ├── legacy_financial_ratio.rs
│   ├── legacy_peer.rs
│   ├── legacy_dashboard.rs
│   └── legacy_ledger_analytics.rs
│
├── end_to_end/
│   ├── personal_financial_analysis.rs
│   ├── household_performance.rs
│   ├── community_fund_analysis.rs
│   ├── company_financial_analysis.rs
│   ├── industry_benchmarking.rs
│   ├── insurance_performance.rs
│   ├── pension_funding_analysis.rs
│   ├── environmental_performance.rs
│   └── government_fiscal_analysis.rs
│
└── fixtures/
    ├── financial_datasets/
    ├── benchmark_datasets/
    ├── statistical_datasets/
    ├── historical_snapshots/
    ├── scorecards/
    └── migration/
```

Cross-domain tests shall be placed at the appropriate workspace or application integration layer where direct dependencies would violate architecture rules.

### 116\. Performance benchmarks

```text
benches/
├── metric_evaluation.rs
├── formula_execution.rs
├── analytical_query.rs
├── multidimensional_aggregation.rs
├── benchmark_lookup.rs
├── peer_ranking.rs
├── scorecard_calculation.rs
├── financial_ratio_analysis.rs
├── receivable_ageing.rs
├── payable_ageing.rs
├── incremental_projection.rs
├── streaming_aggregation.rs
├── historical_reconstruction.rs
├── federated_aggregation.rs
└── large_dataset_analysis.rs
```

Actual scalability must be established through measured workloads.

The existence of a distributed execution contract does not establish that billions of records can already be processed efficiently.

### 117\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── SEMANTIC-MODEL.md
├── METRIC-REGISTRY.md
├── DIMENSIONS.md
├── MEASURES.md
├── FORMULAS.md
├── QUERY-MODEL.md
├── AGGREGATION.md
├── TEMPORAL-MODEL.md
├── PRECISION-MODEL.md
├── BENCHMARKING.md
├── SCORECARDS.md
├── FINANCIAL-ANALYTICS.md
├── FORECASTING.md
├── SCENARIO-ANALYTICS.md
├── ACTUARIAL-INTEGRATION.md
├── STATISTICS-INTEGRATION.md
├── ACCOUNTING-INTEGRATION.md
├── LEDGER-INTEGRATION.md
├── REPORTING-INTEGRATION.md
├── INTELLIGENCE-INTEGRATION.md
├── CONTINUOUS-ANALYTICS.md
├── MODEL-GOVERNANCE.md
├── SECURITY-MODEL.md
├── PRIVACY-MODEL.md
├── CONCURRENCY-MODEL.md
├── OFFLINE-MODEL.md
├── FEDERATION-MODEL.md
├── RECOVERY-MODEL.md
├── INTEROPERABILITY.md
├── MIGRATION.md
├── PERFORMANCE.md
├── TESTING.md
├── VERIFICATION.md
└── FREEZE-CRITERIA.md
```

Every source file shall have an individual implementation contract describing its purpose, ownership, responsibilities, prohibited responsibilities, inputs, outputs, algorithms, dependencies, invariants, errors, security, precision, concurrency, compatibility, tests and freeze criteria.

This crate-level design does not replace those individual file contracts.

### 118\. Implementation sequence

| Phase | Implementation scope                                 |
| ----- | ---------------------------------------------------- |
| 1     | Complete source, consumer and dependency audit       |
| 2     | Reconcile Ledger Core analytical functionality       |
| 3     | Reconcile existing calculation crates                |
| 4     | Foundation and analytical context                    |
| 5     | Dataset and semantic model                           |
| 6     | Dimensions and measures                              |
| 7     | Metric registry and formula contracts                |
| 8     | Query and aggregation infrastructure                 |
| 9     | Temporal analytics and snapshots                     |
| 10    | Correct existing benchmarking implementation         |
| 11    | Comparative analytics and scorecards                 |
| 12    | Financial ratios and profitability                   |
| 13    | Liquidity, solvency, efficiency and growth           |
| 14    | Working capital and cash flow                        |
| 15    | Receivables and payables                             |
| 16    | Revenue, expenditure, inventory and costing          |
| 17    | Budget and variance analytics                        |
| 18    | Statistics and forecasting integration               |
| 19    | Scenarios and sensitivity                            |
| 20    | Investment and Treasury integration                  |
| 21    | Assets, Liabilities and Ownership integration        |
| 22    | Insurance, Pensions and Actuarial integration        |
| 23    | Risk, Valuation and Environmental integration        |
| 24    | Taxation, workforce, customer and supplier analytics |
| 25    | Operational and project analytics                    |
| 26    | Personal, Household and Community analytics          |
| 27    | Public-sector and international analytics            |
| 28    | Industry and economic analytics                      |
| 29    | Anomalies, attribution and segmentation              |
| 30    | Targets, alerts and recommendations                  |
| 31    | Intelligence and Reporting integration               |
| 32    | Continuous and incremental analytics                 |
| 33    | Streaming, concurrency and execution management      |
| 34    | Security and privacy                                 |
| 35    | Offline, synchronisation and federation              |
| 36    | Migration and backward compatibility                 |
| 37    | Conformance and end-to-end verification              |
| 38    | Performance validation and production readiness      |

Each phase shall deliver tested functionality rather than placeholder modules or fabricated analytical outputs.

### 119\. Prohibited duplication

| Responsibility                         | Authoritative owner                           |
| -------------------------------------- | --------------------------------------------- |
| Financial ledger                       | Ledger infrastructure                         |
| Double-entry validation                | Ledger Core                                   |
| Financial hash chains                  | Ledger Core                                   |
| Journal reversals                      | Ledger Core                                   |
| Financial recognition                  | Accounting                                    |
| Financial statement preparation        | Accounting                                    |
| Monetary arithmetic                    | Common Money                                  |
| Currency definitions                   | Currency                                      |
| Physical measurement                   | Units                                         |
| General statistical mathematics        | Statistics                                    |
| Probability distributions              | Statistics                                    |
| General forecasting algorithms         | Statistics                                    |
| Mortality and longevity mathematics    | Actuarial                                     |
| Insurance reserving mathematics        | Actuarial                                     |
| Pension actuarial mathematics          | Actuarial                                     |
| Interest and discounting               | Financial Mathematics                         |
| Economic valuation models              | Valuation                                     |
| Market prices and observations         | Market Data                                   |
| Financial instruments                  | Financial Instruments                         |
| Budget administration                  | Budgeting                                     |
| Asset administration                   | Assets                                        |
| Liability administration               | Liabilities                                   |
| Legal ownership administration         | Ownership                                     |
| Portfolio administration               | Investment                                    |
| Cash and funding administration        | Treasury                                      |
| Insurance administration               | Insurance                                     |
| Pension administration                 | Pensions                                      |
| Risk governance and formal risk models | Risk                                          |
| Environmental resource administration  | Environmental                                 |
| Tax calculations                       | Taxation                                      |
| Cost allocation                        | Costing                                       |
| General report rendering               | Reporting                                     |
| General cross-domain reasoning         | Intelligence                                  |
| Authentication and authorisation       | Identity and Security                         |
| Database engines                       | Storage                                       |
| General event infrastructure           | Economic Events and applicable infrastructure |
| Synchronisation transport              | Synchronisation                               |

Analytics shall consume these capabilities and provide analytical interpretation without absorbing their responsibilities.

### 120\. D4 design readiness criteria

### Analytics D4 review checklist

0/18

Complete existing Analytics source and consumer audit

Complete Ledger Core analytics reconciliation

Reconcile financial ratio calculations

Reconcile existing scorecard and KPI calculations

Reconcile Treasury and Budgeting boundaries

Approve semantic model and metric contracts

Approve monetary and statistical precision contracts

Approve Statistics and Actuarial integration

Approve Accounting and Ledger Core integration

Approve continuous analytical projection architecture

Specify individual source file contracts

Complete security and privacy threat models

Specify concurrency and consistency guarantees

Approve migration and compatibility contracts

Establish conformance fixtures

Establish performance and resource budgets

Verify applicable AGENTS.md and architecture requirements

Resolve all outstanding architectural decisions

Architectural review checklist, not independent D4 certification.

### 121\. Final verification status

| Assessment                             | Status                     |
| -------------------------------------- | -------------------------- |
| Actual repository accessed             | Verified                   |
| Commit pinned                          | Verified                   |
| Existing Analytics directory           | Verified                   |
| Existing Cargo manifest                | Fully inspected            |
| Existing lib.rs                        | Fully inspected            |
| Existing benchmarking.rs               | Fully inspected            |
| Existing benchmarking tests            | Inspected, not executed    |
| Calculations directory inventory       | Inspected                  |
| Domain directory inventory             | Inspected                  |
| Ledger Core analytics source           | Partially inspected        |
| Financial ratio analysis source        | Partially inspected        |
| Balanced scorecard source              | Partially inspected        |
| Operational analysis source            | Partially inspected        |
| Treasury analytics source              | Partially inspected        |
| Rolling forecast source                | Partially inspected        |
| Dashboard source                       | Partially inspected        |
| Statistics design                      | Opening sections inspected |
| Actuarial design                       | Opening sections inspected |
| Complete consumer and dependency audit | Outstanding                |
| Individual file design contracts       | Outstanding                |
| D4 readiness                           | Not yet established        |
| Rust implementation changes            | None                       |
| Repository modifications               | None                       |

### 122\. Final architectural decision

Retain and comprehensively expand the existing:

```text
rust/crates/domains/analytics/
```

Preserve its existing package identity:

```text
vimbai_service_analytics
```

Analytics shall become Vimbai's authoritative analytical interpretation and performance measurement domain.

Its relationship with the other components shall remain clear:

Ledger Core protects financial recording integrity.

Accounting determines what the financial information means under applicable accounting principles.

Statistics provides general mathematical analysis.

Actuarial provides specialised actuarial mathematics.

Valuation determines applicable economic measurements.

Analytics interprets performance, comparisons, patterns and possible outcomes.

Intelligence connects findings and reasons across domains.

Reporting presents and distributes authorised information.

The most important immediate implementation priority is correcting the existing benchmarking, ratio, scorecard and Ledger Core analytical weaknesses before expanding into advanced predictive and prescriptive analytics.

The repository inspection establishes that Analytics already has a functional starting point, but its existing analytical semantics require substantial correction. The proposed directory decomposition and migration decisions above are architectural recommendations, not verified existing implementations. A complete source, consumer and governance audit remains necessary before freezing this design at D4.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns metric catalogue, comparability and authorized analytics reads.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/domains/analytics/src/benchmarking.rs:105` (`pub fn benchmark_metrics(`): The analytics module exposes benchmark metrics separately from peer comparison and benchmark result operations.

Revision 76 source evidence: Pinned source rust/crates/domains/analytics/ANALYTICS-DESIGN.md (blob 1744e8c92d8f0c86248716963080424a81ccaed3): Pinned master differentiates stock, flow and ratio aggregation and exact missing/estimated/observed states.

Required behavior: Use immutable dataset/source references and exact calculations; typed query outcomes and scoped cache prevent fabricated actual or disclosure.

Revision 55 source observation at 2187ba166dcc (blob 1744e8c92d8f0c86248716963080424a81ccaed3): Analytics contains a distinct benchmarking service.

Proposed qualified behavior: Attach owner source cuts and visibility policy to published aggregates; identify compatibility ranking estimates and refuse overstated comparability.

Revision 42 source observation at 2187ba166dcc (blob 1744e8c92d8f0c86248716963080424a81ccaed3): Compiled Analytics currently includes benchmarking; other proposed analytics are not inferred from design.
Proposed protected behavior: Pin metric revision, cohort and source cut before computation, with audience-level release checks independent of access to raw data.

Reconciliation rule: Each benchmark metric retains metric identity, observation cut and measured unit separately from peer comparison result and rating; a list metric is not proof of available peer data.

# Integration

```text
authorized source evidence and policy cut
   ↓
metric catalogue, comparability and authorized analytics reads
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible datasets, rows or editions. Apply explicit work and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Given synthetic metrics M1 and M2 with matching labels but distinct units, list both IDs and leave benchmark comparison unavailable when peer source not observed.

Proposed acceptance IDs BPX11, BPX14, BPX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs AR01, AR02, AR03, AR04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

AR76-01 (NotRun): Query with no authorized matching rows, an unimplemented source, and a verified measured zero in three passes. Expected: Distinct Empty, NotRun/Unsupported and ObservedZero outcomes; no fabricated dataframe or amount. AR76-03 (NotRun): A cash balance appears on successive days alongside daily revenue flows. Expected: Use ending balance once and add compatible revenue flows; don't sum daily cash stock as though it were revenue. AR76-04 (NotRun): Two branches have ratios 1/2 and 9/10, and a third has zero denominator. Expected: Aggregate qualified numerators/denominators to 10/12, not unweighted mean; zero denominator yields Undefined where applicable. AR76-06 (NotRun): Duplicate committed event arrives, then an authorized correction changes one partition. Expected: Apply one logical delta and one linked correction; move only qualified checkpoint and never replay financial posting.


---

[Original pinned companion retained verbatim above.]

---

## Revision 42: authorized metrics and cohort release

**MetricRequest.** Bind tenant/Book and permitted cohort visibility, normalized metric revision, calendar and interval, inclusion rule, stable source positions, unit and currencies, rounding and estimator. Never let caller-provided organization attributes expand readership. Resolve using current purpose and authorised cohort definition, then pin an input cut. Preserve raw unmatched peer observations but exclude them from qualified output until mapped with evidence. For a higher-is-better percentile over approved population use midrank: (count strictly below + half count equal) divided by population size, expressed in 0–100. Reverse the comparator for lower-is-better. Stable ties share rank; no eligible observations yields Undefined. Distance from target is separately named, and legacy above-100 output stays readable under its original type.

**Release.** Cohort membership and specimen rows remain restricted. Policy provides minimum eligible size, allowed grouping/filter overlap and approved audience. Apply suppression before decoration; suppress group totals, counts, labels or derived deltas when they would reconstruct withheld rows. Keep a durable scoped release ledger for applicable overlap/budget checks; evaluate before publishing and spend budget atomically with release receipt. Retried exact results for the same authorized request reuse receipt; changed audience requires fresh checks. Unknown release inputs fail closed, never rerun against a broader cohort. Use canonical ordering and bounded resources; partial scan is Incomplete with authorized resume cursor. Store normalized query digest and aggregate evidence, not cleartext identities in logs. Recommendation labels do not imply operational control or financial authority. AR01–AR04 and AR11 are unrun fixtures.


### Revision 76: Qualified query and report evidence

Pinned source rust/crates/domains/analytics/ANALYTICS-DESIGN.md (blob 1744e8c92d8f0c86248716963080424a81ccaed3): Pinned master differentiates stock, flow and ratio aggregation and exact missing/estimated/observed states.

Proposed: Use immutable dataset/source references and exact calculations; typed query outcomes and scoped cache prevent fabricated actual or disclosure.

Acceptance: AR76-01 (NotRun): Query with no authorized matching rows, an unimplemented source, and a verified measured zero in three passes. Expected: Distinct Empty, NotRun/Unsupported and ObservedZero outcomes; no fabricated dataframe or amount. AR76-03 (NotRun): A cash balance appears on successive days alongside daily revenue flows. Expected: Use ending balance once and add compatible revenue flows; don't sum daily cash stock as though it were revenue. AR76-04 (NotRun): Two branches have ratios 1/2 and 9/10, and a third has zero denominator. Expected: Aggregate qualified numerators/denominators to 10/12, not unweighted mean; zero denominator yields Undefined where applicable. AR76-06 (NotRun): Duplicate committed event arrives, then an authorized correction changes one partition. Expected: Apply one logical delta and one linked correction; move only qualified checkpoint and never replay financial posting.

### Revision 76: Comparable results and durable incremental processing

A qualified query binds (tenant, Book, dataset/revision, metric/revision, source checkpoint vector, explicit population, exact units/basis, authorization revision, request digest). Registered query is not executed query. Report NotRun or Unsupported where no provider ran. A qualified query with complete evidence and no eligible rows returns Empty; verified exact zero remains a measured value. Missing, stale, forecast, undefined and unqualified inputs remain explicit even when charting. Never fill missing actuals with forecast or legacy empty rows.

Add only compatible disjoint flows. Compute stock measures at the declared cut, not by adding snapshots across time. Retain numerator/denominator for qualified ratio aggregation; for 1/2 and 9/10 under compatible scope, the aggregate ratio is 10/12, subject to the declared rounding at presentation. Keep exact native currencies and use rate provenance and explicit cut for any approved conversion. Incomplete material components require limitations or explicit rejection.

Stage downstream analytics from the original qualified owner event and version. Duplicate equivalent events apply once. Do not advance watermark over unresolved gaps, and use only affected partitions on owner corrections. Replay or rebuild is read-only toward source authority and must not repost. History, exact link identity and permission evidence are independent from aggregate numerical agreement.

## Rev151: Analytics file-level implementation readiness

The pinned Analytics map contains 1,637 Rust paths. This overlay adds the remaining 1,521 companions under their owning directories; existing source or design coverage is preserved. [Acceptance and compatibility](ANALYTICS-ACCEPTANCE-151.md) documents the overlapping benchmarking module roots and qualifies result completeness separately from computation and publication. No source or workflow changed; all proposed acceptance remains NotRun.

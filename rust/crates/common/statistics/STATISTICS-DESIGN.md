**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Statistical and Quantitative Infrastructure

### STATISTICS-DESIGN.md

Comprehensive architectural and engineering specification for `rust/crates/common/statistics/`

The proposed `vimbai_statistics` crate shall become Vimbai's authoritative common foundation for statistical mathematics, probability, quantitative analysis, uncertainty measurement, statistical inference, forecasting, sampling, regression, simulation and reproducible numerical analysis.

It shall support everything from calculating household expenditure averages on an offline mobile device to analysing billions of economic observations across governments, financial institutions and international organisations.

The foundation shall be implemented using Safe Rust, with deterministic execution where applicable, configurable resource consumption, mathematical correctness, historical reproducibility, privacy, resilience and platform independence.

Statistics shall provide the general mathematical foundation. Actuarial shall provide specialised actuarial mathematics. Financial Mathematics shall provide financial calculations. Accounting shall determine financial recognition. Ledger Core shall protect authoritative financial recording.

None of these responsibilities shall be duplicated.

### 1\. Repository verification

I have reread the actual Vimbai repository through the Repository Manager.

| Property                | Specification                            |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Verified commit         | cd3725ea420d7ba3d669d08861957dec7d56bc80 |
| Proposed directory      | rust/crates/common/statistics/           |
| Proposed package        | vimbai_statistics                        |
| Proposed document       | STATISTICS-DESIGN.md                     |
| Architecture layer      | Common foundation                        |
| Language                | Safe Rust                                |
| Target design readiness | D4                                       |
| Current status          | Architectural design                     |

### 1.1 Verified existing common structure

```text
rust/crates/common/
├── Cargo.toml
├── actuarial/
│   └── ACTUARIAL-DESIGN.md
├── calendar/
│   └── CALENDAR-DESIGN.md
├── classification/
│   └── CLASSIFICATION-DESIGN.md
├── commodities/
│   └── COMMODITIES-DESIGN.md
├── contracts/
│   └── CONTRACTS-DESIGN.md
├── currency/
│   └── CURRENCY-DESIGN.md
├── economic_events/
│   └── ECONOMIC-EVENTS-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
├── financial_math/
│   └── FINANCIAL-MATH-DESIGN.md
├── jurisdiction/
│   └── JURISDICTION-DESIGN.md
├── market_data/
│   └── MARKET-DATA-DESIGN.md
├── standards/
│   └── STANDARDS-DESIGN.md
├── units/
│   └── UNITS-DESIGN.md
├── valuation/
│   └── VALUATION-DESIGN.md
├── src/
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── lib.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
└── tests/
    └── secret.rs
```

### 1.2 Verified findings

* Fourteen of the fifteen previously discussed common foundation design documents now exist in the repository.

* `ACTUARIAL-DESIGN.md` exists and contains 135,179 bytes.

* `CONTRACTS-DESIGN.md` exists and contains 138,115 bytes.

* `FINANCIAL-MATH-DESIGN.md` exists and contains 119,868 bytes.

* The proposed `statistics/` directory does not yet exist.

* The fourteen new foundation directories contain design documents rather than independent Rust implementations.

* Statistics is the final proposed crate in the original fifteen-crate common foundation expansion.

[Verified common directory at the pinned commit](https://github.com/Benwellonedge28/Vimbai/tree/cd3725ea420d7ba3d669d08861957dec7d56bc80/rust/crates/common).

### 1.3 Existing statistical and quantitative implementations

The recursive repository inspection covered 725 directory and file entries under `rust/crates/`.

The following existing components must be reconciled with Statistics.

```text
rust/crates/
├── common/
│   └── src/
│       ├── normal.rs
│       ├── numbers.rs
│       ├── money.rs
│       └── lib.rs
│
├── calculations/
│   ├── budgeting/
│   │   └── src/
│   │       └── forecasting.rs
│   ├── market_risk/
│   │   └── src/
│   │       ├── credit.rs
│   │       ├── distress.rs
│   │       ├── fraud.rs
│   │       ├── operational.rs
│   │       ├── options.rs
│   │       ├── regulatory.rs
│   │       └── var.rs
│   ├── treasury_fx/
│   │   └── src/
│   │       ├── analytics.rs
│   │       ├── cash_forecast.rs
│   │       └── hedging_analytics.rs
│   └── variance/
│       └── src/
│           ├── generic.rs
│           ├── labour.rs
│           └── sales.rs
│
├── domains/
│   ├── analytics/
│   │   └── src/
│   │       └── benchmarking.rs
│   ├── audit/
│   │   └── src/
│   │       └── sampling.rs
│   ├── budgeting/
│   │   └── src/
│   │       └── rolling_forecast.rs
│   └── treasury/
│       └── src/
│           └── treasury_analytics.rs
│
└── kernel/
    └── ledger-core/
        └── src/
            ├── analytics.rs
            ├── double_entry.rs
            ├── hash_chain.rs
            ├── reversal.rs
            └── lib.rs
```

### 1.4 Verified existing weaknesses

| Existing implementation      | Observed limitation                                                                    |
| ---------------------------- | -------------------------------------------------------------------------------------- |
| common/src/normal.rs         | General probability functions and Black–Scholes valuation functions are mixed together |
| common/src/normal.rs         | Contains an unrelated JSON payload helper                                              |
| common/src/normal.rs         | Normal CDF calculation can lose precision in extreme tails                             |
| common/src/numbers.rs        | Monetary rounding helper assumes two decimal places                                    |
| common/src/lib.rs            | Financial variance classification treats zero as adverse                               |
| market_risk/src/var.rs       | Portfolio volatility uses a fixed 0.85 diversification multiplier                      |
| market_risk/src/var.rs       | Supplied correlations are ignored                                                      |
| market_risk/src/var.rs       | Confidence level supplied by the caller is ignored                                     |
| market_risk/src/var.rs       | Risk classification thresholds are hardcoded                                           |
| market_risk/src/options.rs   | Unrecognised option types are treated as put options                                   |
| ledger-core/src/analytics.rs | Missing numerical JSON fields can silently become zero                                 |
| ledger-core/src/analytics.rs | Division by zero can silently produce zero                                             |

These findings demonstrate why Vimbai needs one authoritative statistical foundation rather than additional independent implementations of statistical algorithms.

The existing `normal.rs` source explicitly documents that normal distribution functionality previously existed in multiple components and was consolidated to prevent inconsistent results.

The Statistics crate shall continue that consolidation while separating general probability mathematics from specialist financial valuation.

### Repository evidence

* [Existing normal distribution implementation](https://github.com/Benwellonedge28/Vimbai/blob/cd3725ea420d7ba3d669d08861957dec7d56bc80/rust/crates/common/src/normal.rs)

* [Existing numerical helpers](https://github.com/Benwellonedge28/Vimbai/blob/cd3725ea420d7ba3d669d08861957dec7d56bc80/rust/crates/common/src/numbers.rs)

* [Existing Value at Risk implementation](https://github.com/Benwellonedge28/Vimbai/blob/cd3725ea420d7ba3d669d08861957dec7d56bc80/rust/crates/calculations/market_risk/src/var.rs)

* [Existing option pricing implementation](https://github.com/Benwellonedge28/Vimbai/blob/cd3725ea420d7ba3d669d08861957dec7d56bc80/rust/crates/calculations/market_risk/src/options.rs)

* [Existing Ledger Core analytics](https://github.com/Benwellonedge28/Vimbai/blob/cd3725ea420d7ba3d669d08861957dec7d56bc80/rust/crates/kernel/ledger-core/src/analytics.rs)

* [Existing Actuarial design](https://github.com/Benwellonedge28/Vimbai/blob/cd3725ea420d7ba3d669d08861957dec7d56bc80/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md)

### 2\. Institutional purpose

Statistics shall provide Vimbai with a universal mathematical foundation for understanding observations, relationships, distributions, variability, uncertainty, trends and possible future outcomes.

The crate shall support:

* Descriptive and inferential statistics.

* Probability mathematics and probability distributions.

* Statistical sampling and survey mathematics.

* Correlation, covariance and dependence modelling.

* Regression and statistical estimation.

* Time-series analysis and forecasting.

* Multivariate statistics.

* Bayesian statistics.

* Nonparametric and robust statistics.

* Statistical hypothesis testing.

* Numerical optimisation and integration.

* Stochastic processes and simulations.

* Statistical anomaly detection.

* General survival analysis.

* Experimental design.

* Econometric mathematics.

* Statistical quality control.

* Uncertainty quantification.

* Streaming and distributed statistical computation.

* Reproducible statistical evidence.

Statistics shall operate independently of particular currencies, industries, accounting frameworks, jurisdictions, organisations and deployment environments.

### 3\. Fundamental engineering objectives

| Objective            | Mandatory requirement                                     |
| -------------------- | --------------------------------------------------------- |
| Universality         | Support general statistical mathematics across industries |
| Correctness          | Mathematically valid algorithms                           |
| Precision            | Explicit numerical accuracy contracts                     |
| Determinism          | Reproducibility under declared execution conditions       |
| Scalability          | Single observations to distributed datasets               |
| Extensibility        | Introduce methods without rewriting existing components   |
| Sovereignty          | No mandatory external calculation provider                |
| Offline-first        | Statistical computation without internet access           |
| Resilience           | Isolate invalid inputs and failed calculations            |
| Transparency         | Explain methods, assumptions and limitations              |
| Privacy              | Minimise exposure of sensitive observations               |
| Interoperability     | Exchange statistical inputs and results                   |
| Historical integrity | Reproduce calculations using historical inputs            |
| Maintainability      | Independent, documented mathematical components           |
| Resource awareness   | Adapt computation to available hardware                   |
| Safety               | Safe Rust                                                 |

### 4\. Authoritative responsibility boundaries

Statistics shall provide reusable mathematical operations rather than specialist business decisions.

| Responsibility                    | Authoritative component   |
| --------------------------------- | ------------------------- |
| Probability distributions         | Statistics                |
| Descriptive statistics            | Statistics                |
| General regression                | Statistics                |
| General forecasting algorithms    | Statistics                |
| Statistical inference             | Statistics                |
| General stochastic processes      | Statistics                |
| General survival mathematics      | Statistics                |
| Numerical statistical simulation  | Statistics                |
| Mortality and longevity models    | Actuarial                 |
| Insurance mathematics             | Actuarial                 |
| Pension mathematics               | Actuarial                 |
| Financial interest calculations   | Financial Mathematics     |
| Financial instrument definitions  | Financial Instruments     |
| Economic valuation                | Valuation                 |
| Market observations               | Market Data               |
| Exact monetary arithmetic         | Existing Money foundation |
| Currency identity                 | Currency                  |
| Physical measurements             | Units                     |
| Temporal calculations             | Calendar                  |
| Economic occurrences              | Economic Events           |
| Contractual terms                 | Contracts                 |
| Financial risk assessment         | Risk-related components   |
| Financial recognition             | Accounting                |
| Authoritative financial recording | Ledger Core               |
| Business intelligence             | Intelligence              |
| Persistent storage                | Storage infrastructure    |
| Authentication and authorisation  | Security infrastructure   |

### 4.1 Statistics shall not become

* Another actuarial engine.

* Another financial mathematics engine.

* Another accounting or ledger engine.

* Another valuation engine.

* Another risk management system.

* Another budgeting application.

* Another database.

* Another artificial intelligence platform.

* Another market data provider.

* Another cryptographic engine.

* Another distributed computing runtime.

* Another reporting or visualisation application.

### 5\. Dependency architecture

Shared mathematical and numerical primitives

Approved numeric representations, checked arithmetic and execution contracts

### vimbai_statistics

Probability

Distributions

Descriptive statistics

Inference

Regression

Sampling

Time series

Optimisation

Simulation

Stochastic processes

Uncertainty

Numerical analysis

Actuarial

Financial Mathematics

Valuation

Market Data

Risk

Budgeting

Audit

Analytics

Intelligence

Economic Statistics

Application and domain orchestration

Authorised business processing, accounting and reporting

Statistics shall remain a low-level mathematical foundation.

It shall not depend on Actuarial, Accounting, Ledger Core, Valuation or specialist domain crates.

Where common numerical representations already exist, they shall be reused or extracted into an approved lower-level foundation rather than duplicated.

The final Cargo dependency graph must be acyclic.

### 6\. Comprehensive proposed directory structure

All directories and files below are proposed additions. They are not claims about existing implementations.

```text
rust/crates/common/statistics/
│
├── Cargo.toml
├── README.md
├── STATISTICS-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── statistical_context.rs
│   │   ├── statistical_method.rs
│   │   ├── statistical_result.rs
│   │   ├── statistical_estimate.rs
│   │   ├── statistical_model.rs
│   │   ├── model_reference.rs
│   │   ├── method_reference.rs
│   │   ├── method_version.rs
│   │   ├── assumptions.rs
│   │   ├── limitations.rs
│   │   ├── execution_context.rs
│   │   └── calculation_evidence.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── statistical_method_id.rs
│   │   ├── statistical_model_id.rs
│   │   ├── model_revision_id.rs
│   │   ├── dataset_reference.rs
│   │   ├── observation_reference.rs
│   │   ├── experiment_reference.rs
│   │   └── calculation_reference.rs
│   │
│   ├── numeric/
│   │   ├── mod.rs
│   │   ├── numeric_contract.rs
│   │   ├── finite_value.rs
│   │   ├── extended_real.rs
│   │   ├── probability_value.rs
│   │   ├── nonnegative_value.rs
│   │   ├── positive_value.rs
│   │   ├── numeric_conversion.rs
│   │   ├── checked_operations.rs
│   │   ├── tolerance.rs
│   │   ├── precision_context.rs
│   │   ├── convergence_context.rs
│   │   ├── numerical_error.rs
│   │   ├── numerical_stability.rs
│   │   ├── compensated_sum.rs
│   │   ├── pairwise_sum.rs
│   │   ├── log_sum_exp.rs
│   │   ├── scaled_product.rs
│   │   └── reproducible_reduction.rs
│   │
│   ├── observations/
│   │   ├── mod.rs
│   │   ├── observation.rs
│   │   ├── observation_value.rs
│   │   ├── observation_weight.rs
│   │   ├── observation_status.rs
│   │   ├── observation_interval.rs
│   │   ├── observation_metadata.rs
│   │   ├── measurement_reference.rs
│   │   ├── missing_observation.rs
│   │   ├── censored_observation.rs
│   │   ├── truncated_observation.rs
│   │   ├── observation_quality.rs
│   │   └── observation_validation.rs
│   │
│   ├── datasets/
│   │   ├── mod.rs
│   │   ├── dataset_view.rs
│   │   ├── dataset_schema.rs
│   │   ├── dataset_metadata.rs
│   │   ├── population.rs
│   │   ├── sample.rs
│   │   ├── paired_sample.rs
│   │   ├── weighted_sample.rs
│   │   ├── grouped_sample.rs
│   │   ├── stratified_sample.rs
│   │   ├── panel_dataset.rs
│   │   ├── longitudinal_dataset.rs
│   │   ├── sparse_dataset.rs
│   │   ├── dataset_partition.rs
│   │   ├── dataset_iterator.rs
│   │   └── dataset_validation.rs
│   │
│   ├── data_quality/
│   │   ├── mod.rs
│   │   ├── quality_report.rs
│   │   ├── completeness.rs
│   │   ├── consistency.rs
│   │   ├── duplicate_detection.rs
│   │   ├── range_validation.rs
│   │   ├── missingness.rs
│   │   ├── sampling_bias.rs
│   │   ├── selection_bias.rs
│   │   ├── survivorship_bias.rs
│   │   ├── measurement_error.rs
│   │   ├── contamination.rs
│   │   └── quality_diagnostics.rs
│   │
│   ├── preprocessing/
│   │   ├── mod.rs
│   │   ├── transformation.rs
│   │   ├── centering.rs
│   │   ├── standardisation.rs
│   │   ├── normalisation.rs
│   │   ├── logarithmic_transform.rs
│   │   ├── box_cox.rs
│   │   ├── yeo_johnson.rs
│   │   ├── differencing.rs
│   │   ├── discretisation.rs
│   │   ├── winsorisation.rs
│   │   ├── trimming.rs
│   │   ├── encoding.rs
│   │   ├── alignment.rs
│   │   │
│   │   └── imputation/
│   │       ├── mod.rs
│   │       ├── imputation_policy.rs
│   │       ├── mean_imputation.rs
│   │       ├── median_imputation.rs
│   │       ├── interpolation_imputation.rs
│   │       ├── multiple_imputation.rs
│   │       └── imputation_evidence.rs
│   │
│   ├── descriptive/
│   │   ├── mod.rs
│   │   ├── count.rs
│   │   ├── sum.rs
│   │   ├── minimum.rs
│   │   ├── maximum.rs
│   │   ├── range.rs
│   │   ├── frequency.rs
│   │   ├── histogram.rs
│   │   ├── summary.rs
│   │   │
│   │   ├── central_tendency/
│   │   │   ├── mod.rs
│   │   │   ├── arithmetic_mean.rs
│   │   │   ├── weighted_mean.rs
│   │   │   ├── geometric_mean.rs
│   │   │   ├── harmonic_mean.rs
│   │   │   ├── quadratic_mean.rs
│   │   │   ├── trimmed_mean.rs
│   │   │   ├── median.rs
│   │   │   └── mode.rs
│   │   │
│   │   ├── dispersion/
│   │   │   ├── mod.rs
│   │   │   ├── population_variance.rs
│   │   │   ├── sample_variance.rs
│   │   │   ├── weighted_variance.rs
│   │   │   ├── standard_deviation.rs
│   │   │   ├── mean_absolute_deviation.rs
│   │   │   ├── median_absolute_deviation.rs
│   │   │   ├── interquartile_range.rs
│   │   │   └── coefficient_of_variation.rs
│   │   │
│   │   ├── moments/
│   │   │   ├── mod.rs
│   │   │   ├── raw_moment.rs
│   │   │   ├── central_moment.rs
│   │   │   ├── standardised_moment.rs
│   │   │   ├── skewness.rs
│   │   │   └── kurtosis.rs
│   │   │
│   │   └── order_statistics/
│   │       ├── mod.rs
│   │       ├── rank.rs
│   │       ├── percentile.rs
│   │       ├── quantile.rs
│   │       ├── quartile.rs
│   │       ├── decile.rs
│   │       ├── quantile_method.rs
│   │       └── weighted_quantile.rs
│   │
│   ├── probability/
│   │   ├── mod.rs
│   │   ├── probability_space.rs
│   │   ├── random_variable.rs
│   │   ├── probability_event.rs
│   │   ├── joint_probability.rs
│   │   ├── marginal_probability.rs
│   │   ├── conditional_probability.rs
│   │   ├── independence.rs
│   │   ├── expectation.rs
│   │   ├── conditional_expectation.rs
│   │   ├── total_probability.rs
│   │   ├── bayes_theorem.rs
│   │   ├── probability_bounds.rs
│   │   ├── characteristic_function.rs
│   │   └── moment_generating_function.rs
│   │
│   ├── combinatorics/
│   │   ├── mod.rs
│   │   ├── factorial.rs
│   │   ├── log_factorial.rs
│   │   ├── permutation.rs
│   │   ├── combination.rs
│   │   ├── binomial_coefficient.rs
│   │   └── multinomial_coefficient.rs
│   │
│   ├── special_functions/
│   │   ├── mod.rs
│   │   ├── erf.rs
│   │   ├── erfc.rs
│   │   ├── inverse_erf.rs
│   │   ├── gamma.rs
│   │   ├── log_gamma.rs
│   │   ├── incomplete_gamma.rs
│   │   ├── beta.rs
│   │   ├── incomplete_beta.rs
│   │   ├── digamma.rs
│   │   ├── trigamma.rs
│   │   ├── bessel.rs
│   │   └── hypergeometric_function.rs
│   │
│   ├── distributions/
│   │   ├── mod.rs
│   │   ├── distribution.rs
│   │   ├── distribution_parameters.rs
│   │   ├── distribution_support.rs
│   │   ├── density.rs
│   │   ├── mass.rs
│   │   ├── cumulative.rs
│   │   ├── survival_function.rs
│   │   ├── log_probability.rs
│   │   ├── inverse_cumulative.rs
│   │   ├── distribution_moments.rs
│   │   ├── distribution_validation.rs
│   │   │
│   │   ├── discrete/
│   │   │   ├── mod.rs
│   │   │   ├── bernoulli.rs
│   │   │   ├── binomial.rs
│   │   │   ├── negative_binomial.rs
│   │   │   ├── geometric.rs
│   │   │   ├── poisson.rs
│   │   │   ├── hypergeometric.rs
│   │   │   ├── categorical.rs
│   │   │   ├── multinomial.rs
│   │   │   ├── discrete_uniform.rs
│   │   │   ├── zipf.rs
│   │   │   └── skellam.rs
│   │   │
│   │   ├── continuous/
│   │   │   ├── mod.rs
│   │   │   ├── normal.rs
│   │   │   ├── lognormal.rs
│   │   │   ├── uniform.rs
│   │   │   ├── exponential.rs
│   │   │   ├── gamma.rs
│   │   │   ├── beta.rs
│   │   │   ├── weibull.rs
│   │   │   ├── student_t.rs
│   │   │   ├── chi_squared.rs
│   │   │   ├── fisher_f.rs
│   │   │   ├── cauchy.rs
│   │   │   ├── laplace.rs
│   │   │   ├── logistic.rs
│   │   │   ├── pareto.rs
│   │   │   ├── triangular.rs
│   │   │   ├── rayleigh.rs
│   │   │   ├── inverse_gaussian.rs
│   │   │   ├── inverse_gamma.rs
│   │   │   ├── gumbel.rs
│   │   │   ├── generalized_extreme_value.rs
│   │   │   ├── generalized_pareto.rs
│   │   │   ├── gompertz.rs
│   │   │   └── burr.rs
│   │   │
│   │   ├── multivariate/
│   │   │   ├── mod.rs
│   │   │   ├── multivariate_normal.rs
│   │   │   ├── multivariate_student_t.rs
│   │   │   ├── dirichlet.rs
│   │   │   ├── wishart.rs
│   │   │   └── inverse_wishart.rs
│   │   │
│   │   ├── composite/
│   │   │   ├── mod.rs
│   │   │   ├── mixture.rs
│   │   │   ├── compound.rs
│   │   │   ├── truncated.rs
│   │   │   ├── zero_inflated.rs
│   │   │   ├── hurdle.rs
│   │   │   └── transformed.rs
│   │   │
│   │   └── empirical/
│   │       ├── mod.rs
│   │       ├── empirical_distribution.rs
│   │       ├── empirical_cdf.rs
│   │       ├── kernel_density.rs
│   │       └── empirical_quantile.rs
│   │
│   ├── dependence/
│   │   ├── mod.rs
│   │   ├── covariance.rs
│   │   ├── covariance_matrix.rs
│   │   ├── correlation_matrix.rs
│   │   ├── pearson.rs
│   │   ├── spearman.rs
│   │   ├── kendall.rs
│   │   ├── partial_correlation.rs
│   │   ├── cross_correlation.rs
│   │   ├── distance_correlation.rs
│   │   ├── tail_dependence.rs
│   │   │
│   │   └── copulas/
│   │       ├── mod.rs
│   │       ├── copula.rs
│   │       ├── gaussian.rs
│   │       ├── student_t.rs
│   │       ├── clayton.rs
│   │       ├── frank.rs
│   │       ├── gumbel.rs
│   │       └── vine.rs
│   │
│   ├── sampling/
│   │   ├── mod.rs
│   │   ├── sampling_plan.rs
│   │   ├── sampling_frame.rs
│   │   ├── sample_size.rs
│   │   ├── sampling_weight.rs
│   │   ├── inclusion_probability.rs
│   │   ├── sampling_error.rs
│   │   ├── finite_population_correction.rs
│   │   ├── simple_random.rs
│   │   ├── systematic.rs
│   │   ├── stratified.rs
│   │   ├── cluster.rs
│   │   ├── multistage.rs
│   │   ├── probability_proportional_to_size.rs
│   │   ├── reservoir.rs
│   │   ├── importance_sampling.rs
│   │   ├── rejection_sampling.rs
│   │   ├── inverse_transform.rs
│   │   ├── sampling_with_replacement.rs
│   │   └── sampling_without_replacement.rs
│   │
│   ├── estimation/
│   │   ├── mod.rs
│   │   ├── point_estimation.rs
│   │   ├── interval_estimation.rs
│   │   ├── maximum_likelihood.rs
│   │   ├── maximum_a_posteriori.rs
│   │   ├── method_of_moments.rs
│   │   ├── least_squares.rs
│   │   ├── weighted_least_squares.rs
│   │   ├── generalised_least_squares.rs
│   │   ├── expectation_maximisation.rs
│   │   ├── unbiased_estimation.rs
│   │   ├── shrinkage.rs
│   │   ├── robust_estimation.rs
│   │   ├── estimator_bias.rs
│   │   ├── estimator_variance.rs
│   │   └── estimation_diagnostics.rs
│   │
│   ├── inference/
│   │   ├── mod.rs
│   │   ├── statistical_hypothesis.rs
│   │   ├── test_statistic.rs
│   │   ├── significance_level.rs
│   │   ├── p_value.rs
│   │   ├── confidence_interval.rs
│   │   ├── prediction_interval.rs
│   │   ├── tolerance_interval.rs
│   │   ├── standard_error.rs
│   │   ├── effect_size.rs
│   │   ├── statistical_power.rs
│   │   ├── type_one_error.rs
│   │   ├── type_two_error.rs
│   │   │
│   │   ├── parametric/
│   │   │   ├── mod.rs
│   │   │   ├── z_test.rs
│   │   │   ├── one_sample_t_test.rs
│   │   │   ├── two_sample_t_test.rs
│   │   │   ├── welch_t_test.rs
│   │   │   ├── paired_t_test.rs
│   │   │   ├── chi_squared_test.rs
│   │   │   ├── fisher_exact_test.rs
│   │   │   ├── f_test.rs
│   │   │   ├── proportion_test.rs
│   │   │   └── equivalence_test.rs
│   │   │
│   │   ├── nonparametric/
│   │   │   ├── mod.rs
│   │   │   ├── mann_whitney.rs
│   │   │   ├── wilcoxon.rs
│   │   │   ├── kruskal_wallis.rs
│   │   │   ├── friedman.rs
│   │   │   ├── sign_test.rs
│   │   │   ├── runs_test.rs
│   │   │   └── permutation_test.rs
│   │   │
│   │   ├── goodness_of_fit/
│   │   │   ├── mod.rs
│   │   │   ├── kolmogorov_smirnov.rs
│   │   │   ├── anderson_darling.rs
│   │   │   ├── shapiro_wilk.rs
│   │   │   ├── jarque_bera.rs
│   │   │   └── chi_squared_fit.rs
│   │   │
│   │   └── multiple_testing/
│   │       ├── mod.rs
│   │       ├── bonferroni.rs
│   │       ├── holm.rs
│   │       ├── benjamini_hochberg.rs
│   │       └── false_discovery_rate.rs
│   │
│   ├── resampling/
│   │   ├── mod.rs
│   │   ├── bootstrap.rs
│   │   ├── parametric_bootstrap.rs
│   │   ├── block_bootstrap.rs
│   │   ├── stratified_bootstrap.rs
│   │   ├── bootstrap_interval.rs
│   │   ├── bias_corrected_interval.rs
│   │   ├── jackknife.rs
│   │   ├── permutation.rs
│   │   └── resampling_diagnostics.rs
│   │
│   ├── regression/
│   │   ├── mod.rs
│   │   ├── regression_model.rs
│   │   ├── regression_result.rs
│   │   ├── design_matrix.rs
│   │   ├── coefficient.rs
│   │   ├── residual.rs
│   │   ├── prediction.rs
│   │   │
│   │   ├── linear/
│   │   │   ├── mod.rs
│   │   │   ├── simple_linear.rs
│   │   │   ├── multiple_linear.rs
│   │   │   ├── polynomial.rs
│   │   │   ├── weighted_linear.rs
│   │   │   └── constrained_linear.rs
│   │   │
│   │   ├── generalised/
│   │   │   ├── mod.rs
│   │   │   ├── generalised_linear.rs
│   │   │   ├── logistic.rs
│   │   │   ├── probit.rs
│   │   │   ├── poisson.rs
│   │   │   ├── negative_binomial.rs
│   │   │   ├── gamma.rs
│   │   │   └── link_function.rs
│   │   │
│   │   ├── regularised/
│   │   │   ├── mod.rs
│   │   │   ├── ridge.rs
│   │   │   ├── lasso.rs
│   │   │   └── elastic_net.rs
│   │   │
│   │   ├── robust/
│   │   │   ├── mod.rs
│   │   │   ├── huber.rs
│   │   │   ├── theil_sen.rs
│   │   │   └── least_absolute_deviation.rs
│   │   │
│   │   ├── nonlinear/
│   │   │   ├── mod.rs
│   │   │   ├── nonlinear_least_squares.rs
│   │   │   ├── exponential_regression.rs
│   │   │   ├── spline_regression.rs
│   │   │   └── quantile_regression.rs
│   │   │
│   │   ├── hierarchical/
│   │   │   ├── mod.rs
│   │   │   ├── mixed_effects.rs
│   │   │   ├── random_effects.rs
│   │   │   └── multilevel_model.rs
│   │   │
│   │   └── diagnostics/
│   │       ├── mod.rs
│   │       ├── residual_analysis.rs
│   │       ├── coefficient_uncertainty.rs
│   │       ├── r_squared.rs
│   │       ├── adjusted_r_squared.rs
│   │       ├── multicollinearity.rs
│   │       ├── variance_inflation_factor.rs
│   │       ├── heteroscedasticity.rs
│   │       ├── leverage.rs
│   │       ├── cooks_distance.rs
│   │       └── specification_diagnostics.rs
│   │
│   ├── time_series/
│   │   ├── mod.rs
│   │   ├── time_series_view.rs
│   │   ├── time_index.rs
│   │   ├── observation_frequency.rs
│   │   ├── irregular_series.rs
│   │   ├── series_alignment.rs
│   │   ├── lag.rs
│   │   ├── lead.rs
│   │   ├── rolling_window.rs
│   │   ├── expanding_window.rs
│   │   ├── autocorrelation.rs
│   │   ├── partial_autocorrelation.rs
│   │   │
│   │   ├── smoothing/
│   │   │   ├── mod.rs
│   │   │   ├── moving_average.rs
│   │   │   ├── weighted_moving_average.rs
│   │   │   ├── exponential_smoothing.rs
│   │   │   ├── holt.rs
│   │   │   ├── holt_winters.rs
│   │   │   └── loess.rs
│   │   │
│   │   ├── decomposition/
│   │   │   ├── mod.rs
│   │   │   ├── trend.rs
│   │   │   ├── seasonality.rs
│   │   │   ├── residual_component.rs
│   │   │   ├── additive.rs
│   │   │   ├── multiplicative.rs
│   │   │   └── stl.rs
│   │   │
│   │   ├── stationarity/
│   │   │   ├── mod.rs
│   │   │   ├── augmented_dickey_fuller.rs
│   │   │   ├── kpss.rs
│   │   │   ├── unit_root.rs
│   │   │   └── structural_break.rs
│   │   │
│   │   ├── models/
│   │   │   ├── mod.rs
│   │   │   ├── autoregressive.rs
│   │   │   ├── moving_average_model.rs
│   │   │   ├── arma.rs
│   │   │   ├── arima.rs
│   │   │   ├── sarima.rs
│   │   │   ├── arimax.rs
│   │   │   ├── ets.rs
│   │   │   ├── vector_autoregression.rs
│   │   │   ├── vector_error_correction.rs
│   │   │   ├── arch.rs
│   │   │   └── garch.rs
│   │   │
│   │   ├── state_space/
│   │   │   ├── mod.rs
│   │   │   ├── state_space_model.rs
│   │   │   ├── transition_model.rs
│   │   │   ├── observation_model.rs
│   │   │   ├── kalman_filter.rs
│   │   │   ├── kalman_smoother.rs
│   │   │   ├── extended_kalman.rs
│   │   │   └── particle_filter.rs
│   │   │
│   │   └── spectral/
│   │       ├── mod.rs
│   │       ├── periodogram.rs
│   │       ├── spectral_density.rs
│   │       ├── fourier_reference.rs
│   │       └── frequency_analysis.rs
│   │
│   ├── forecasting/
│   │   ├── mod.rs
│   │   ├── forecast_request.rs
│   │   ├── forecast_result.rs
│   │   ├── forecast_horizon.rs
│   │   ├── forecast_origin.rs
│   │   ├── naive_forecast.rs
│   │   ├── seasonal_naive.rs
│   │   ├── drift_forecast.rs
│   │   ├── trend_forecast.rs
│   │   ├── probabilistic_forecast.rs
│   │   ├── quantile_forecast.rs
│   │   ├── ensemble_forecast.rs
│   │   ├── hierarchical_forecast.rs
│   │   ├── forecast_reconciliation.rs
│   │   ├── scenario_forecast.rs
│   │   ├── prediction_interval.rs
│   │   ├── model_selection.rs
│   │   └── forecast_diagnostics.rs
│   │
│   ├── multivariate/
│   │   ├── mod.rs
│   │   ├── principal_component_analysis.rs
│   │   ├── factor_analysis.rs
│   │   ├── canonical_correlation.rs
│   │   ├── discriminant_analysis.rs
│   │   ├── multidimensional_scaling.rs
│   │   ├── correspondence_analysis.rs
│   │   ├── independent_component_analysis.rs
│   │   ├── mahalanobis_distance.rs
│   │   ├── multivariate_outliers.rs
│   │   └── dimensionality_diagnostics.rs
│   │
│   ├── clustering/
│   │   ├── mod.rs
│   │   ├── distance_metric.rs
│   │   ├── k_means.rs
│   │   ├── k_medoids.rs
│   │   ├── hierarchical_clustering.rs
│   │   ├── density_clustering.rs
│   │   ├── gaussian_mixture.rs
│   │   ├── silhouette.rs
│   │   └── cluster_validation.rs
│   │
│   ├── bayesian/
│   │   ├── mod.rs
│   │   ├── prior.rs
│   │   ├── likelihood.rs
│   │   ├── posterior.rs
│   │   ├── posterior_predictive.rs
│   │   ├── credible_interval.rs
│   │   ├── bayes_factor.rs
│   │   ├── conjugate_prior.rs
│   │   ├── hierarchical_model.rs
│   │   ├── empirical_bayes.rs
│   │   ├── variational_inference.rs
│   │   │
│   │   ├── mcmc/
│   │   │   ├── mod.rs
│   │   │   ├── metropolis_hastings.rs
│   │   │   ├── gibbs_sampling.rs
│   │   │   ├── hamiltonian_monte_carlo.rs
│   │   │   ├── chain_state.rs
│   │   │   └── chain_configuration.rs
│   │   │
│   │   └── diagnostics/
│   │       ├── mod.rs
│   │       ├── effective_sample_size.rs
│   │       ├── r_hat.rs
│   │       ├── posterior_check.rs
│   │       └── convergence.rs
│   │
│   ├── stochastic/
│   │   ├── mod.rs
│   │   ├── stochastic_process.rs
│   │   ├── stochastic_state.rs
│   │   ├── transition_probability.rs
│   │   ├── random_walk.rs
│   │   ├── markov_chain.rs
│   │   ├── continuous_time_markov.rs
│   │   ├── hidden_markov.rs
│   │   ├── brownian_motion.rs
│   │   ├── geometric_brownian_motion.rs
│   │   ├── poisson_process.rs
│   │   ├── renewal_process.rs
│   │   ├── mean_reverting_process.rs
│   │   ├── ornstein_uhlenbeck.rs
│   │   ├── jump_process.rs
│   │   └── stochastic_differential_equation.rs
│   │
│   ├── simulation/
│   │   ├── mod.rs
│   │   ├── simulation_request.rs
│   │   ├── simulation_result.rs
│   │   ├── simulation_state.rs
│   │   ├── simulation_checkpoint.rs
│   │   ├── simulation_budget.rs
│   │   ├── monte_carlo.rs
│   │   ├── quasi_monte_carlo.rs
│   │   ├── sobol_sequence.rs
│   │   ├── halton_sequence.rs
│   │   ├── scenario_simulation.rs
│   │   ├── discrete_event_simulation.rs
│   │   ├── convergence_monitor.rs
│   │   │
│   │   └── variance_reduction/
│   │       ├── mod.rs
│   │       ├── antithetic_variates.rs
│   │       ├── control_variates.rs
│   │       ├── stratified_simulation.rs
│   │       └── importance_sampling.rs
│   │
│   ├── randomness/
│   │   ├── mod.rs
│   │   ├── random_source.rs
│   │   ├── random_algorithm.rs
│   │   ├── seed.rs
│   │   ├── seed_derivation.rs
│   │   ├── random_stream.rs
│   │   ├── stream_partition.rs
│   │   ├── reproducible_generator.rs
│   │   ├── counter_based_generator.rs
│   │   ├── random_state.rs
│   │   └── random_diagnostics.rs
│   │
│   ├── survival/
│   │   ├── mod.rs
│   │   ├── time_to_event.rs
│   │   ├── censoring.rs
│   │   ├── truncation.rs
│   │   ├── survival_probability.rs
│   │   ├── hazard_function.rs
│   │   ├── cumulative_hazard.rs
│   │   ├── kaplan_meier.rs
│   │   ├── nelson_aalen.rs
│   │   ├── log_rank_test.rs
│   │   ├── cox_proportional_hazards.rs
│   │   ├── accelerated_failure_time.rs
│   │   ├── competing_risks.rs
│   │   ├── recurrent_events.rs
│   │   └── survival_diagnostics.rs
│   │
│   ├── extreme_values/
│   │   ├── mod.rs
│   │   ├── block_maxima.rs
│   │   ├── peaks_over_threshold.rs
│   │   ├── tail_index.rs
│   │   ├── return_level.rs
│   │   ├── return_period.rs
│   │   └── tail_diagnostics.rs
│   │
│   ├── uncertainty/
│   │   ├── mod.rs
│   │   ├── uncertainty_source.rs
│   │   ├── parameter_uncertainty.rs
│   │   ├── measurement_uncertainty.rs
│   │   ├── model_uncertainty.rs
│   │   ├── aleatory_uncertainty.rs
│   │   ├── epistemic_uncertainty.rs
│   │   ├── uncertainty_propagation.rs
│   │   ├── error_propagation.rs
│   │   ├── sensitivity_analysis.rs
│   │   ├── local_sensitivity.rs
│   │   ├── global_sensitivity.rs
│   │   ├── sobol_indices.rs
│   │   └── uncertainty_budget.rs
│   │
│   ├── robust/
│   │   ├── mod.rs
│   │   ├── robust_location.rs
│   │   ├── robust_scale.rs
│   │   ├── influence_function.rs
│   │   ├── breakdown_point.rs
│   │   ├── m_estimator.rs
│   │   └── contamination_model.rs
│   │
│   ├── anomaly/
│   │   ├── mod.rs
│   │   ├── anomaly_score.rs
│   │   ├── anomaly_threshold.rs
│   │   ├── z_score.rs
│   │   ├── modified_z_score.rs
│   │   ├── interquartile_detection.rs
│   │   ├── residual_detection.rs
│   │   ├── distribution_detection.rs
│   │   ├── change_point_detection.rs
│   │   ├── cumulative_sum_detection.rs
│   │   ├── seasonal_anomaly.rs
│   │   └── anomaly_explanation.rs
│   │
│   ├── experimental_design/
│   │   ├── mod.rs
│   │   ├── experiment_design.rs
│   │   ├── randomisation.rs
│   │   ├── control_group.rs
│   │   ├── blocking.rs
│   │   ├── factorial_design.rs
│   │   ├── fractional_factorial.rs
│   │   ├── crossover_design.rs
│   │   ├── repeated_measures.rs
│   │   ├── response_surface.rs
│   │   ├── power_analysis.rs
│   │   │
│   │   └── anova/
│   │       ├── mod.rs
│   │       ├── one_way.rs
│   │       ├── two_way.rs
│   │       ├── repeated_measures.rs
│   │       ├── analysis_of_covariance.rs
│   │       └── post_hoc_comparison.rs
│   │
│   ├── causal_inference/
│   │   ├── mod.rs
│   │   ├── causal_assumptions.rs
│   │   ├── treatment_effect.rs
│   │   ├── confounding.rs
│   │   ├── propensity_score.rs
│   │   ├── matching.rs
│   │   ├── inverse_probability_weighting.rs
│   │   ├── difference_in_differences.rs
│   │   ├── regression_discontinuity.rs
│   │   ├── instrumental_variables.rs
│   │   └── sensitivity_to_confounding.rs
│   │
│   ├── econometrics/
│   │   ├── mod.rs
│   │   ├── panel_regression.rs
│   │   ├── fixed_effects.rs
│   │   ├── random_effects.rs
│   │   ├── two_stage_least_squares.rs
│   │   ├── generalised_method_of_moments.rs
│   │   ├── cointegration.rs
│   │   ├── granger_predictability.rs
│   │   ├── elasticity_estimation.rs
│   │   └── econometric_diagnostics.rs
│   │
│   ├── index_numbers/
│   │   ├── mod.rs
│   │   ├── index_reference.rs
│   │   ├── index_weights.rs
│   │   ├── laspeyres.rs
│   │   ├── paasche.rs
│   │   ├── fisher.rs
│   │   ├── tornqvist.rs
│   │   ├── chained_index.rs
│   │   ├── rebasing.rs
│   │   └── index_validation.rs
│   │
│   ├── inequality/
│   │   ├── mod.rs
│   │   ├── lorenz_curve.rs
│   │   ├── gini_coefficient.rs
│   │   ├── theil_index.rs
│   │   ├── atkinson_index.rs
│   │   ├── concentration_index.rs
│   │   ├── quantile_ratio.rs
│   │   └── inequality_decomposition.rs
│   │
│   ├── survey/
│   │   ├── mod.rs
│   │   ├── survey_design.rs
│   │   ├── survey_weights.rs
│   │   ├── design_effect.rs
│   │   ├── weighted_population_estimate.rs
│   │   ├── nonresponse_adjustment.rs
│   │   ├── post_stratification.rs
│   │   ├── calibration_weights.rs
│   │   ├── ratio_estimation.rs
│   │   └── survey_variance.rs
│   │
│   ├── spatial/
│   │   ├── mod.rs
│   │   ├── spatial_observation.rs
│   │   ├── spatial_weights.rs
│   │   ├── spatial_autocorrelation.rs
│   │   ├── morans_i.rs
│   │   ├── gearys_c.rs
│   │   ├── variogram.rs
│   │   ├── kriging.rs
│   │   └── spatial_regression.rs
│   │
│   ├── information_theory/
│   │   ├── mod.rs
│   │   ├── entropy.rs
│   │   ├── cross_entropy.rs
│   │   ├── mutual_information.rs
│   │   ├── conditional_entropy.rs
│   │   ├── kullback_leibler.rs
│   │   └── jensen_shannon.rs
│   │
│   ├── reliability/
│   │   ├── mod.rs
│   │   ├── failure_distribution.rs
│   │   ├── reliability_function.rs
│   │   ├── failure_rate.rs
│   │   ├── mean_time_to_failure.rs
│   │   ├── mean_time_between_failures.rs
│   │   └── reliability_estimation.rs
│   │
│   ├── quality_control/
│   │   ├── mod.rs
│   │   ├── control_limits.rs
│   │   ├── process_capability.rs
│   │   ├── process_variability.rs
│   │   ├── acceptance_sampling.rs
│   │   │
│   │   └── control_charts/
│   │       ├── mod.rs
│   │       ├── x_bar.rs
│   │       ├── range_chart.rs
│   │       ├── standard_deviation_chart.rs
│   │       ├── proportion_chart.rs
│   │       ├── count_chart.rs
│   │       ├── cusum.rs
│   │       └── ewma.rs
│   │
│   ├── linear_algebra/
│   │   ├── mod.rs
│   │   ├── vector_view.rs
│   │   ├── matrix_view.rs
│   │   ├── matrix_operations.rs
│   │   ├── sparse_matrix.rs
│   │   ├── symmetric_matrix.rs
│   │   ├── positive_semidefinite.rs
│   │   ├── condition_number.rs
│   │   ├── linear_solver.rs
│   │   │
│   │   └── decomposition/
│   │       ├── mod.rs
│   │       ├── cholesky.rs
│   │       ├── qr.rs
│   │       ├── lu.rs
│   │       ├── singular_value.rs
│   │       └── eigenvalue.rs
│   │
│   ├── numerical_analysis/
│   │   ├── mod.rs
│   │   ├── interpolation.rs
│   │   ├── linear_interpolation.rs
│   │   ├── cubic_spline.rs
│   │   ├── monotone_interpolation.rs
│   │   ├── extrapolation.rs
│   │   ├── numerical_differentiation.rs
│   │   ├── finite_difference.rs
│   │   │
│   │   ├── integration/
│   │   │   ├── mod.rs
│   │   │   ├── trapezoidal.rs
│   │   │   ├── simpson.rs
│   │   │   ├── gaussian_quadrature.rs
│   │   │   └── adaptive_quadrature.rs
│   │   │
│   │   └── root_finding/
│   │       ├── mod.rs
│   │       ├── bisection.rs
│   │       ├── newton_raphson.rs
│   │       ├── secant.rs
│   │       └── brent.rs
│   │
│   ├── optimisation/
│   │   ├── mod.rs
│   │   ├── objective_function.rs
│   │   ├── optimisation_constraint.rs
│   │   ├── optimisation_result.rs
│   │   ├── stopping_criteria.rs
│   │   ├── gradient.rs
│   │   ├── hessian.rs
│   │   ├── gradient_descent.rs
│   │   ├── newton_method.rs
│   │   ├── bfgs.rs
│   │   ├── limited_memory_bfgs.rs
│   │   ├── nelder_mead.rs
│   │   ├── coordinate_descent.rs
│   │   ├── constrained_optimisation.rs
│   │   ├── convex_optimisation.rs
│   │   ├── quadratic_programming.rs
│   │   └── optimisation_diagnostics.rs
│   │
│   ├── model_evaluation/
│   │   ├── mod.rs
│   │   ├── evaluation_context.rs
│   │   ├── evaluation_report.rs
│   │   ├── training_partition.rs
│   │   ├── validation_partition.rs
│   │   ├── holdout_partition.rs
│   │   ├── cross_validation.rs
│   │   ├── rolling_origin_validation.rs
│   │   ├── walk_forward_validation.rs
│   │   ├── information_criteria.rs
│   │   ├── akaike.rs
│   │   ├── bayesian_information_criterion.rs
│   │   ├── calibration.rs
│   │   ├── overfitting.rs
│   │   ├── underfitting.rs
│   │   ├── data_leakage.rs
│   │   │
│   │   └── metrics/
│   │       ├── mod.rs
│   │       ├── mean_absolute_error.rs
│   │       ├── mean_squared_error.rs
│   │       ├── root_mean_squared_error.rs
│   │       ├── mean_absolute_percentage_error.rs
│   │       ├── symmetric_percentage_error.rs
│   │       ├── mean_absolute_scaled_error.rs
│   │       ├── log_loss.rs
│   │       ├── brier_score.rs
│   │       ├── quantile_loss.rs
│   │       ├── interval_coverage.rs
│   │       └── continuous_ranked_probability_score.rs
│   │
│   ├── streaming/
│   │   ├── mod.rs
│   │   ├── streaming_observation.rs
│   │   ├── streaming_accumulator.rs
│   │   ├── online_mean.rs
│   │   ├── online_variance.rs
│   │   ├── online_covariance.rs
│   │   ├── online_regression.rs
│   │   ├── online_histogram.rs
│   │   ├── streaming_quantile.rs
│   │   ├── rolling_statistics.rs
│   │   ├── incremental_estimation.rs
│   │   ├── accumulator_merge.rs
│   │   ├── accumulator_snapshot.rs
│   │   └── streaming_diagnostics.rs
│   │
│   ├── approximation/
│   │   ├── mod.rs
│   │   ├── approximation_contract.rs
│   │   ├── approximation_error.rs
│   │   ├── quantile_sketch.rs
│   │   ├── kll_sketch.rs
│   │   ├── t_digest.rs
│   │   ├── cardinality_estimation.rs
│   │   ├── hyperloglog.rs
│   │   ├── count_min_sketch.rs
│   │   └── sketch_merge.rs
│   │
│   ├── distributed/
│   │   ├── mod.rs
│   │   ├── partition_descriptor.rs
│   │   ├── partial_statistics.rs
│   │   ├── merge_contract.rs
│   │   ├── deterministic_merge.rs
│   │   ├── partition_validation.rs
│   │   ├── duplicate_partition_detection.rs
│   │   ├── distributed_covariance.rs
│   │   ├── distributed_regression.rs
│   │   ├── distributed_sampling.rs
│   │   ├── distributed_simulation.rs
│   │   └── distributed_result_evidence.rs
│   │
│   ├── execution/
│   │   ├── mod.rs
│   │   ├── execution_profile.rs
│   │   ├── computation_budget.rs
│   │   ├── memory_budget.rs
│   │   ├── iteration_budget.rs
│   │   ├── precision_budget.rs
│   │   ├── cancellation.rs
│   │   ├── progress_reference.rs
│   │   ├── computation_checkpoint.rs
│   │   ├── reproducibility_mode.rs
│   │   └── execution_diagnostics.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── method_registry.rs
│   │   ├── distribution_registry.rs
│   │   ├── model_definition_registry.rs
│   │   ├── method_descriptor.rs
│   │   ├── method_capabilities.rs
│   │   ├── method_versioning.rs
│   │   ├── registry_snapshot.rs
│   │   ├── registry_validation.rs
│   │   └── custom_method_definition.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── validation_context.rs
│   │   ├── validation_report.rs
│   │   ├── parameter_validation.rs
│   │   ├── sample_validation.rs
│   │   ├── distribution_validation.rs
│   │   ├── matrix_validation.rs
│   │   ├── assumption_validation.rs
│   │   ├── convergence_validation.rs
│   │   ├── precision_validation.rs
│   │   └── resource_validation.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── calculation_provenance.rs
│   │   ├── dataset_lineage.rs
│   │   ├── transformation_lineage.rs
│   │   ├── model_lineage.rs
│   │   ├── method_lineage.rs
│   │   ├── parameter_lineage.rs
│   │   ├── seed_lineage.rs
│   │   └── reproducibility_evidence.rs
│   │
│   ├── privacy/
│   │   ├── mod.rs
│   │   ├── aggregation_disclosure.rs
│   │   ├── disclosure_risk.rs
│   │   ├── suppression_policy_reference.rs
│   │   ├── sensitivity_bound.rs
│   │   ├── differential_privacy_mechanism.rs
│   │   ├── privacy_budget_reference.rs
│   │   └── privacy_diagnostics.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── statistical_schema.rs
│   │   ├── statistical_exchange.rs
│   │   ├── model_exchange.rs
│   │   ├── result_exchange.rs
│   │   ├── schema_version.rs
│   │   ├── mapping_report.rs
│   │   │
│   │   ├── sdmx/
│   │   │   ├── mod.rs
│   │   │   ├── observation_mapping.rs
│   │   │   └── metadata_mapping.rs
│   │   │
│   │   └── formats/
│   │       ├── mod.rs
│   │       ├── json_mapping.rs
│   │       ├── csv_mapping.rs
│   │       └── columnar_mapping.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_normal.rs
│   │   ├── legacy_probability.rs
│   │   ├── legacy_numeric_mapping.rs
│   │   ├── legacy_forecast_mapping.rs
│   │   ├── legacy_sampling_mapping.rs
│   │   ├── legacy_risk_mapping.rs
│   │   ├── schema_migration.rs
│   │   └── migration_report.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── insufficient_data.rs
│       ├── invalid_distribution.rs
│       ├── invalid_parameter.rs
│       ├── missing_observation.rs
│       ├── singular_matrix.rs
│       ├── unstable_computation.rs
│       ├── nonconvergence.rs
│       ├── assumption_violation.rs
│       ├── excessive_uncertainty.rs
│       ├── model_misspecification.rs
│       ├── data_leakage.rs
│       ├── resource_exhaustion.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── method_definitions/
│   │   ├── descriptive/
│   │   ├── probability/
│   │   ├── inference/
│   │   ├── regression/
│   │   ├── forecasting/
│   │   ├── sampling/
│   │   └── simulation/
│   ├── distribution_definitions/
│   │   ├── discrete/
│   │   ├── continuous/
│   │   ├── multivariate/
│   │   └── composite/
│   ├── reference_constants/
│   ├── reference_coefficients/
│   ├── reference_tables/
│   ├── benchmark_datasets/
│   ├── numerical_test_vectors/
│   ├── statistical_test_vectors/
│   ├── method_metadata/
│   ├── interoperability_mappings/
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── mathematical_foundations/
│   ├── numerical_precision/
│   ├── descriptive_statistics/
│   ├── probability/
│   ├── distributions/
│   ├── sampling/
│   ├── inference/
│   ├── estimation/
│   ├── regression/
│   ├── time_series/
│   ├── forecasting/
│   ├── multivariate/
│   ├── bayesian/
│   ├── stochastic_processes/
│   ├── simulation/
│   ├── survival_analysis/
│   ├── uncertainty/
│   ├── econometrics/
│   ├── numerical_analysis/
│   ├── optimisation/
│   ├── model_validation/
│   ├── streaming/
│   ├── distributed/
│   ├── actuarial_integration/
│   ├── financial_math_integration/
│   ├── valuation_integration/
│   ├── risk_integration/
│   ├── privacy/
│   ├── security/
│   ├── reproducibility/
│   ├── interoperability/
│   ├── data_governance/
│   ├── performance/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── foundation/
│   ├── numeric/
│   ├── observations/
│   ├── datasets/
│   ├── data_quality/
│   ├── preprocessing/
│   ├── descriptive/
│   ├── probability/
│   ├── combinatorics/
│   ├── special_functions/
│   ├── distributions/
│   │   ├── discrete/
│   │   ├── continuous/
│   │   ├── multivariate/
│   │   ├── composite/
│   │   └── empirical/
│   ├── dependence/
│   ├── sampling/
│   ├── estimation/
│   ├── inference/
│   ├── resampling/
│   ├── regression/
│   ├── time_series/
│   ├── forecasting/
│   ├── multivariate/
│   ├── clustering/
│   ├── bayesian/
│   ├── stochastic/
│   ├── simulation/
│   ├── randomness/
│   ├── survival/
│   ├── extreme_values/
│   ├── uncertainty/
│   ├── robust/
│   ├── anomaly/
│   ├── experimental_design/
│   ├── causal_inference/
│   ├── econometrics/
│   ├── index_numbers/
│   ├── inequality/
│   ├── survey/
│   ├── spatial/
│   ├── information_theory/
│   ├── reliability/
│   ├── quality_control/
│   ├── linear_algebra/
│   ├── numerical_analysis/
│   ├── optimisation/
│   ├── model_evaluation/
│   ├── streaming/
│   ├── approximation/
│   ├── distributed/
│   ├── execution/
│   ├── registry/
│   ├── provenance/
│   ├── privacy/
│   ├── interoperability/
│   ├── compatibility/
│   ├── actuarial_integration/
│   ├── financial_math_integration/
│   ├── valuation_integration/
│   ├── risk_integration/
│   ├── reference_accuracy/
│   ├── numerical_stability/
│   ├── reproducibility/
│   ├── conformance/
│   ├── regression_tests/
│   ├── property/
│   ├── fuzz/
│   ├── concurrency/
│   ├── offline/
│   ├── recovery/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── descriptive_statistics.rs
    ├── probability_distributions.rs
    ├── quantile_calculation.rs
    ├── covariance_matrix.rs
    ├── regression.rs
    ├── time_series.rs
    ├── forecasting.rs
    ├── sampling.rs
    ├── monte_carlo.rs
    ├── survival_analysis.rs
    ├── matrix_decomposition.rs
    ├── numerical_integration.rs
    ├── optimisation.rs
    ├── streaming_statistics.rs
    ├── approximate_statistics.rs
    ├── distributed_merge.rs
    ├── memory_efficiency.rs
    └── concurrent_calculation.rs
```

### 6.1 Structural requirements

Every source file shall have a distinct mathematical or architectural responsibility.

The proposed structure must be reconciled before implementation to prevent duplicate algorithms.

For example:

| Shared operation             | Single authoritative implementation |
| ---------------------------- | ----------------------------------- |
| Normal distribution          | distributions/continuous/normal.rs  |
| Error function               | special_functions/erf.rs            |
| Generic least-squares solver | estimation/least_squares.rs         |
| Linear regression            | Regression consuming least-squares  |
| Importance sampling          | Sampling, reused by Simulation      |
| Quantile calculation         | Descriptive order statistics        |
| Generic root finding         | Numerical Analysis                  |
| Generic matrix decomposition | Linear Algebra                      |
| Confidence intervals         | Inference                           |
| Forecast-specific intervals  | Forecasting consuming Inference     |

Where an existing approved Safe Rust numerical library provides the required implementation, Statistics should wrap and validate that implementation rather than unnecessarily rewrite it.

### 7\. Canonical statistical model

```text
StatisticalCalculation
├── Identity
│   ├── Calculation reference
│   ├── Method reference
│   └── Method version
├── Input
│   ├── Dataset references
│   ├── Observation definitions
│   ├── Measurement metadata
│   └── Sampling information
├── Mathematical configuration
│   ├── Parameters
│   ├── Assumptions
│   ├── Precision requirements
│   └── Convergence requirements
├── Execution configuration
│   ├── Resource budget
│   ├── Reproducibility mode
│   ├── Randomness configuration
│   └── Partition information
├── Result
│   ├── Estimate
│   ├── Uncertainty
│   ├── Numerical error
│   ├── Diagnostics
│   └── Convergence status
└── Evidence
    ├── Dataset lineage
    ├── Transformation lineage
    ├── Algorithm version
    ├── Parameter lineage
    └── Reproducibility evidence
```

A statistical result shall not consist solely of an unexplained numerical value.

The relevant assumptions, methodology, uncertainty and limitations must remain accessible.

### 8\. Proposed Rust interfaces

The following interfaces illustrate the target architecture. They are not existing repository APIs.

```rust
#![forbid(unsafe_code)]

pub trait StatisticalMethod {
    type Input;
    type Output;

    fn evaluate(
        &self,
        input: &Self::Input,
        context: &StatisticalContext,
    ) -> Result<
        StatisticalResult<Self::Output>,
        StatisticsError,
    >;
}

pub trait ContinuousDistribution {
    fn density(
        &self,
        x: f64,
    ) -> Result<f64, StatisticsError>;

    fn cumulative(
        &self,
        x: f64,
    ) -> Result<Probability, StatisticsError>;

    fn survival(
        &self,
        x: f64,
    ) -> Result<Probability, StatisticsError>;

    fn quantile(
        &self,
        probability: Probability,
    ) -> Result<QuantileValue, StatisticsError>;
}

pub trait MergeableStatistic {
    type Observation;
    type Output;

    fn update(
        &mut self,
        observation: Self::Observation,
    ) -> Result<(), StatisticsError>;

    fn merge(
        &mut self,
        other: &Self,
    ) -> Result<(), StatisticsError>;

    fn finalise(
        &self,
    ) -> Result<Self::Output, StatisticsError>;
}
```

These interfaces require further review of numeric types, endpoint semantics, approximation contracts and dependency boundaries before freezing.

### 9\. Numerical precision architecture

Statistics must distinguish exact arithmetic from approximate mathematical computation.

| Quantity              | Required representation                       |
| --------------------- | --------------------------------------------- |
| Observation count     | Checked integer                               |
| Exact frequency       | Checked integer                               |
| Monetary observation  | Authoritative Money                           |
| Exact rational weight | Approved rational representation              |
| Probability           | Validated numerical representation            |
| Statistical estimate  | Precision-controlled numerical representation |
| Distribution density  | Precision-controlled numerical representation |
| Matrix coefficient    | Approved numerical representation             |
| Numerical uncertainty | Explicit error estimate or bound              |
| Simulation result     | Estimate with sampling uncertainty            |

Floating-point arithmetic is appropriate for many statistical algorithms, including logarithms, probability distributions, regression and simulations.

However, floating-point results shall not become authoritative financial balances without an explicit, validated conversion through the existing monetary foundation.

### 9.1 Numerical safeguards

Statistics shall support checked arithmetic, compensated summation, stable variance algorithms, scaled products, logarithmic probability calculations, numerical conditioning diagnostics, explicit convergence requirements and configurable accuracy policies.

There shall be no universal assumption that every statistical calculation is accurate to six decimal places.

Vimbai's monetary wire precision is separate from statistical computational precision.

### 10\. Observation semantics

The foundation must distinguish the following states.

| State          | Meaning                                                    |
| -------------- | ---------------------------------------------------------- |
| Observed       | Actual observation available                               |
| Zero           | Known numerical zero                                       |
| Missing        | Observation unavailable                                    |
| Invalid        | Observation fails validation                               |
| Estimated      | Observation derived through estimation                     |
| Imputed        | Missing observation replaced under an explicit method      |
| Censored       | Only partial information about the value is available      |
| Truncated      | Observation population restricted by a selection mechanism |
| Suppressed     | Observation withheld under a disclosure policy             |
| Not applicable | Observation does not apply                                 |

Missing observations must never silently become zero.

This requirement directly addresses the numerical fallback behaviour observed in the existing Ledger Core analytics source.

### 11\. Data quality architecture

Before statistical analysis, applicable data quality checks shall identify:

* Missing observations.

* Duplicate observations.

* Inconsistent measurements.

* Invalid numerical values.

* Sampling and selection bias.

* Survivorship bias.

* Measurement errors.

* Inconsistent observation frequencies.

* Incompatible units or denominations.

* Insufficient observations.

* Potential data leakage.

* Unrepresentative samples.

Data quality findings shall remain distinct from the original data.

Statistics shall not silently modify source records.

### 12\. Descriptive statistics

The foundation shall provide reusable descriptive calculations across all Vimbai Books.

### Illustrative descriptive statistics

Enter numerical observations separated by commas

100, 150, 200, 250, 300

Observations

### 5

Mean

### 200

Median

### 200

Population variance

### 5,000

Standard deviation

### 70.7107

Range

### 200

Interactive illustration only. Production calculations require validated inputs and the approved numerical precision contracts.

The crate shall explicitly distinguish population variance from sample variance.

\\sigma^2=\\frac{\\sum_{i=1}^{N}(x_i-\\mu)^2}{N}s^2=\\frac{\\sum_{i=1}^{n}(x_i-\\bar{x})^2}{n-1}

Sample variance is undefined for fewer than two observations under this estimator. It must not automatically return zero.

### 13\. Probability architecture

The crate shall provide general probability mathematics, including conditional probability, joint probability, marginal probability, independence, expectations and probability bounds.

Bayes' theorem shall have one authoritative mathematical implementation.

P(A\\mid B)=\\frac{P(B\\mid A)P(A)}{P(B)}

The implementation must validate the denominator and applicable probability assumptions.

A probability shall remain within its mathematically permitted range.

Probability density, however, is not the same as probability and may exceed one.

### 14\. Probability distributions

### Illustrative probability distributions

Illustrative shapes. Actual distributions depend on their validated parameters.

Each supported distribution shall expose applicable operations.

| Operation | Meaning                                               |
| --------- | ----------------------------------------------------- |
| PDF       | Probability density function                          |
| PMF       | Probability mass function                             |
| CDF       | Cumulative distribution function                      |
| SF        | Survival function                                     |
| Quantile  | Inverse cumulative function                           |
| Log PDF   | Logarithmic density                                   |
| Log PMF   | Logarithmic probability mass                          |
| Log SF    | Logarithmic survival probability                      |
| Mean      | Expected value, where defined                         |
| Variance  | Distribution variance, where defined                  |
| Sampling  | Generate observations under an approved random source |

Not every distribution possesses a finite mean or variance.

The crate shall represent undefined and infinite mathematical quantities explicitly.

### 15\. Normal distribution migration

The existing repository already provides:

```rust
vimbai_common::normal::erf
vimbai_common::normal::norm_cdf
vimbai_common::normal::norm_pdf
vimbai_common::normal::d1_d2
vimbai_common::normal::black_scholes_call
vimbai_common::normal::black_scholes_put
```

These functions must be separated according to responsibility.

| Existing function  | Proposed authoritative owner                      |
| ------------------ | ------------------------------------------------- |
| erf                | Statistics special functions                      |
| norm_cdf           | Statistics normal distribution                    |
| norm_pdf           | Statistics normal distribution                    |
| d1_d2              | Approved specialist financial model owner         |
| black_scholes_call | Valuation or approved financial pricing component |
| black_scholes_put  | Valuation or approved financial pricing component |
| payload_text       | Existing shared payload infrastructure            |

Legacy consumers shall continue working through compatibility interfaces until migration is verified.

There must not be two independent normal distribution implementations after migration.

### 16\. Correlation and covariance

The foundation shall support Pearson, Spearman, Kendall, partial and cross-correlation, covariance matrices and general dependence models.

Positive

Weak

Negative

Correlation does not establish causation.

The crate must validate matrix symmetry, dimensions, positive semidefiniteness where required and numerical conditioning.

A constant series has undefined Pearson correlation with another series because its variance is zero.

The implementation must not fabricate a correlation of zero or one.

### 17\. Sampling architecture

Statistics shall provide sampling mathematics for research, auditing, surveys, simulations and institutional analysis.

| Sampling method                  | Potential use                      |
| -------------------------------- | ---------------------------------- |
| Simple random                    | General representative sampling    |
| Systematic                       | Sampling ordered populations       |
| Stratified                       | Representing population subgroups  |
| Cluster                          | Geographically grouped populations |
| Multistage                       | Large institutional surveys        |
| Reservoir                        | Streaming datasets                 |
| Importance                       | Rare-event estimation              |
| Probability proportional to size | Size-weighted selection            |
| Bootstrap                        | Estimation of sampling uncertainty |

The Audit domain shall retain responsibility for audit objectives, materiality, audit procedures and professional conclusions.

Statistics shall provide the reusable sampling algorithms.

### 18\. Statistical inference

The foundation shall support hypothesis testing, confidence intervals, effect sizes, standard errors, statistical power and multiple-testing corrections.

A statistical test result shall preserve:

```text
HypothesisTestResult
├── Null hypothesis reference
├── Alternative hypothesis reference
├── Test method
├── Test statistic
├── Degrees of freedom, where applicable
├── Significance level
├── P-value
├── Effect size
├── Confidence interval
├── Assumption diagnostics
└── Interpretation limitations
```

A p-value shall not be presented as the probability that the null hypothesis is true.

Statistical significance shall not automatically imply financial, economic or practical significance.

Significance thresholds must be supplied through explicit configuration rather than universally hardcoded.

### 19\. Regression architecture

Statistics shall support simple, multiple, polynomial, logistic, Poisson, regularised, robust, nonlinear, hierarchical and other approved regression models.

### Illustrative regression

Illustrative fitted relationship and uncertainty band, not actual Vimbai financial data.

Regression results shall include coefficient estimates, residual diagnostics, model assumptions, uncertainty and applicable goodness-of-fit measurements.

The crate shall detect singular design matrices, multicollinearity, invalid parameters and insufficient data.

### 20\. Time-series architecture

The foundation shall support regularly and irregularly spaced observations.

Examples include hourly sales, daily cash movements, monthly expenses, quarterly production, annual population statistics and historical market observations.

Calendar shall remain authoritative for temporal calculations.

Statistics shall own mathematical operations performed on the observations.

Supported capabilities include moving averages, exponential smoothing, trend decomposition, seasonality, autocorrelation, stationarity testing, ARIMA, state-space models and conditional variance models.

A missing observation period shall not automatically be interpreted as zero activity.

### 21\. Forecasting architecture

Statistics shall provide general forecasting algorithms independently of the type of data being forecast.

Illustrative forecast with widening uncertainty. Values are hypothetical.

The foundation shall distinguish observed values, fitted values, forecast values, scenarios, confidence intervals and prediction intervals.

Forecasts shall never be represented as actual economic events.

The existing Budgeting domain shall retain ownership of budgets, cash planning, financial objectives and budget approval.

Statistics shall provide the mathematical forecasting capability.

### 22\. Model selection and validation

Forecasting and statistical models shall be selected according to applicable evidence.

| Method                    | Purpose                                       |
| ------------------------- | --------------------------------------------- |
| Holdout validation        | Evaluate unseen observations                  |
| Cross-validation          | Assess generalisation                         |
| Rolling-origin validation | Evaluate time-dependent forecasts             |
| Walk-forward validation   | Preserve chronological ordering               |
| AIC                       | Compare applicable statistical models         |
| BIC                       | Compare model fit and complexity              |
| Residual diagnostics      | Identify model deficiencies                   |
| Calibration               | Compare predicted probabilities with outcomes |

Model selection shall not rely exclusively on one goodness-of-fit threshold.

The crate must prevent future observations from leaking into historical model training or validation.

### 23\. Bayesian statistics

Statistics shall support prior distributions, likelihood functions, posterior distributions, posterior predictive distributions, credible intervals and Bayesian estimation.

Bayesian results shall preserve the applicable prior assumptions.

Different prior distributions may produce different conclusions from identical observations.

The crate shall support applicable convergence diagnostics for sampling-based inference, including effective sample size and R-hat.

A nonconverged posterior calculation shall not be presented as a verified final estimate.

### 24\. Multivariate statistics

The foundation shall support mathematical analysis involving multiple variables simultaneously.

Potential capabilities include principal component analysis, factor analysis, canonical correlation, discriminant analysis, clustering, multivariate distributions and covariance analysis.

Applications may include:

| Application                    | Statistical capability       |
| ------------------------------ | ---------------------------- |
| Household expenditure analysis | Multivariate relationships   |
| Enterprise performance         | Factor analysis              |
| Financial portfolios           | Covariance analysis          |
| Manufacturing                  | Process variation analysis   |
| Government statistics          | Population subgroup analysis |
| Agriculture                    | Multiple production factors  |
| Economic research              | Multivariate modelling       |

Statistics shall not independently assign business meanings to mathematical clusters or components.

### 25\. Stochastic processes

The foundation shall support general mathematical models of uncertain processes evolving over time.

| Process                | Potential application                  |
| ---------------------- | -------------------------------------- |
| Random walk            | Sequential uncertain observations      |
| Markov chain           | State transitions                      |
| Brownian motion        | Continuous stochastic modelling        |
| Poisson process        | Random event arrivals                  |
| Renewal process        | Repeated event occurrences             |
| Mean-reverting process | Values tending toward a long-run level |
| Jump process           | Discontinuous changes                  |
| Hidden Markov model    | Inference of unobserved states         |

Specialist financial, actuarial and economic components shall determine how these mathematical models apply to their respective domains.

### 26\. Monte Carlo simulation

### Illustrative Monte Carlo precision

Number of independent simulation paths

100 paths

1,000 paths

10,000 paths

100,000 paths

1,000,000 paths

Assumed outcome standard deviation

20

Estimated standard error

### 0.2000

Approx. 95% error margin

### ±0.3920

Analytical illustration assuming independent paths and an appropriate normal approximation. No actual simulation is executed here.

Simulation shall support configurable path counts, convergence requirements, reproducible random streams, checkpoint references, variance reduction and uncertainty reporting.

There shall be no arbitrary fixed simulation path limit.

Resource budgets shall determine whether computation can continue safely.

### 27\. Randomness architecture

Statistical randomness shall be separated from cryptographic randomness.

| Randomness type                    | Authoritative responsibility              |
| ---------------------------------- | ----------------------------------------- |
| Reproducible simulation randomness | Statistics                                |
| Statistical sampling randomness    | Statistics                                |
| Randomised experimental design     | Statistics                                |
| Cryptographic keys                 | Security                                  |
| Authentication tokens              | Security                                  |
| Cryptographic nonces               | Security                                  |
| Secure identity generation         | Approved identity/security infrastructure |

Statistical pseudorandom generators shall not be used for cryptographic security.

Reproducible simulations shall preserve the random algorithm, version, seed, stream partition and execution configuration.

Distributed workers must not accidentally reuse identical random streams.

### 28\. Survival analysis

Statistics shall own general time-to-event mathematics.

Illustrative survival function for an unspecified time-to-event process.

General survival mathematics includes survival probabilities, hazard functions, Kaplan–Meier estimation, Nelson–Aalen estimation, Cox regression, censoring and competing risks.

These methods may apply to equipment failure, employee retention, customer retention, loan defaults or biological survival.

The statistical foundation shall not assume that every survival observation concerns human mortality.

### 29\. Actuarial integration

The existing `ACTUARIAL-DESIGN.md` explicitly states that Actuarial must not become another statistical engine.

The Statistics architecture shall respect this requirement.

Statistics

General probability distributions, survival mathematics, stochastic processes, sampling, regression and simulation.

Actuarial

Mortality tables, longevity projections, insurance mathematics, pension mathematics and life-contingent financial models.

Valuation and Accounting

Applicable financial measurement, recognition and disclosure.

Ledger infrastructure

Authorised and independently verifiable financial recording.

### 29.1 Authoritative ownership

| Mathematical capability     | Statistics           | Actuarial              |
| --------------------------- | -------------------- | ---------------------- |
| Normal distribution         | Owns                 | Consumes               |
| Poisson distribution        | Owns                 | Consumes               |
| Weibull distribution        | Owns                 | Consumes               |
| Gamma distribution          | Owns                 | Consumes               |
| General hazard function     | Owns                 | Consumes               |
| Kaplan–Meier estimator      | Owns                 | Consumes               |
| General Cox regression      | Owns                 | Consumes               |
| Monte Carlo engine          | Owns                 | Consumes               |
| General Markov process      | Owns                 | Consumes               |
| Mortality table semantics   | Does not own         | Owns                   |
| Mortality improvement model | Does not own         | Owns                   |
| Life expectancy assumptions | Does not own         | Owns                   |
| Life-contingent annuity     | Does not own         | Owns                   |
| Pension benefit projections | Does not own         | Owns                   |
| Insurance premium model     | Does not own         | Owns                   |
| Actuarial reserve model     | Does not own         | Owns                   |
| Insurance claim development | Generic methods only | Owns specialist models |

### 29.2 Actuarial non-duplication rule

For example, an actuarial mortality model may consume a general Gompertz distribution from Statistics.

Actuarial shall own the interpretation of mortality parameters, age conventions, mortality assumptions, population applicability and life-contingent consequences.

It shall not implement another competing Gompertz mathematical distribution.

Likewise, Statistics shall not maintain actuarial mortality tables or insurance reserve calculations.

### 30\. Financial Mathematics integration

| Capability                       | Authoritative owner                         |
| -------------------------------- | ------------------------------------------- |
| General expectation              | Statistics                                  |
| General numerical integration    | Statistics or approved numerical foundation |
| General root finding             | Statistics or approved numerical foundation |
| General regression               | Statistics                                  |
| General probability              | Statistics                                  |
| Compound interest                | Financial Mathematics                       |
| Discount factors                 | Financial Mathematics                       |
| Effective interest rate          | Financial Mathematics                       |
| Loan amortisation                | Financial Mathematics                       |
| Internal rate of return          | Financial Mathematics                       |
| Financial return conventions     | Financial Mathematics                       |
| Financial cash-flow calculations | Financial Mathematics                       |

Financial Mathematics may consume Statistics root-finding algorithms for solving internal rates of return.

Statistics shall not implement another financial IRR engine.

### 31\. Valuation integration

Valuation may consume statistical estimation, probability distributions, simulation, optimisation and uncertainty measurements.

For example, a valuation model may require a regression-estimated relationship, a stochastic projection or a Monte Carlo estimate.

Statistics supplies the general mathematical operation.

Valuation determines the applicable valuation methodology, economic assumptions and measurement interpretation.

Statistics shall not independently decide the fair value of an asset, business, liability or financial instrument.

### 32\. Market Data integration

Market Data shall remain authoritative for market observations and their provenance.

Statistics may calculate means, volatility estimates, correlations, trends, distributions and other derived quantities from supplied observations.

| Information                         | Authoritative owner                    |
| ----------------------------------- | -------------------------------------- |
| Observed market price               | Market Data                            |
| Exchange-rate observation           | Market Data                            |
| Market timestamp                    | Market Data using Calendar             |
| Observation provenance              | Market Data                            |
| Statistical volatility estimator    | Statistics                             |
| Financial return definition         | Financial Mathematics                  |
| Financial volatility interpretation | Applicable risk or valuation component |
| Market data publication             | Market Data infrastructure             |

Statistics shall not download market prices or operate market feeds.

### 33\. Risk integration and existing VaR correction

The verified `market_risk/src/var.rs` currently applies a fixed diversification multiplier of 0.85 and ignores supplied correlations.

That behaviour shall not be carried into the Statistics crate.

A general portfolio covariance calculation uses:

\\sigma_p^2=w^\\mathsf{T}\\Sigma w

Where represents the applicable exposure weights and is the covariance matrix.

### Illustrative covariance-based diversification

Asset A

20% volatility

50% weight

Asset B

30% volatility

50% weight

Correlation between assets

0.00

Calculated portfolio volatility

### 18.03%

Illustrative two-asset covariance model. Actual risk assessment requires validated exposures, observations, assumptions and an appropriate financial risk methodology.

Statistics shall provide covariance matrices, probability quantiles and mathematical tail expectations.

Risk shall retain ownership of financial Value at Risk, Expected Shortfall, stress scenarios, exposure definitions, regulatory requirements and risk classifications.

The existing risk calculation must be corrected by its owning component.

### 34\. Statistical anomaly detection

The foundation shall provide general mathematical anomaly detection.

Statistical anomalies shall not automatically be classified as fraud, accounting errors or security incidents.

The foundation shall return anomaly scores, applicable thresholds, statistical evidence and uncertainty.

Vimbai Intelligence, Security and relevant domain components shall interpret these results within their respective authority.

### 35\. Econometric mathematics

Statistics shall support general econometric methods, including panel regression, fixed and random effects, instrumental variables, cointegration, elasticity estimation and generalised method of moments.

This may support:

| Sector                      | Potential analysis              |
| --------------------------- | ------------------------------- |
| Government                  | Economic policy evaluation      |
| Enterprise                  | Demand estimation               |
| Agriculture                 | Production relationships        |
| International organisations | Cross-country economic analysis |
| Household                   | Expenditure relationships       |
| Financial institutions      | Economic sensitivity analysis   |

The crate shall not independently determine national economic policy or calculate official government statistics without approved methodologies and data.

### 36\. Economic indices

Statistics shall provide reusable index-number mathematics.

| Method        | General purpose                                |
| ------------- | ---------------------------------------------- |
| Laspeyres     | Base-period weighted index                     |
| Paasche       | Current-period weighted index                  |
| Fisher        | Geometric combination of Laspeyres and Paasche |
| Törnqvist     | Share-weighted index                           |
| Chained index | Link consecutive index periods                 |
| Rebasing      | Express an index relative to a new base        |

Official inflation indices, national accounts and economic statistics shall remain the responsibility of applicable domain components and authoritative data providers.

The crate shall calculate the mathematical index from supplied observations and weights.

### 37\. Inequality and population statistics

Statistics shall support general distributional measurements, including Lorenz curves, Gini coefficients, concentration indices, Theil indices, Atkinson indices and quantile ratios.

Illustrative distribution of a measurable resource across a population.

The crate shall not assume that all inequality measures are valid for negative observations or zero aggregate resources.

Applicable mathematical definitions and restrictions must be explicit.

### 38\. Survey statistics

The foundation shall support statistical survey design, weighted population estimates, nonresponse adjustment, stratification, calibration weights, design effects and sampling uncertainty.

This shall allow specialist components to support household surveys, economic censuses, agricultural surveys, enterprise surveys and institutional research.

Statistics shall not become a survey collection or census administration application.

### 39\. Spatial statistics

The crate shall support mathematical analysis of geographically related observations.

Potential methods include spatial autocorrelation, Moran's I, Geary's C, variograms, spatial regression and kriging.

Jurisdiction and approved geographical components shall provide location identities, coordinate references and applicable spatial relationships.

Statistics shall not become a geographical information system.

### 40\. Reliability and statistical quality control

Statistics shall support general reliability analysis and quality-control mathematics.

Applications may include equipment failure estimation, production defect rates, manufacturing process variability, service reliability and operational performance.

The crate shall provide statistical methods without assuming ownership of physical assets, maintenance schedules or operational infrastructure.

### 41\. Causal inference

The foundation may support causal inference methods where their assumptions are explicitly declared.

Potential methods include difference-in-differences, matching, propensity scores, instrumental variables and regression discontinuity.

A statistical relationship shall not automatically be interpreted as a causal relationship.

Causal conclusions require appropriate research design, assumptions and supporting evidence.

### 42\. Numerical optimisation

Statistics shall provide reusable numerical optimisation for statistical models.

Examples include maximum-likelihood estimation, regression parameter fitting, distribution fitting and constrained statistical estimation.

Optimisation results must preserve:

| Information           | Requirement            |
| --------------------- | ---------------------- |
| Objective function    | Explicitly identified  |
| Constraints           | Explicitly represented |
| Starting parameters   | Reproducible           |
| Iteration budget      | Configurable           |
| Convergence status    | Explicit               |
| Numerical tolerance   | Declared               |
| Final objective value | Recorded               |
| Diagnostics           | Accessible             |

A terminated optimisation is not necessarily a converged optimisation.

The crate shall not silently return the last iteration as a verified optimum.

### 43\. Linear algebra architecture

General statistical methods require vector and matrix operations.

The foundation shall support approved implementations of matrix multiplication, matrix decomposition, linear equation solving, eigenvalue calculation and numerical conditioning.

However, the final architecture must determine whether these general mathematical operations should reside within Statistics or an already approved lower-level numerical component.

They must not be independently reimplemented in Statistics, Actuarial, Valuation and Financial Mathematics.

Large matrix computations shall support sparse representations where mathematically appropriate.

### 44\. Streaming statistical architecture

Statistics shall support continuous analysis without loading an entire dataset into memory.

Incoming observations

Transactions, measurements or economic observations

Count

Mean

Variance

Covariance

Quantiles

Anomalies

Incrementally updated statistical results

Without recomputing the complete historical dataset for every observation

Streaming algorithms shall include online mean, online variance, incremental covariance, rolling statistics, mergeable accumulators and streaming quantile estimates.

The existing runtime and storage infrastructure shall deliver observations and persist approved accumulator snapshots.

Statistics shall not implement another event streaming platform.

### 45\. Continuous accounting and analytics

Vimbai users shall be able to inspect statistical information for any supported minute, hour, day, month or year without waiting for accounting periods to close.

Statistics may consume authorised financial projections or economic observations as soon as they become available.

However, the following must remain distinct:

| Information                  | Meaning                             |
| ---------------------------- | ----------------------------------- |
| Recorded transaction         | Authoritative financial record      |
| Current financial balance    | Accounting or ledger-derived result |
| Statistical average          | Mathematical analysis               |
| Forecast balance             | Estimated future outcome            |
| Statistical anomaly          | Potential unusual observation       |
| Reconciled financial balance | Verified accounting result          |

Statistics shall not modify authoritative balances.

Statistical projections shall never replace actual financial statements.

### 46\. Distributed statistical computation

Partition A

Local observations

Partition B

Local observations

Partition C

Local observations

Partial A

Partial B

Partial C

Validated deterministic merge

Combined statistical result

Where a statistical method supports mathematically valid merging, workers may independently calculate partial statistics.

The merge contract shall preserve partition identity, method version, dataset version, numerical precision, observation counts and duplicate partition detection.

Not every statistical algorithm supports exact merging.

Unsupported distributed execution must be explicitly identified rather than approximated without disclosure.

The crate shall provide mathematical partition and merge semantics, not a distributed task scheduler.

### 47\. Approximate statistics

Very large datasets may require approximate statistical methods.

| Method             | Purpose                                  |
| ------------------ | ---------------------------------------- |
| Quantile sketch    | Approximate percentiles                  |
| KLL sketch         | Approximate rank and quantile estimation |
| T-digest           | Approximate distribution quantiles       |
| HyperLogLog        | Approximate distinct counts              |
| Count-min sketch   | Approximate item frequencies             |
| Reservoir sampling | Bounded-memory representative samples    |

Approximate results shall always identify their approximation method and applicable accuracy characteristics.

Approximate counts shall never be used as authoritative transaction counts where exact counts are required.

### 48\. Scalability architecture

Offline mobile

Small datasets and incremental calculations

Desktop

Larger datasets and statistical models

Self-hosted server

Parallel calculations and simulations

Enterprise

Large institutional datasets

Government

National statistical analysis

Distributed infrastructure

Billions of observations across authorised partitions

The architecture shall support dynamic execution profiles rather than fixed assumptions about hardware.

There shall be no arbitrary hardcoded business limits on dataset sizes, observations, variables, model parameters, simulation paths, statistical groups or distributed partitions.

Physical memory, numerical representation and computational limits must nevertheless be enforced.

### 49\. Resource management

The foundation shall accept resource budgets from approved execution infrastructure.

| Resource                | Required control                |
| ----------------------- | ------------------------------- |
| Memory                  | Configurable allocation budget  |
| CPU                     | Approved execution profile      |
| Parallel workers        | Runtime-supplied capacity       |
| Simulation paths        | Configurable work budget        |
| Optimisation iterations | Configurable convergence budget |
| Numerical precision     | Requested accuracy contract     |
| Temporary storage       | Existing storage infrastructure |
| Execution duration      | Runtime cancellation            |
| Checkpointing           | Explicit resumable state        |

Resource exhaustion shall produce a controlled error or explicitly incomplete result.

It shall not crash unrelated Vimbai components.

### 50\. Determinism and reproducibility

Statistics shall support declared reproducibility modes.

| Mode                            | Requirement                                             |
| ------------------------------- | ------------------------------------------------------- |
| Strict reproducibility          | Approved algorithms and fixed execution ordering        |
| Tolerance-based reproducibility | Results agree within declared numerical tolerances      |
| Performance-oriented            | Optimised execution with documented numerical variation |
| Seeded simulation               | Reproducible random streams                             |
| Historical reproduction         | Original methods, parameters and dataset versions       |

Bitwise-identical results across every hardware architecture cannot be assumed for arbitrary floating-point calculations.

Strict reproducibility requires specifically approved algorithms, floating-point behaviour and reduction ordering.

The crate shall disclose which guarantee applies to each method.

### 51\. Statistical result evidence

```text
StatisticalResultEvidence
├── Method identifier
├── Method version
├── Dataset reference
├── Dataset version
├── Observation count
├── Excluded observation count
├── Missing observation count
├── Transformation references
├── Parameter values
├── Mathematical assumptions
├── Numerical precision
├── Convergence status
├── Random algorithm reference
├── Random seed reference
├── Partition references
├── Approximation information
├── Uncertainty information
└── Calculation integrity reference
```

The evidence shall allow an authorised independent verifier to reproduce the result where the required data and algorithms remain available.

Statistics shall not maintain another ledger hash chain.

### 52\. Historical architecture

The foundation shall support historical statistical reconstruction using the observations and methodologies applicable to the requested historical context.

It must distinguish:

* Statistics calculated using information known at the original time.

* Statistics recalculated using subsequently corrected observations.

* Statistics recalculated using newer mathematical methods.

* Forecasts generated at a historical forecast origin.

* Actual outcomes subsequently observed.

New statistical calculations shall not overwrite original calculation evidence.

### 53\. Security architecture

All crate-owned Rust shall enforce:

```rust
#![forbid(unsafe_code)]
```

| Threat                         | Required protection                   |
| ------------------------------ | ------------------------------------- |
| Malformed numerical input      | Strict validation                     |
| Invalid probability parameters | Validated constructors                |
| Numerical overflow             | Checked arithmetic                    |
| Resource exhaustion            | Configurable computation budgets      |
| Malicious matrix dimensions    | Allocation and dimension validation   |
| Infinite computation           | Cancellation and convergence controls |
| Dataset manipulation           | Existing integrity infrastructure     |
| Fabricated statistical result  | Calculation evidence                  |
| Random stream reuse            | Explicit stream partitioning          |
| Unauthorised dataset access    | Existing authorisation infrastructure |
| Sensitive data disclosure      | Approved privacy controls             |
| Malicious custom methods       | Restricted extension mechanisms       |

Statistics shall not implement RBAC, ABAC, authentication, encryption, key management or zero-trust enforcement.

Dependencies must undergo security and Safe Rust compatibility review.

### 54\. Privacy-preserving statistics

Statistical results may disclose sensitive information even when individual observations are not directly displayed.

The crate shall support applicable mathematical disclosure-risk measurements, aggregation sensitivity, suppression information and approved differential privacy mechanisms.

Privacy budget enforcement shall remain with the responsible security and privacy infrastructure.

Production differential privacy mechanisms must use approved secure randomness where required, not ordinary reproducible simulation randomness.

No statistical aggregation shall automatically be assumed anonymous.

### 55\. Offline-first architecture

| Capability                    | Offline availability                       |
| ----------------------------- | ------------------------------------------ |
| Descriptive statistics        | Yes                                        |
| Probability distributions     | Yes                                        |
| Regression                    | Yes                                        |
| Statistical inference         | Yes                                        |
| Sampling                      | Yes                                        |
| Forecasting                   | Yes                                        |
| Monte Carlo simulation        | Yes                                        |
| General survival analysis     | Yes                                        |
| Statistical anomaly detection | Yes                                        |
| Local streaming calculations  | Yes                                        |
| Historical model reproduction | Yes, with required inputs                  |
| Distributed computation       | Dependent on available participating nodes |

All core statistical mathematics shall operate without mandatory external APIs.

The same approved mathematical methods shall be available to offline, self-hosted and distributed Vimbai deployments.

### 56\. Statistical method registry

```text
StatisticalMethodRegistry
├── Method identifiers
├── Method versions
├── Mathematical definitions
├── Required input types
├── Parameter definitions
├── Applicable assumptions
├── Supported execution modes
├── Numerical accuracy contracts
├── Supported resource profiles
├── Approximation characteristics
├── Verification evidence
└── Compatibility information
```

The registry shall describe installed and approved mathematical capabilities.

Registering a new method definition shall not automatically mean that an executable implementation exists.

Unsupported methods must remain explicitly unsupported.

Custom statistical formulas shall use approved restricted expression mechanisms rather than unrestricted executable code.

### 57\. Standards and interoperability

Potential reference frameworks include:

| Framework                           | Application                                |
| ----------------------------------- | ------------------------------------------ |
| ISO 3534                            | Statistical terminology                    |
| ISO 5725                            | Accuracy, trueness and precision           |
| ISO 2859                            | Sampling procedures for inspection         |
| ISO 3951                            | Sampling procedures by variables           |
| ISO 16269                           | Statistical interpretation of data         |
| SDMX                                | Statistical data and metadata exchange     |
| DDI                                 | Statistical dataset documentation          |
| W3C PROV                            | Calculation and dataset provenance         |
| IEEE 754                            | Floating-point representation              |
| NIST statistical reference datasets | Numerical verification                     |
| SNA                                 | National accounts statistical context      |
| GFS                                 | Government finance statistical context     |
| SEEA                                | Environmental-economic statistical context |

Standards shall remain authoritative for standards metadata and versions.

Statistics shall implement approved mathematical methods, not duplicate the Standards registry.

Official statistical frameworks such as SNA and GFS require specialist economic classification and compilation rules beyond general statistical mathematics.

### 58\. Vimbai Intelligence integration

Statistics shall significantly strengthen Vimbai's ability to provide deterministic intelligence without requiring artificial intelligence.

| Intelligence capability           | Statistical foundation             |
| --------------------------------- | ---------------------------------- |
| Unusual expenditure detection     | Anomaly analysis                   |
| Spending trend identification     | Time-series analysis               |
| Cash-flow forecasting             | Forecasting                        |
| Seasonal revenue analysis         | Seasonal decomposition             |
| Supplier performance comparison   | Descriptive statistics             |
| Financial uncertainty explanation | Uncertainty quantification         |
| Potential duplicate patterns      | Statistical diagnostics            |
| Budget deviation analysis         | Distribution and residual analysis |
| Customer behaviour analysis       | Regression and clustering          |
| Inventory demand estimation       | Forecasting                        |
| Equipment failure estimation      | Reliability analysis               |
| Economic pattern detection        | Multivariate statistics            |
| Model reliability assessment      | Model evaluation                   |

Statistics supplies the mathematical evidence.

Intelligence shall remain responsible for contextual interpretation, explanations, recommendations and user-facing insights.

### 59\. Multimodal and OCR+ integration

Multimodal and OCR+ may supply extracted observations and confidence information from documents, images, spreadsheets and other sources.

Statistics may support mathematical analysis of extraction accuracy, error distributions, confidence calibration, missing data and observation consistency.

The crate shall not perform OCR, image recognition, audio processing or multimodal extraction.

An OCR confidence score shall not automatically be treated as a calibrated probability of correctness.

### 60\. Universal Book integration

| Vimbai Book                 | Statistical applications                       |
| --------------------------- | ---------------------------------------------- |
| Personal                    | Expenditure patterns and income forecasts      |
| Household                   | Shared expenditure analysis                    |
| Community                   | Contributions and participation statistics     |
| Sole Trader                 | Sales and demand forecasts                     |
| Company                     | Enterprise performance analysis                |
| Agriculture                 | Production and yield analysis                  |
| Manufacturing               | Statistical quality control                    |
| Investment                  | Return and covariance analysis                 |
| Insurance                   | General statistical inputs to actuarial models |
| Pensions                    | General statistical inputs to pension models   |
| Government                  | Population and economic statistics             |
| Nonprofit                   | Programme outcome analysis                     |
| International organisations | Cross-country statistical analysis             |
| Future Books                | Reusable statistical methods                   |

Adding another Book shall not require rewriting Statistics.

Monetisation and subscription restrictions shall remain outside the mathematical crate. The previously defined restriction on free Personal financial analysis must be enforced through existing product and entitlement mechanisms, not by embedding commercial policy into statistical algorithms.

### 61\. Ledger Core non-duplication

The verified Ledger Core interface currently exposes analytics, double-entry validation, hash-chain functionality and reversal validation.

Statistics shall not absorb authoritative ledger responsibilities.

| Capability                     | Statistics ownership |
| ------------------------------ | -------------------- |
| General statistical mean       | Yes                  |
| General statistical variance   | Yes                  |
| General forecasting            | Yes                  |
| General probability            | Yes                  |
| General covariance             | Yes                  |
| Statistical sampling           | Yes                  |
| Journal entry creation         | No                   |
| Double-entry validation        | No                   |
| Financial balance authority    | No                   |
| Account reconciliation         | No                   |
| Journal reversal               | No                   |
| Ledger immutability            | No                   |
| Ledger hash chain              | No                   |
| Financial transaction ordering | No                   |
| Ledger recovery                | No                   |
| Transaction durability         | No                   |

The existing `ledger-core/src/analytics.rs` shall be audited further.

General reusable statistical operations may migrate to Statistics. Accounting-specific analyses shall remain with their appropriate accounting or domain owners.

The trusted ledger kernel must not become dependent on statistical forecasting or simulation to validate financial transactions.

### 62\. Existing implementation migration

### 62.1 Normal distribution

Existing path:

```text
rust/crates/common/src/normal.rs
```

Required work:

* Extract general probability mathematics.

* Introduce numerically stable tail calculations.

* Add direct survival and logarithmic probability functions.

* Preserve existing compatible public interfaces.

* Move financial pricing functions to their approved specialist owner.

* Remove unrelated payload responsibilities from the mathematical module.

### 62.2 Numerical helpers

Existing paths:

```text
rust/crates/common/src/numbers.rs
rust/crates/common/src/lib.rs
```

General statistical numerical helpers may migrate following a complete consumer audit.

Monetary rounding must remain governed by authoritative Money and currency precision requirements.

Legacy two-decimal helpers must not become universal statistical or monetary rules.

### 62.3 Market risk

Existing path:

```text
rust/crates/calculations/market_risk/src/var.rs
```

Required work includes replacing the fixed diversification multiplier, consuming validated covariance information, respecting caller-selected confidence levels and removing hardcoded risk classifications from general mathematical calculations.

### 62.4 Forecasting

Existing paths:

```text
rust/crates/calculations/budgeting/src/forecasting.rs
rust/crates/domains/budgeting/src/rolling_forecast.rs
rust/crates/calculations/treasury_fx/src/cash_forecast.rs
```

General forecasting algorithms shall migrate to or consume Statistics after complete source inspection.

Budgeting and Treasury shall retain financial planning and operational responsibilities.

### 62.5 Audit sampling

Existing path:

```text
rust/crates/domains/audit/src/sampling.rs
```

Reusable sampling algorithms shall consume Statistics.

Audit-specific materiality, sampling objectives, evidence requirements and conclusions shall remain within Audit.

### 62.6 Analytics and benchmarking

Existing paths:

```text
rust/crates/domains/analytics/src/benchmarking.rs
rust/crates/domains/treasury/src/treasury_analytics.rs
rust/crates/kernel/ledger-core/src/analytics.rs
```

General mathematical calculations shall consume shared statistical methods.

Business benchmarking, treasury interpretation and accounting analysis shall remain with their authoritative owners.

### 63\. Error architecture

```text
StatisticsError
├── InvalidObservation
├── MissingObservation
├── NonFiniteInput
├── InsufficientObservations
├── InvalidWeight
├── InvalidProbability
├── InvalidDistributionParameter
├── InvalidDistributionSupport
├── UndefinedStatistic
├── UndefinedMoment
├── DivisionByZero
├── NumericOverflow
├── NumericUnderflow
├── PrecisionRequirementNotMet
├── NumericalInstability
├── InvalidMatrixDimensions
├── SingularMatrix
├── InvalidCovarianceMatrix
├── InvalidCorrelationMatrix
├── InvalidSamplingFrame
├── InvalidSampleSize
├── InvalidHypothesis
├── InvalidConfidenceLevel
├── InvalidRegressionModel
├── InvalidTimeSeries
├── InvalidForecastHorizon
├── InvalidModelAssumption
├── InvalidSimulationConfiguration
├── InvalidRandomStream
├── InvalidSurvivalObservation
├── InvalidOptimisationConstraint
├── NonConvergence
├── UnsupportedMethod
├── UnsupportedExecutionMode
├── IncompatiblePartialStatistics
├── DuplicatePartition
├── ApproximationRequirementNotMet
├── MissingReproducibilityEvidence
├── PrivacyRequirementNotMet
├── ResourceBudgetExceeded
├── CalculationCancelled
└── CompatibilityFailure
```

Errors shall be typed, machine-readable, localisable and independently testable.

Mathematically undefined results must not silently become zero.

### 64\. Mandatory mathematical invariants

| Invariant              | Requirement                                     |
| ---------------------- | ----------------------------------------------- |
| Probability integrity  | Valid probability range                         |
| Distribution integrity | Correct support and normalisation               |
| CDF integrity          | Monotonic cumulative probability                |
| Variance integrity     | Nonnegative variance within numerical tolerance |
| Covariance integrity   | Applicable symmetry and matrix validity         |
| Correlation integrity  | Valid coefficient range                         |
| Sampling integrity     | Correct inclusion probabilities                 |
| Observation integrity  | Missing is not zero                             |
| Quantile integrity     | Declared quantile convention                    |
| Inference integrity    | Explicit statistical assumptions                |
| Forecast integrity     | Predictions are not observations                |
| Simulation integrity   | Reproducible random configuration               |
| Convergence integrity  | Nonconvergence remains explicit                 |
| Numerical integrity    | Declared precision and error characteristics    |
| Historical integrity   | Reproducible method and dataset versions        |
| Financial integrity    | Statistical results cannot mutate the ledger    |
| Resource integrity     | Controlled computation budgets                  |
| Privacy integrity      | Authorised data and disclosure boundaries       |

### 65\. Mandatory regression tests

| Test                                             | Expected result                                          |
| ------------------------------------------------ | -------------------------------------------------------- |
| Empty dataset                                    | Explicit insufficient-data result                        |
| Single-observation sample variance               | Undefined statistic                                      |
| Missing observation                              | Not substituted with zero                                |
| Constant-series correlation                      | Undefined correlation                                    |
| Negative variance parameter                      | Validation failure                                       |
| Invalid probability                              | Validation failure                                       |
| Extreme normal distribution tail                 | Numerically appropriate result                           |
| Undefined Cauchy mean                            | Explicit undefined moment                                |
| Singular regression matrix                       | Explicit diagnostic or approved solver behaviour         |
| Invalid covariance matrix                        | Rejected or explicitly repaired under an approved policy |
| Forecast data leakage                            | Detected                                                 |
| Simulation with identical approved configuration | Reproducible under declared mode                         |
| Distributed duplicate partition                  | Rejected                                                 |
| Incompatible accumulator versions                | Rejected                                                 |
| Nonconverged optimisation                        | Explicit nonconvergence                                  |
| Approximate quantile                             | Approximation disclosed                                  |
| Invalid sampling weight                          | Rejected                                                 |
| Negative simulation path count                   | Rejected                                                 |
| Resource exhaustion                              | Controlled failure                                       |
| Cancelled computation                            | Explicit cancellation                                    |
| Mixed-currency observations                      | No unapproved aggregation                                |
| Missing ledger analytics field                   | No fabricated zero                                       |
| VaR confidence level                             | Respected by the owning risk calculation                 |
| Portfolio correlation                            | Respected by the owning risk calculation                 |
| Statistical result                               | Cannot directly modify ledger records                    |

### 66\. Independent verification architecture

The foundation shall require multiple forms of mathematical verification.

| Verification method                   | Purpose                                     |
| ------------------------------------- | ------------------------------------------- |
| Analytical test cases                 | Compare with known mathematical solutions   |
| Reference datasets                    | Compare with independently verified results |
| High-precision reference calculations | Verify numerical accuracy                   |
| Property testing                      | Verify mathematical invariants              |
| Metamorphic testing                   | Verify expected transformations             |
| Differential testing                  | Compare independent implementations         |
| Fuzz testing                          | Detect malformed-input failures             |
| Numerical stress testing              | Detect instability and overflow             |
| Concurrency testing                   | Verify parallel correctness                 |
| Distributed testing                   | Verify partition and merge semantics        |
| Reproducibility testing               | Verify declared execution guarantees        |
| Integration testing                   | Verify specialist consumer behaviour        |
| Performance testing                   | Verify resource and scalability targets     |

Reference results should be obtained from approved mathematical publications, independently verified implementations and authoritative statistical test datasets.

### 67\. Implementation sequence

| Phase | Required work                                  |
| ----- | ---------------------------------------------- |
| ST01  | Complete repository governance audit           |
| ST02  | Complete existing statistical source inventory |
| ST03  | Complete consumer dependency audit             |
| ST04  | Reconcile Actuarial design                     |
| ST05  | Reconcile Financial Mathematics and Valuation  |
| ST06  | Approve numerical ownership boundaries         |
| ST07  | Approve canonical statistical contracts        |
| ST08  | Implement validated numerical representations  |
| ST09  | Implement observation and dataset contracts    |
| ST10  | Implement data quality diagnostics             |
| ST11  | Implement descriptive statistics               |
| ST12  | Implement combinatorics                        |
| ST13  | Implement special functions                    |
| ST14  | Implement probability mathematics              |
| ST15  | Implement discrete distributions               |
| ST16  | Implement continuous distributions             |
| ST17  | Implement multivariate distributions           |
| ST18  | Implement composite distributions              |
| ST19  | Migrate existing normal distribution           |
| ST20  | Implement covariance and dependence            |
| ST21  | Implement statistical randomness               |
| ST22  | Implement sampling                             |
| ST23  | Implement general numerical solvers            |
| ST24  | Implement linear algebra contracts             |
| ST25  | Implement optimisation                         |
| ST26  | Implement statistical estimation               |
| ST27  | Implement inferential statistics               |
| ST28  | Implement resampling                           |
| ST29  | Implement regression                           |
| ST30  | Implement time-series analysis                 |
| ST31  | Implement forecasting                          |
| ST32  | Implement multivariate statistics              |
| ST33  | Implement Bayesian statistics                  |
| ST34  | Implement stochastic processes                 |
| ST35  | Implement simulation                           |
| ST36  | Implement general survival analysis            |
| ST37  | Implement extreme-value analysis               |
| ST38  | Implement uncertainty quantification           |
| ST39  | Implement robust statistics                    |
| ST40  | Implement anomaly detection                    |
| ST41  | Implement experimental design                  |
| ST42  | Implement causal inference                     |
| ST43  | Implement econometric mathematics              |
| ST44  | Implement index numbers                        |
| ST45  | Implement inequality mathematics               |
| ST46  | Implement survey statistics                    |
| ST47  | Implement spatial statistics                   |
| ST48  | Implement information theory                   |
| ST49  | Implement reliability mathematics              |
| ST50  | Implement statistical quality control          |
| ST51  | Implement model evaluation                     |
| ST52  | Implement streaming statistics                 |
| ST53  | Implement approximate statistics               |
| ST54  | Implement distributed merge contracts          |
| ST55  | Implement resource management contracts        |
| ST56  | Implement statistical method registry          |
| ST57  | Implement provenance and reproducibility       |
| ST58  | Implement privacy-related mathematics          |
| ST59  | Implement interoperability                     |
| ST60  | Implement legacy compatibility                 |
| ST61  | Integrate Actuarial                            |
| ST62  | Integrate Financial Mathematics                |
| ST63  | Integrate Valuation                            |
| ST64  | Integrate Market Data                          |
| ST65  | Integrate Risk                                 |
| ST66  | Integrate Audit and Budgeting                  |
| ST67  | Integrate Intelligence                         |
| ST68  | Verify Accounting and Ledger Core isolation    |
| ST69  | Complete mathematical reference verification   |
| ST70  | Complete numerical stability verification      |
| ST71  | Complete security and privacy verification     |
| ST72  | Complete offline and distributed verification  |
| ST73  | Complete scalability verification              |
| ST74  | Complete migration reconciliation              |
| ST75  | Complete independent acceptance assessment     |

Implementation shall proceed dependency-first.

No placeholder statistical method, fabricated result, hardcoded business assumption or incomplete numerical algorithm shall be presented as production-ready.

### 68\. Acceptance targets

| Metric                                          | Target |
| ----------------------------------------------- | ------ |
| Approved statistical method coverage            | 100%   |
| Applicable mathematical reference tests passing | 100%   |
| Applicable numerical accuracy requirements met  | 100%   |
| Declared reproducibility requirements met       | 100%   |
| Applicable migration reconciliation             | 100%   |
| Declared offline functionality                  | 100%   |
| Applicable provenance coverage                  | 100%   |
| Silent missing-value substitutions              | 0      |
| Fabricated statistical results                  | 0      |
| Undisclosed approximations                      | 0      |
| Undisclosed nonconvergence                      | 0      |
| Duplicate probability engines                   | 0      |
| Duplicate actuarial engines                     | 0      |
| Duplicate financial mathematics engines         | 0      |
| Duplicate valuation engines                     | 0      |
| Duplicate accounting engines                    | 0      |
| Duplicate ledger implementations                | 0      |
| Unsafe crate-owned Rust                         | 0      |
| Arbitrary hardcoded business limits             | 0      |
| Mandatory external calculation services         | 0      |

These are future acceptance requirements, not achieved implementation results.

### 69\. Individual file design requirements

Every proposed source file shall receive its own comprehensive design specification.

| Required section        | Content                             |
| ----------------------- | ----------------------------------- |
| PURPOSE                 | Reason for existence                |
| STATUS                  | Current readiness                   |
| SCOPE                   | Owned mathematical responsibilities |
| NON_SCOPE               | Explicit exclusions                 |
| PUBLIC_CONTRACTS        | Types and interfaces                |
| DEPENDENCIES            | Approved dependencies               |
| MATHEMATICAL_DEFINITION | Formal mathematical meaning         |
| FORMULAS                | Applicable mathematical equations   |
| ASSUMPTIONS             | Required statistical assumptions    |
| ALGORITHM               | Approved computation method         |
| INPUT_DOMAIN            | Valid mathematical inputs           |
| OUTPUT_DOMAIN           | Valid result semantics              |
| EDGE_CASES              | Boundary and exceptional conditions |
| INVARIANTS              | Mandatory guarantees                |
| NUMERICAL_PRECISION     | Accuracy requirements               |
| NUMERICAL_STABILITY     | Stability requirements              |
| CONVERGENCE             | Applicable stopping criteria        |
| COMPLEXITY              | Time and memory complexity          |
| ERROR_SEMANTICS         | Explicit failure conditions         |
| SECURITY                | Trust boundaries                    |
| PRIVACY                 | Statistical disclosure requirements |
| CONCURRENCY             | Parallel execution contracts        |
| RESOURCE_MANAGEMENT     | Computation budgets                 |
| DETERMINISM             | Reproducibility guarantees          |
| PROVENANCE              | Calculation evidence                |
| COMPATIBILITY           | Existing consumer requirements      |
| VERIFICATION            | Required mathematical tests         |
| ACCEPTANCE_CRITERIA     | Completion requirements             |
| FREEZE_CRITERIA         | Stable contract requirements        |

### 70\. D4 design readiness checklist

### Statistics design acceptance

0/35

### 0%

Complete repository governance audit

Complete existing statistical source audit

Complete consumer dependency audit

Approve numerical responsibility boundaries

Approve acyclic dependency graph

Reconcile Actuarial design

Reconcile Financial Mathematics design

Reconcile Valuation design

Canonical statistical contracts

Numerical precision contracts

Observation and dataset semantics

Descriptive statistics specifications

Probability specifications

Distribution specifications

Sampling specifications

Inference specifications

Regression specifications

Time-series specifications

Forecasting specifications

Bayesian specifications

Stochastic process specifications

Simulation specifications

Survival analysis specifications

Numerical optimisation specifications

Streaming contracts

Distributed merge contracts

Approximation contracts

Resource management contracts

Reproducibility contracts

Privacy and security contracts

Existing implementation migration

Accounting and Ledger Core isolation

Individual file specifications

Independent mathematical verification

Independent D4 acceptance

Future acceptance checklist. Selecting an item does not independently verify its completion.

### 71\. Final expanded common foundation structure

With Statistics included, the original fifteen-crate common foundation expansion becomes:

```text
rust/crates/common/
│
├── Cargo.toml
│
├── currency/
├── financial_instruments/
├── units/
├── commodities/
├── jurisdiction/
├── calendar/
├── classification/
├── standards/
├── market_data/
├── valuation/
├── financial_math/
├── actuarial/
├── economic_events/
├── contracts/
│
├── statistics/
│   ├── Cargo.toml
│   ├── README.md
│   ├── STATISTICS-DESIGN.md
│   ├── CHANGELOG.md
│   ├── src/
│   ├── data/
│   ├── docs/
│   ├── tests/
│   └── benches/
│
├── src/
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── lib.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
│
└── tests/
    └── secret.rs
```

Existing common source files shall remain preserved until their respective migrations are independently approved.

### 72\. Completion of the fifteen common foundation designs

Original common foundation architectural design coverage

### 15 of 15 — 100%

1. Currency

In repository

2. Financial Instruments

In repository

3. Units

In repository

4. Commodities

In repository

5. Jurisdiction

In repository

6. Calendar

In repository

7. Classification

In repository

8. Standards

In repository

9. Market Data

In repository

10. Valuation

In repository

11. Financial Mathematics

In repository

12. Actuarial

In repository

13. Economic Events

In repository

14. Contracts

In repository

15. Statistics

Design drafted

Fourteen design documents are verified in the repository. Statistics is drafted in this response. Architectural design coverage does not establish D4 readiness or implementation completion.

### 73\. Universal common foundation responsibilities

| Crate                 | Fundamental question answered                                 |
| --------------------- | ------------------------------------------------------------- |
| Currency              | What monetary denomination exists?                            |
| Financial Instruments | What financial instrument exists?                             |
| Units                 | How is something measured?                                    |
| Commodities           | What commodity exists?                                        |
| Jurisdiction          | Which jurisdiction is relevant?                               |
| Calendar              | When does something happen?                                   |
| Classification        | How is something classified?                                  |
| Standards             | Which authoritative requirements apply?                       |
| Market Data           | What market conditions were observed?                         |
| Valuation             | What is something worth?                                      |
| Financial Mathematics | How are financial quantities calculated?                      |
| Actuarial             | What are the actuarial consequences of uncertain occurrences? |
| Economic Events       | What actually happened economically?                          |
| Contracts             | What has been agreed?                                         |
| Statistics            | What mathematical relationships and uncertainties exist?      |

Together, these foundations shall supply reusable economic and mathematical capabilities without duplicating Accounting, Ledger Core or specialist domains.

### 74\. Repository verification and outstanding work

| Verification item                                  | Status                |
| -------------------------------------------------- | --------------------- |
| Actual repository accessed                         | Verified              |
| Commit pinned                                      | Verified              |
| Common directory listing                           | Complete              |
| Recursive Rust crate listing                       | 725 entries inspected |
| Fourteen preceding designs                         | Verified present      |
| Statistics directory                               | Not present           |
| Existing numbers.rs                                | Fully inspected       |
| Existing common lib.rs                             | Fully inspected       |
| Existing normal.rs                                 | Partially inspected   |
| Existing VaR implementation                        | Fully inspected       |
| Existing options implementation                    | Partially inspected   |
| Existing Ledger Core public interface              | Fully inspected       |
| Existing Ledger Core analytics                     | Partially inspected   |
| Actuarial design                                   | Partially inspected   |
| Financial Mathematics design                       | Partially inspected   |
| Valuation design                                   | Partially inspected   |
| Complete forecasting and audit sampling inspection | Outstanding           |
| Complete AGENTS.md inspection                      | Outstanding           |
| Complete workspace dependency audit                | Outstanding           |
| Individual file specifications                     | Outstanding           |
| Independent mathematical verification              | Outstanding           |
| D4 acceptance                                      | Outstanding           |
| Repository modifications                           | None                  |

A subsequent bulk repository read encountered the Repository Manager's output-budget restriction. Consequently, I have not claimed complete inspection of the forecasting, audit sampling, benchmarking, governance or workspace files.

The proposed package name, mathematical decomposition, directory structure, numerical interfaces and method catalogue are architectural decisions introduced in this design. They require final reconciliation with the complete existing designs and source consumers before implementation.

### 75\. Ultimate objective

The `vimbai_statistics` crate shall provide Vimbai with a universal statistical and quantitative mathematical foundation capable of operating across every supported economic sector, organisation, jurisdiction and deployment environment.

Anything that can be statistically observed, measured, sampled, estimated, compared, modelled, projected or analysed should be supported through an appropriate approved mathematical method.

It shall enable Vimbai to become mathematically sophisticated without requiring AI for its fundamental intelligence.

It shall support an individual analysing household expenditure on an offline mobile device and international institutions analysing billions of economic observations through the same authoritative mathematical foundation.

One statistical engine. One authoritative implementation per mathematical operation. Universal quantitative analysis. Explicit uncertainty. Reproducible results. Safe Rust. Offline-first operation. No duplicated Actuarial. No duplicated Financial Mathematics. No duplicated Accounting. No duplicated Ledger Core.


## Implementation upgrade

Keep the existing Common standard-normal entry points and their backend/edition visible to legacy consumers; Statistics contracts may qualify a separate business-statistics result only after unit, support, tolerance and exact input provenance checks. The presence of mapped companion paths or a passing Common baseline fixture cannot establish proposed Statistics acceptance.

## Proposed acceptance (NotRun)

Use the pinned existing Common checks for CDF at zero and saturation, PDF reference height and put-call parity as compatibility observations only. Separately evaluate proposed D146-H with an unsupported or mismatched domain/unit in the new interface; it must not silently fall back to a qualified Common value. Proposed Statistics behavior remains NotRun.

---

## Reconciled requirements

This design has a second half: [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md). Read both before implementing. This file governs scope, file paths and module layout; the second half adds requirements, interfaces and acceptance cases. A binding ADR outranks both. Where the two halves disagree and no ADR settles it, record the conflict and stop.


---

## How the two halves fit together

Compared on 2026-12-26. This section settles where this design and [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md) differ. Read it
first: where it speaks, it governs both. The rules shared by all sixteen specialists are in
[COMMON-DESIGN.md](../COMMON-DESIGN.md), under "Rules for the sixteen specialists".

### Where each requirement goes

This design's file layout stands. The other half names some files that are not in it. Each such requirement (FC) goes to the files on the
right, under `src/`, and is not a file to create. The first file listed holds the function; the others hold the types and checks it uses.

| Requirement | Named in the other half as | Belongs to |
| --- | --- | --- |
| FC-327 | `aggregation/scenarios.rs` | `forecasting/scenario_forecast.rs`, `observations/observation_weight.rs`, `descriptive/central_tendency/weighted_mean.rs` |
| FC-329 | `descriptive/moments.rs` | `descriptive/moments/` |
| FC-330 | `distributions/continuous.rs` | `distributions/continuous/`, `distributions/log_probability.rs` |
| FC-331 | `distributions/discrete.rs` | `distributions/discrete/` |
| FC-334 | `estimation/regression.rs` | `regression/design_matrix.rs`, `regression/coefficient.rs`, `regression/diagnostics/` |
| FC-336 | `forecasting/time_series.rs` | `forecasting/forecast_request.rs`, `forecasting/forecast_origin.rs`, `forecasting/forecast_result.rs` |
| FC-339 | `probability/weights.rs` | `probability/probability_bounds.rs`, `observations/observation_weight.rs`, `numeric/probability_value.rs` |
| FC-341 | `ranking/quantiles.rs` | `descriptive/order_statistics/quantile.rs`, `descriptive/order_statistics/quantile_method.rs`, `descriptive/order_statistics/rank.rs` |
| FC-343 | `sampling/reproducibility.rs` | `randomness/random_stream.rs`, `randomness/stream_partition.rs`, `randomness/seed.rs`, `randomness/random_algorithm.rs` |
| FC-344 | `uncertainty/intervals.rs` | `inference/confidence_interval.rs`, `inference/prediction_interval.rs`, `uncertainty/uncertainty_propagation.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Floating point | Section 9 of this design allows it and section 8 shows `f64` in the distribution interface. The owner's rule of 2026-12-09 forbids both. Inputs are decimals, and results are values with proven bounds, computed through Common's `numeric/approximation`. This will be slower than floating point, so measure it before moving heavy simulations |
| `normal.rs` in Common | It uses floating point and stays until its users have moved. The Black-Scholes functions in it belong to Valuation, not here |
| Files that exist only because floats lose digits | `numeric/compensated_sum.rs` and `pairwise_sum.rs` call Common's exact sum |
| Matrices and optimisation | `linear_algebra/`, `optimisation/` and `numerical_analysis/` here own them for all of Vimbai. The fifteen Common files proposed for the same work are not needed |
| Random numbers | Repeatable streams for simulation. Never for passwords, keys or identifiers |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `inference/prediction_interval.rs` | `forecasting/prediction_interval.rs` |
| `sampling/importance_sampling.rs` | `simulation/variance_reduction/importance_sampling.rs` |
| `regression/hierarchical/random_effects.rs` | `econometrics/random_effects.rs` |
| `observations/missing_observation.rs` | `diagnostics/missing_observation.rs` |

### Still open

- Decimal speed for large simulations is unmeasured.

No test named in this design has been run.

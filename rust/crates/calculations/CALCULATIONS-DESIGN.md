## Revision 8 — controlling design-to-design reconciliation
Common Financial Mathematics sections 6–43 reserve reusable financial arithmetic, canonical precision/rate contracts, solver architecture and reproducibility. No independent equivalent may be admitted in Calculations, including under a specialist name. Earlier candidate trees remain historical inventories only. See `reconciliation/FINANCIAL-MATHEMATICS-DESIGN-COMPARISON.md`. No Common changes or source migration authorised; all 300 findings remain subject to individual verification.

## Revision 7 — controlling evidence update
Financial Mathematics explicitly requires consolidation of existing Capital Valuation and Finance mathematics. TVM, IRR and generic discounting must delegate; no independent implementation is approved. See `reconciliation/FINANCIAL-MATHEMATICS-OWNERSHIP.md` for path-level dispositions, evidence limits and migration gates. OVL-048/049/058/069/116 remain open for implementation verification. Common remains unchanged.

## Revision 6 — controlling reconciliation decision
Common is frozen: no Common document or source change is authorised. All earlier proposed source trees and model admissions are historical inventories, not implementation instructions. No new specialist model is approved merely because it is pure. Generic mathematics delegates to the existing or planned canonical Common owner; domain-exclusive mathematics and business semantics relocate to that domain. A missing API is a blocker, not permission to copy or modify Common. Existing public interfaces remain until consumer migration, numerical parity and feature preservation are proven. A residual Calculations model requires evidence of reuse across domains and absence of equivalent Common or domain ownership. No residual model is certified by this revision. Earlier conflicting instructions are superseded.

# Vimbai — Calculations Architecture and Design Specification

Baseline: `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Target D4; proposed design, not implementation certification. Existing tree: 227 entries, 16 packages. Selected source excerpts inspected; complete source and dependency audit pending. No repository changes or executable tests.

## Mandatory pure-calculation contract (revision 2)
A retained function is a deterministic mapping of explicit immutable numerical inputs to numerical outputs or typed errors. No business decision, policy selection, recognition, classification, authoritative balance, report construction, journal, persistence, I/O, clock, randomness without explicit deterministic input, authentication or workflow. Common is the canonical source of shared types and reusable algorithms. A specialist model may compose these primitives only when no authoritative equivalent exists. Callers supply selected methods, rates, eligibility, classifications, dates and assumptions; outputs never assert compliance or authorise action. Numerical validation is permitted; business validation is not. Runtime owns execution scheduling and resource policy; pure functions may accept explicit numerical iteration budgets. Exact Money, explicit rounding, checked arithmetic and documented approximation are mandatory. No hardcoded business limits or fallback rates.

**Admission gate:** every proposed file is a candidate, not permission to implement. Verify source, dependencies and consumers; retain only unique pure mathematics, delegate canonical algorithms, relocate business responsibilities, consolidate duplicates. A compatibility facade may forward temporarily without implementing business rules. Preserve features at their authoritative destination and verify consumers before removing old code. No source deletion is authorised by this design.

## Authority and boundaries
Common owns Money, currency, units, calendar, generic financial mathematics, valuation, actuarial and statistical primitives. Calculations owns specialist models. Accounting owns recognition and measurement policy; Ledger Core owns journal invariants and commitment; Ledger Services and database adapters coordinate durable posting. Domains own facts and lifecycle decisions; Application orchestrates; Runtime schedules and controls resources; Security authorizes; Regulatory supplies applicable rule references. No duplicate ledger, database, scheduler, Money type, authorization or regulatory engine.

## Verified observations
- capital_valuation/src/time_value.rs uses f64, two-decimal money rounding, six-decimal rates and annual fallback for unknown compounding. Replace with typed conventions and authoritative numerical primitives.
- tax/src/service.rs documents fixed four-entry rate table, unknown jurisdiction 25%, incorrect annualisation and permanent differences in deferred tax, missing amounts becoming zero and fixed historical filing date. Relocate rule selection and filing dates to Taxation; arithmetic receives explicit effective-dated parameters and returns typed errors.
- treasury_fx/src/fx_rates.rs defines currency master and exchange-rate types; effective date is not used in selection. Consume canonical identity and approved dated observations.
- ratios_statements/src/trial_balance.rs documents unknown account types defaulting to credit-natural and classification summary adding both sides rather than netting. Relocate authoritative trial balance construction to Accounting/Ledger services; retain only unique arithmetic over supplied values, distinguishing turnover and balance.
- cost_accounting/src/cost_of_capital.rs already re-exports capital_returns arithmetic. Preserve delegation pending Common qualification.

## Contract and precision
Inputs: model/version, authoritative Money/currency/rate/quantity, effective and valuation dates, source facts, policy, assumptions, scenario, precision and rounding, standards and jurisdiction references, resource budget. Outputs: amounts, intermediate breakdown, versions, provenance, warnings, rounding adjustments, error bounds, convergence, sensitivity and reproducibility metadata. Typed outcomes: Complete, Approximate with accuracy evidence, InsufficientInput, InvalidInput, UnsupportedModel, Inapplicable, NonConvergent, ResourceExhausted, Cancelled. No missing-to-zero or fabricated success. Exact decimal/rational arithmetic where possible, controlled approximation for irrational results, checked overflow, no new authoritative floating-point paths, no implicit rounding. Preserve six-decimal ledger interchange until formal amendment. IRR must distinguish no root, multiple roots and unique root. Safe Rust only.

## Root structure (proposed)
Root remains a package family, not automatically a Cargo package. Documentation: README.md, CALCULATIONS-DESIGN.md, CALCULATIONS-CONTRACT.md, CALCULATIONS-BOUNDARIES.md, CALCULATIONS-PRECISION.md, CALCULATIONS-VERIFICATION.md, CALCULATIONS-MIGRATION.md, CALCULATIONS-RECONCILIATION.md, CALCULATIONS-DEPENDENCIES.md, CHANGELOG.md.

```text
specifications/models/{registry,ownership,versions,applicability}.yaml
specifications/numerical/{precision,approximation,convergence,rounding}.md
specifications/contracts/{inputs,outputs,errors,provenance}.md
specifications/compatibility/{legacy_models,deprecated_interfaces}.md
specifications/compatibility/migration_matrix.yaml
reconciliation/{findings,ownership,duplication,consumers,migration}/
verification/reference_vectors/{monetary,actuarial,valuation,taxation,costing,risk}/
verification/numerical_accuracy/{rounding,convergence,approximation,extreme_values}/
verification/cross_package/{common,accounting,ledger_core,domain_consumers}/
verification/regression/{corrected_legacy_behaviour,preserved_legacy_behaviour}/
verification/standards/{ifrs,ipsas,national}/
verification/reproducibility/{offline,parallel,cross_platform}/
```

## Specialist package expansion (candidate inventory only)
## advisory

Quantitative decision models; no advisory engagements or audit opinions.

Existing paths (inventory only; not approved ownership):

```text
advisory/Cargo.toml
advisory/src/lib.rs
advisory/src/audit.rs
advisory/src/contracts.rs
advisory/src/portfolios.rs
advisory/src/studies.rs
advisory/src/substantive_testing.rs
advisory/src/treasury.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
advisory/src/feasibility/mod.rs
advisory/src/feasibility/commercial.rs
advisory/src/feasibility/economic.rs
advisory/src/feasibility/financial.rs
advisory/src/decisions/mod.rs
advisory/src/decisions/alternatives.rs
advisory/src/decisions/weighted_scoring.rs
advisory/src/decisions/decision_tree.rs
advisory/src/decisions/opportunity_cost.rs
advisory/src/restructuring/mod.rs
advisory/src/restructuring/recovery_scenarios.rs
advisory/src/restructuring/debt_capacity.rs
advisory/src/sensitivity/mod.rs
advisory/src/sensitivity/breakpoints.rs
advisory/src/sensitivity/comparative_scenarios.rs
advisory/tests/decision_models.rs
advisory/tests/reproducibility.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## assurance

Quantitative assurance; Audit owns evidence custody and conclusions.

Existing paths (inventory only; not approved ownership):

```text
assurance/Cargo.toml
assurance/src/lib.rs
assurance/src/due_diligence.rs
assurance/src/evidence.rs
assurance/src/going_concern.rs
assurance/src/governance.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
assurance/src/materiality/mod.rs
assurance/src/materiality/benchmarks.rs
assurance/src/materiality/performance_materiality.rs
assurance/src/sampling/mod.rs
assurance/src/sampling/monetary_unit.rs
assurance/src/sampling/attribute.rs
assurance/src/sampling/stratified.rs
assurance/src/misstatement/mod.rs
assurance/src/misstatement/projection.rs
assurance/src/misstatement/aggregation.rs
assurance/src/uncertainty/mod.rs
assurance/src/uncertainty/confidence_bounds.rs
assurance/tests/sampling_vectors.rs
assurance/tests/materiality_vectors.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## budgeting

Budget mathematics; Budgeting owns approvals and revisions.

Existing paths (inventory only; not approved ownership):

```text
budgeting/Cargo.toml
budgeting/src/lib.rs
budgeting/src/budget.rs
budgeting/src/capex.rs
budgeting/src/cash.rs
budgeting/src/flexible.rs
budgeting/src/forecasting.rs
budgeting/src/master.rs
budgeting/src/zero_based.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
budgeting/src/models/mod.rs
budgeting/src/models/incremental.rs
budgeting/src/models/rolling.rs
budgeting/src/models/driver_based.rs
budgeting/src/models/activity_based.rs
budgeting/src/models/programme_based.rs
budgeting/src/allocation/mod.rs
budgeting/src/allocation/envelope.rs
budgeting/src/allocation/proportional.rs
budgeting/src/forecasting/assumptions.rs
budgeting/src/forecasting/seasonal.rs
budgeting/src/forecasting/trend.rs
budgeting/src/forecasting/prediction_intervals.rs
budgeting/src/scenarios/mod.rs
budgeting/src/scenarios/baseline.rs
budgeting/src/scenarios/optimistic.rs
budgeting/src/scenarios/stress.rs
budgeting/tests/budget_models.rs
budgeting/tests/forecast_accuracy.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## capital_valuation

Specialist valuation; Common owns generic discounting and IRR primitives; Runtime owns scheduling.

Existing paths (inventory only; not approved ownership):

```text
capital_valuation/Cargo.toml
capital_valuation/src/lib.rs
capital_valuation/src/acquisition_financing.rs
capital_valuation/src/allocation.rs
capital_valuation/src/appraisal.rs
capital_valuation/src/capital_budgeting.rs
capital_valuation/src/capital_returns.rs
capital_valuation/src/corporate_events.rs
capital_valuation/src/dcf.rs
capital_valuation/src/growth.rs
capital_valuation/src/irr.rs
capital_valuation/src/merger.rs
capital_valuation/src/payback.rs
capital_valuation/src/queued.rs
capital_valuation/src/risk_return.rs
capital_valuation/src/time_value.rs
capital_valuation/src/valuation.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
capital_valuation/src/enterprise/mod.rs
capital_valuation/src/enterprise/free_cash_flow.rs
capital_valuation/src/enterprise/terminal_value.rs
capital_valuation/src/enterprise/adjusted_present_value.rs
capital_valuation/src/enterprise/comparable_companies.rs
capital_valuation/src/securities/mod.rs
capital_valuation/src/securities/equity.rs
capital_valuation/src/securities/bonds.rs
capital_valuation/src/securities/preferred_shares.rs
capital_valuation/src/securities/convertible_instruments.rs
capital_valuation/src/investment_appraisal/mod.rs
capital_valuation/src/investment_appraisal/profitability_index.rs
capital_valuation/src/investment_appraisal/modified_irr.rs
capital_valuation/src/investment_appraisal/equivalent_annual_cost.rs
capital_valuation/src/investment_appraisal/capital_rationing.rs
capital_valuation/src/uncertainty/mod.rs
capital_valuation/src/uncertainty/sensitivity.rs
capital_valuation/src/uncertainty/scenario_valuation.rs
capital_valuation/tests/valuation_vectors.rs
capital_valuation/tests/multiple_irr_roots.rs
capital_valuation/tests/precision.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## cost_accounting

Costing mathematics; Costing owns cost objects and policy; delegate variance.

Existing paths (inventory only; not approved ownership):

```text
cost_accounting/Cargo.toml
cost_accounting/src/lib.rs
cost_accounting/src/absorption.rs
cost_accounting/src/activity_based.rs
cost_accounting/src/actual_cost.rs
cost_accounting/src/budgeted_cost.rs
cost_accounting/src/cost_accounting_core.rs
cost_accounting/src/cost_centre.rs
cost_accounting/src/cost_of_capital.rs
cost_accounting/src/equivalent_units.rs
cost_accounting/src/job_costing.rs
cost_accounting/src/labour_variance.rs
cost_accounting/src/lifecycle.rs
cost_accounting/src/limiting_factor.rs
cost_accounting/src/make_or_buy.rs
cost_accounting/src/margin_safety.rs
cost_accounting/src/marginal.rs
cost_accounting/src/material_variance.rs
cost_accounting/src/order_acceptance.rs
cost_accounting/src/overhead.rs
cost_accounting/src/overhead_apportionment.rs
cost_accounting/src/overhead_variance.rs
cost_accounting/src/prime_cost.rs
cost_accounting/src/standard_cost.rs
cost_accounting/src/target_cost.rs
cost_accounting/src/target_costing.rs
cost_accounting/src/throughput.rs
cost_accounting/src/total_production_cost.rs
cost_accounting/src/wire.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
cost_accounting/src/process_costing/mod.rs
cost_accounting/src/process_costing/fifo.rs
cost_accounting/src/process_costing/weighted_average.rs
cost_accounting/src/process_costing/normal_loss.rs
cost_accounting/src/process_costing/abnormal_loss.rs
cost_accounting/src/joint_products/mod.rs
cost_accounting/src/joint_products/physical_units.rs
cost_accounting/src/joint_products/sales_value.rs
cost_accounting/src/joint_products/net_realizable_value.rs
cost_accounting/src/capacity/mod.rs
cost_accounting/src/capacity/idle_capacity.rs
cost_accounting/src/capacity/practical_capacity.rs
cost_accounting/src/optimization/mod.rs
cost_accounting/src/optimization/product_mix.rs
cost_accounting/src/optimization/constraint_models.rs
cost_accounting/src/optimization/relevant_cost.rs
cost_accounting/tests/allocation_conservation.rs
cost_accounting/tests/process_costing.rs
cost_accounting/tests/variance_consistency.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## equity_payroll

Remuneration and equity mathematics; HR, Payroll, Ownership and Pensions own lifecycle records.

Existing paths (inventory only; not approved ownership):

```text
equity_payroll/Cargo.toml
equity_payroll/src/lib.rs
equity_payroll/src/eps.rs
equity_payroll/src/partnership.rs
equity_payroll/src/partnership_changes.rs
equity_payroll/src/partnership_closure.rs
equity_payroll/src/payroll.rs
equity_payroll/src/payroll_accounting.rs
equity_payroll/src/pension.rs
equity_payroll/src/share_capital.rs
equity_payroll/src/share_registry.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
equity_payroll/src/remuneration/mod.rs
equity_payroll/src/remuneration/gross_to_net.rs
equity_payroll/src/remuneration/net_to_gross.rs
equity_payroll/src/remuneration/overtime.rs
equity_payroll/src/remuneration/prorating.rs
equity_payroll/src/remuneration/benefits_valuation.rs
equity_payroll/src/equity/mod.rs
equity_payroll/src/equity/dilution.rs
equity_payroll/src/equity/rights_issue.rs
equity_payroll/src/equity/bonus_issue.rs
equity_payroll/src/equity/dividend_allocation.rs
equity_payroll/src/retirement/mod.rs
equity_payroll/src/retirement/contributions.rs
equity_payroll/src/retirement/projected_benefits.rs
equity_payroll/src/retirement/funding_ratio.rs
equity_payroll/tests/payroll_vectors.rs
equity_payroll/tests/equity_vectors.rs
equity_payroll/tests/pension_consistency.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## group_accounting

Consolidation arithmetic; Accounting and Ownership determine perimeter and recognition.

Existing paths (inventory only; not approved ownership):

```text
group_accounting/Cargo.toml
group_accounting/src/lib.rs
group_accounting/src/business_combination.rs
group_accounting/src/buyout.rs
group_accounting/src/combination.rs
group_accounting/src/consolidation.rs
group_accounting/src/consolidation_views.rs
group_accounting/src/divestiture.rs
group_accounting/src/impairment.rs
group_accounting/src/partnership.rs
group_accounting/src/pension.rs
group_accounting/src/tests.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
group_accounting/src/acquisition/mod.rs
group_accounting/src/acquisition/goodwill.rs
group_accounting/src/acquisition/purchase_price_allocation.rs
group_accounting/src/acquisition/non_controlling_interest.rs
group_accounting/src/acquisition/contingent_consideration.rs
group_accounting/src/elimination/mod.rs
group_accounting/src/elimination/intercompany_balances.rs
group_accounting/src/elimination/intercompany_profit.rs
group_accounting/src/elimination/dividends.rs
group_accounting/src/ownership_changes/mod.rs
group_accounting/src/ownership_changes/step_acquisition.rs
group_accounting/src/ownership_changes/loss_of_control.rs
group_accounting/src/equity_method/mod.rs
group_accounting/src/equity_method/associates.rs
group_accounting/src/equity_method/joint_ventures.rs
group_accounting/tests/consolidation_vectors.rs
group_accounting/tests/elimination_conservation.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## ifrs

Standards-dependent measurement; Accounting selects policy and recognition; support IPSAS and national frameworks.

Existing paths (inventory only; not approved ownership):

```text
ifrs/Cargo.toml
ifrs/src/lib.rs
ifrs/src/instruments.rs
ifrs/src/interim.rs
ifrs/src/lease_accounting.rs
ifrs/src/lease_management.rs
ifrs/src/provisions.rs
ifrs/src/revenue.rs
ifrs/src/segments.rs
ifrs/src/share_based.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
ifrs/src/financial_instruments/mod.rs
ifrs/src/financial_instruments/amortized_cost.rs
ifrs/src/financial_instruments/effective_interest.rs
ifrs/src/financial_instruments/expected_credit_loss.rs
ifrs/src/financial_instruments/modification.rs
ifrs/src/leases/mod.rs
ifrs/src/leases/present_value.rs
ifrs/src/leases/remeasurement.rs
ifrs/src/leases/modifications.rs
ifrs/src/revenue_measurement/mod.rs
ifrs/src/revenue_measurement/transaction_price.rs
ifrs/src/revenue_measurement/variable_consideration.rs
ifrs/src/revenue_measurement/allocation.rs
ifrs/src/insurance_measurement/mod.rs
ifrs/src/insurance_measurement/fulfilment_cash_flows.rs
ifrs/src/insurance_measurement/contractual_service_margin.rs
ifrs/src/insurance_measurement/risk_adjustment.rs
ifrs/src/measurement/mod.rs
ifrs/src/measurement/recoverable_amount.rs
ifrs/src/measurement/hyperinflation.rs
ifrs/src/measurement/decommissioning.rs
ifrs/tests/measurement_vectors.rs
ifrs/tests/standards_versioning.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## market_risk

Risk models; Risk owns limits and acceptance; Common owns statistics.

Existing paths (inventory only; not approved ownership):

```text
market_risk/Cargo.toml
market_risk/src/lib.rs
market_risk/src/credit.rs
market_risk/src/distress.rs
market_risk/src/fraud.rs
market_risk/src/operational.rs
market_risk/src/options.rs
market_risk/src/regulatory.rs
market_risk/src/var.rs
market_risk/src/tests.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
market_risk/src/market/mod.rs
market_risk/src/market/historical_var.rs
market_risk/src/market/parametric_var.rs
market_risk/src/market/expected_shortfall.rs
market_risk/src/market/factor_exposure.rs
market_risk/src/credit/probability_of_default.rs
market_risk/src/credit/loss_given_default.rs
market_risk/src/credit/exposure_at_default.rs
market_risk/src/credit/migration_matrix.rs
market_risk/src/stress_testing/mod.rs
market_risk/src/stress_testing/historical.rs
market_risk/src/stress_testing/hypothetical.rs
market_risk/src/stress_testing/reverse_stress.rs
market_risk/src/concentration/mod.rs
market_risk/src/concentration/counterparty.rs
market_risk/src/concentration/sector.rs
market_risk/src/validation/mod.rs
market_risk/src/validation/backtesting.rs
market_risk/src/validation/calibration.rs
market_risk/tests/risk_vectors.rs
market_risk/tests/stress_scenarios.rs
market_risk/tests/statistical_accuracy.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## performance_measures

Performance formulas; Analytics owns workflows and Accounting owns authoritative measures.

Existing paths (inventory only; not approved ownership):

```text
performance_measures/Cargo.toml
performance_measures/src/lib.rs
performance_measures/src/controls.rs
performance_measures/src/fx.rs
performance_measures/src/inventory.rs
performance_measures/src/profit.rs
performance_measures/src/realizable.rs
performance_measures/src/scorecard.rs
performance_measures/src/tests.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
performance_measures/src/profitability/mod.rs
performance_measures/src/profitability/economic_value_added.rs
performance_measures/src/profitability/residual_income.rs
performance_measures/src/profitability/return_on_capital.rs
performance_measures/src/productivity/mod.rs
performance_measures/src/productivity/labour.rs
performance_measures/src/productivity/capital.rs
performance_measures/src/productivity/resource_efficiency.rs
performance_measures/src/operational/mod.rs
performance_measures/src/operational/utilization.rs
performance_measures/src/operational/throughput.rs
performance_measures/src/operational/efficiency.rs
performance_measures/tests/measure_vectors.rs
performance_measures/tests/dimensional_consistency.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## ratios_statements

Ratios and arithmetic over authoritative balances; no independent ledger or chart of accounts.

Existing paths (inventory only; not approved ownership):

```text
ratios_statements/Cargo.toml
ratios_statements/src/lib.rs
ratios_statements/src/comparative.rs
ratios_statements/src/consolidation.rs
ratios_statements/src/income_statement.rs
ratios_statements/src/interim_reporting.rs
ratios_statements/src/investor_metrics.rs
ratios_statements/src/ledger_controls.rs
ratios_statements/src/management_accounts.rs
ratios_statements/src/management_pack.rs
ratios_statements/src/ratio_analysis.rs
ratios_statements/src/ratios.rs
ratios_statements/src/segment_reporting.rs
ratios_statements/src/statements.rs
ratios_statements/src/trading_account.rs
ratios_statements/src/trial_balance.rs
ratios_statements/src/working_capital.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
ratios_statements/src/ratio_models/mod.rs
ratios_statements/src/ratio_models/liquidity.rs
ratios_statements/src/ratio_models/profitability.rs
ratios_statements/src/ratio_models/solvency.rs
ratios_statements/src/ratio_models/efficiency.rs
ratios_statements/src/ratio_models/leverage.rs
ratios_statements/src/ratio_models/coverage.rs
ratios_statements/src/comparisons/mod.rs
ratios_statements/src/comparisons/horizontal.rs
ratios_statements/src/comparisons/vertical.rs
ratios_statements/src/comparisons/common_size.rs
ratios_statements/src/comparisons/trend_index.rs
ratios_statements/tests/ratio_vectors.rs
ratios_statements/tests/zero_denominators.rs
ratios_statements/tests/authoritative_balance_inputs.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## reporting

Quantitative disclosures; Reporting owns composition, Documents rendering, Common taxonomy references.

Existing paths (inventory only; not approved ownership):

```text
reporting/Cargo.toml
reporting/src/lib.rs
reporting/src/analysis.rs
reporting/src/annual.rs
reporting/src/documents.rs
reporting/src/esg.rs
reporting/src/financial.rs
reporting/src/management.rs
reporting/src/project_accounting.rs
reporting/src/regulatory.rs
reporting/src/xbrl.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
reporting/src/quantitative/mod.rs
reporting/src/quantitative/comparative_totals.rs
reporting/src/quantitative/percentages.rs
reporting/src/quantitative/quantitative_disclosures.rs
reporting/src/reconciliation/mod.rs
reporting/src/reconciliation/cross_footing.rs
reporting/src/reconciliation/consistency_checks.rs
reporting/tests/report_arithmetic.rs
reporting/tests/reconciliation_vectors.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## tax

Tax arithmetic over effective-dated rules; Taxation owns obligations and Regulatory owns rule references.

Existing paths (inventory only; not approved ownership):

```text
tax/Cargo.toml
tax/src/lib.rs
tax/src/capital_gains.rs
tax/src/corporate.rs
tax/src/filings.rs
tax/src/group.rs
tax/src/rd_credit.rs
tax/src/returns.rs
tax/src/risk.rs
tax/src/service.rs
tax/src/statutory.rs
tax/src/transfer_pricing.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
tax/src/direct/mod.rs
tax/src/direct/personal_income.rs
tax/src/direct/progressive_bands.rs
tax/src/direct/corporate_income.rs
tax/src/direct/withholding.rs
tax/src/indirect/mod.rs
tax/src/indirect/value_added.rs
tax/src/indirect/sales_tax.rs
tax/src/indirect/excise.rs
tax/src/indirect/customs.rs
tax/src/adjustments/mod.rs
tax/src/adjustments/allowances.rs
tax/src/adjustments/loss_carryforward.rs
tax/src/adjustments/credits.rs
tax/src/adjustments/apportionment.rs
tax/src/international/mod.rs
tax/src/international/foreign_tax_credit.rs
tax/src/international/treaty_calculations.rs
tax/src/international/minimum_tax.rs
tax/tests/effective_dated_rules.rs
tax/tests/unknown_jurisdiction.rs
tax/tests/progressive_bands.rs
tax/tests/tax_reconciliation.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## tax_reporting

Tax reconciliation and deferred tax measurement; consume canonical tax determination.

Existing paths (inventory only; not approved ownership):

```text
tax_reporting/Cargo.toml
tax_reporting/src/lib.rs
tax_reporting/src/credit.rs
tax_reporting/src/grants.rs
tax_reporting/src/group.rs
tax_reporting/src/provision.rs
tax_reporting/src/risk.rs
tax_reporting/src/vat.rs
tax_reporting/src/xbrl.rs
tax_reporting/src/tests.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
tax_reporting/src/reconciliation/mod.rs
tax_reporting/src/reconciliation/effective_tax_rate.rs
tax_reporting/src/reconciliation/current_tax.rs
tax_reporting/src/reconciliation/tax_to_accounting.rs
tax_reporting/src/deferred_tax/mod.rs
tax_reporting/src/deferred_tax/temporary_differences.rs
tax_reporting/src/deferred_tax/reversal_schedule.rs
tax_reporting/src/deferred_tax/rate_change_effect.rs
tax_reporting/tests/provision_vectors.rs
tax_reporting/tests/deferred_tax_vectors.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## treasury_fx

Treasury models; Common owns currency identity and generic conversion; no trade or payment execution.

Existing paths (inventory only; not approved ownership):

```text
treasury_fx/Cargo.toml
treasury_fx/src/lib.rs
treasury_fx/src/analytics.rs
treasury_fx/src/cash.rs
treasury_fx/src/cash_forecast.rs
treasury_fx/src/credit_derivatives.rs
treasury_fx/src/derivatives.rs
treasury_fx/src/exotics.rs
treasury_fx/src/forwards.rs
treasury_fx/src/fx_hedging.rs
treasury_fx/src/fx_rates.rs
treasury_fx/src/fx_translation.rs
treasury_fx/src/hedging_analytics.rs
treasury_fx/src/liquidity.rs
treasury_fx/src/multi_currency.rs
treasury_fx/src/operations.rs
treasury_fx/src/options.rs
treasury_fx/src/payment_optimization.rs
treasury_fx/src/tests.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
treasury_fx/src/funding/mod.rs
treasury_fx/src/funding/funding_gap.rs
treasury_fx/src/funding/debt_service.rs
treasury_fx/src/funding/refinancing.rs
treasury_fx/src/liquidity/maturity_ladder.rs
treasury_fx/src/liquidity/cash_buffer.rs
treasury_fx/src/liquidity/liquidity_stress.rs
treasury_fx/src/interest_rate/mod.rs
treasury_fx/src/interest_rate/duration.rs
treasury_fx/src/interest_rate/convexity.rs
treasury_fx/src/interest_rate/repricing_gap.rs
treasury_fx/src/hedging/mod.rs
treasury_fx/src/hedging/hedge_ratio.rs
treasury_fx/src/hedging/effectiveness.rs
treasury_fx/src/hedging/residual_exposure.rs
treasury_fx/tests/dated_fx_vectors.rs
treasury_fx/tests/hedge_vectors.rs
treasury_fx/tests/liquidity_vectors.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## variance

Canonical specialist variance formulas; migrate duplicate costing functions through compatibility interfaces.

Existing paths (inventory only; not approved ownership):

```text
variance/Cargo.toml
variance/src/lib.rs
variance/src/generic.rs
variance/src/labour.rs
variance/src/sales.rs
```

Candidate paths (not implemented; subject to pure-calculation admission gate):

```text
variance/src/materials/mod.rs
variance/src/materials/price.rs
variance/src/materials/usage.rs
variance/src/materials/mix.rs
variance/src/materials/yield.rs
variance/src/overhead/mod.rs
variance/src/overhead/expenditure.rs
variance/src/overhead/efficiency.rs
variance/src/overhead/capacity.rs
variance/src/overhead/volume.rs
variance/src/financial/mod.rs
variance/src/financial/exchange_rate.rs
variance/src/financial/interest_rate.rs
variance/src/financial/budget_variance.rs
variance/src/decomposition/mod.rs
variance/src/decomposition/price_volume_mix.rs
variance/src/decomposition/interaction_effect.rs
variance/src/decomposition/reconciliation.rs
variance/tests/variance_vectors.rs
variance/tests/decomposition_conservation.rs
variance/tests/cross_package_consistency.rs
```

Every model must document inputs, units, assumptions, mathematical definition, applicability, precision, errors, provenance and reference vectors. Preserve public interfaces until consumer migration is verified.

## Reconciliation of 300 findings
See CALCULATIONS-300-FINDINGS-REGISTER.md for all original identifiers, destinations and acceptance criteria. Exact rewrite-key screening only; indirect semantic assessment and implementation closure remain pending. No finding is certified closed. Canonical allocations: generic IRR, discounting, statistics, currency conversion and actuarial primitives to Common; specialist valuation to capital_valuation; variance to variance; target costing to cost_accounting; consolidation to group_accounting; ratios to ratios_statements; tax arithmetic to tax. Cross-package duplicates must be qualified before moving code; no automatic deletions.

## Industry coverage
Agriculture yield and biological measurement; manufacturing process costing and capacity; transport cost per kilometre and fleet utilization; logistics distribution and carrying costs; construction cost-to-complete; maintenance lifecycle and replacement economics; insurance premiums and claims; pensions funding; banking credit and liquidity; investment returns; government programme costing; nonprofit grant expenditure; household affordability and cash forecasts; personal loans and savings; environmental intensity and provisions. Reuse existing packages before adding new ones.

## Execution, scale and privacy
Application supplies authorized facts; specialist model validates and evaluates using Common; result returns to domain/Accounting for decision and recognition; Ledger Services/Core commit only when applicable. Pure offline operation; external observations supplied as local snapshots, with stale/missing/conflicting status explicit. Deterministic partitioning, streaming, incremental and batch computation, sparse representations, cancellation, immutable inputs, complexity contracts, seeded simulation, resumable external execution and no silent truncation. Runtime supplies physical resource budgets; no arbitrary business caps. No network fetching or sync engine in calculations. Historical replay binds model, snapshot, assumptions, rules, precision and deterministic parameters; persistence and cryptographic evidence remain external. Minimize sensitive inputs, prohibit secrets in logs and forbid unsafe code at crate roots.

## Verification and migration
Independent reference vectors, conservation of allocations, currency compatibility, checked rounding, reproducible parallel and offline results, explicit resource failure, historical replay, security and no independent ledger commitment. Integrate existing test infrastructure. Inventory all sources, manifests, consumers and tests; individually reconcile findings; qualify Common dependencies; correct precision, tax, FX and balance defects; migrate duplicate models with compatibility interfaces; expand approved models; integrate domain consumers; execute tests and certify D4 only on evidence. No placeholders or empty success responses. All paths are proposed except explicitly retained inventory; no full feature-preservation certification yet.

## Binding package overrides
These override any broader scope in the candidate inventories above.

### advisory
Scenario arithmetic and sensitivity. Advisory decisions, audit procedures, contract interpretation and restructuring recommendations belong to their calling domains. Ownership-sensitive candidates: weighted_scoring,decision_tree,opportunity_cost,debt_capacity. See individual design for file-level admission gates.

### assurance
Sampling estimators and error bounds. Audit owns materiality policy, sample selection decisions, evidence, governance, going-concern conclusions and assurance opinions. Ownership-sensitive candidates: benchmarks,performance_materiality,confidence_bounds. See individual design for file-level admission gates.

### budgeting
Forecast and allocation arithmetic. Budgeting owns envelopes, approvals, scenario selection, assumptions and budget enforcement. Common owns generic forecasting/statistics. Ownership-sensitive candidates: envelope,assumptions,baseline,optimistic,stress. See individual design for file-level admission gates.

### capital_valuation
Specialist valuation compositions. Common owns TVM, discounting, IRR and generic valuation; Investment/Finance own appraisal decisions and market inputs. Ownership-sensitive candidates: modified_irr,capital_rationing,equity,bonds. See individual design for file-level admission gates.

### cost_accounting
Cost allocation and process arithmetic. Costing owns cost objects, methods and allocation policy; Inventory owns stock facts; Accounting owns inventory measurement policy; Variance owns variance formulas. Ownership-sensitive candidates: fifo,weighted_average,net_realizable_value,product_mix. See individual design for file-level admission gates.

### equity_payroll
Specialist remuneration and equity arithmetic. Payroll owns pay runs, deductions and eligibility; Ownership/Equity own entitlements; Pensions owns benefit policy; Common owns actuarial models. Ownership-sensitive candidates: gross_to_net,net_to_gross,benefits_valuation,projected_benefits. See individual design for file-level admission gates.

### group_accounting
Arithmetic on caller-selected group facts. Accounting owns consolidation perimeter, control, acquisition treatment, eliminations, goodwill recognition and equity method. No journal or consolidated statement generation. Ownership-sensitive candidates: purchase_price_allocation,step_acquisition,loss_of_control,associates,joint_ventures. See individual design for file-level admission gates.

### ifrs
Framework-neutral numerical measurement compositions. Accounting owns standards selection, classification, recognition, measurement policy, lease/revenue schedules as accounting records and disclosures. Regulatory owns rules; Common owns generic valuation. Ownership-sensitive candidates: effective_interest,present_value,expected_credit_loss,contractual_service_margin,variable_consideration. See individual design for file-level admission gates.

### market_risk
Specialist risk estimators. Risk owns limits, scenarios, model approval and decisions; Common owns distributions and generic statistics; Accounting owns impairment policy. Ownership-sensitive candidates: probability_of_default,loss_given_default,exposure_at_default,calibration. See individual design for file-level admission gates.

### performance_measures
Specialist indicator arithmetic. Analytics owns interpretation and KPI definitions; Common owns generic ratios; Accounting supplies recognised values. Ownership-sensitive candidates: return_on_capital,economic_value_added,residual_income. See individual design for file-level admission gates.

### ratios_statements
Ratios on supplied numerators and denominators. Accounting and Reporting own statements and classifications; Ledger Core owns balances. No trial balance construction or account classification. Ownership-sensitive candidates: profitability,common_size,trend_index. See individual design for file-level admission gates.

### reporting
Numerical cross-footing only if specialist and unique. Reporting owns report composition, disclosures, templates, XBRL and reconciliation workflow; Common owns sums and percentages. Package may become unnecessary. Ownership-sensitive candidates: comparative_totals,percentages,quantitative_disclosures,consistency_checks. See individual design for file-level admission gates.

### tax
Arithmetic over explicitly supplied tax parameters. Taxation owns jurisdiction, eligibility, rates, treaties, tax base, filing and obligations; Regulatory owns rule applicability. No embedded legislation or default rate. Ownership-sensitive candidates: personal_income,corporate_income,treaty_calculations,minimum_tax,loss_carryforward. See individual design for file-level admission gates.

### tax_reporting
Numerical tax difference and rate arithmetic. Accounting owns deferred/current tax recognition and presentation; Taxation owns statutory amounts; Reporting owns filings. No independent tax engine. Ownership-sensitive candidates: current_tax,temporary_differences,reversal_schedule. See individual design for file-level admission gates.

### treasury_fx
Specialist exposure and funding arithmetic. Treasury owns funding, hedge decisions and liquidity policy; Common owns currency, rates, conversion and generic duration; Accounting owns translation policy. Ownership-sensitive candidates: cash_buffer,refinancing,duration,convexity,effectiveness. See individual design for file-level admission gates.

### variance
Canonical specialist variance decomposition. Costing and Budgeting own standards, baselines and interpretation; Common owns elementary arithmetic. No corrective actions or postings. Ownership-sensitive candidates: budget_variance,reconciliation. See individual design for file-level admission gates.

## Revision 3 — controlling admission rules
All prior proposed trees are inventories, not implementation approvals. Where earlier text conflicts, this revision controls. No generic algorithm may be implemented locally merely because the Common target API is not yet available. Record a dependency gap and wait for the canonical owner; do not create a fallback. All new specialist models require source-level semantic comparison and consumer verification.

See `specifications/`, `verification/` and `reconciliation/` at the calculations root.

| Candidate family | Common owner to check | Admission boundary |
|---|---|---|
| Capital valuation / instruments | valuation, financial_math, financial_instruments | contingent cash-flow composition only; generic DCF, options, yield, duration and convexity delegate |
| Credit / portfolio / liquidity / rates | financial_math, statistics, valuation, financial_instruments | specialist exposure, attribution and maturity-gap composition only |
| FX / hedges | currency, market_data, financial_math | exposure composition only; conversion and triangulation delegate |
| Insurance / pensions | actuarial, financial_math | delegate actuarial models; retain only distinct specialist composition after review |
| Environmental / production / transport | units, statistics, financial_math | domain-specific pure intensity, yield and utilisation arithmetic only |
| Inventory / projects | statistics, financial_math, units | specialist safety-stock and earned-value composition only; policies stay in domains |
| Economic scenarios | economic_events, statistics, financial_math, currency | specialist scenario composition only; generic inflation and purchasing-power algorithms delegate |

## Revision 4 — mandatory semantic admission gate

All existing and proposed paths are inventory, not implementation authorization. Before implementing any model, compare normalized equations, types, algorithms, validation, conversions and error contracts against existing **and planned** Common capabilities and all domain owners. Delegate equivalent functionality; register absent canonical APIs as dependency gaps, never local fallbacks. Relocate business policy and state operations with consumer compatibility. Only distinct pure specialist compositions may be retained, and only after evidence-backed approval. No candidate below is certified non-duplicative. Generic solvers, statistics, units, time-series, interval arithmetic and valuation remain with their canonical owners. See `reconciliation/SPECIALIST-MODEL-ADMISSION.md` and `reconciliation/SEMANTIC-DUPLICATION-AUDIT.md` relative to the calculations root. All prior finding obligations remain open unless individually evidenced.

## Revision 4 additions

- `specifications/MODEL-CONTRACTS.md`
- `specifications/FORMAL-CORRECTNESS.md`
- `specifications/SOLUTION-SEMANTICS.md`
- `specifications/MATHEMATICAL-FEASIBILITY.md`
- `specifications/TIME-DEPENDENT-MODELS.md`
- `specifications/DIMENSIONAL-INTEGRITY.md`
- `specifications/EXACT-APPROXIMATE-MODES.md`
- `specifications/MODEL-EXTENSIBILITY.md`
- `specifications/MATHEMATICAL-FAILURE-ISOLATION.md`
- `specifications/MODEL-LIFECYCLE.md`
- `specifications/SPECIALIST-MODEL-COVERAGE.md`
- `verification/FORMAL-VERIFICATION.md`
- `verification/DIMENSIONAL-VERIFICATION.md`
- `verification/SOLUTION-VERIFICATION.md`
- `verification/MODEL-COMPATIBILITY.md`
- `verification/INDEPENDENT-BENCHMARKS.md`
- `reconciliation/SEMANTIC-DUPLICATION-AUDIT.md`
- `reconciliation/MATHEMATICAL-EQUIVALENCE-MATRIX.md`
- `reconciliation/COMMON-API-GAP-REGISTER.md`
- `reconciliation/SPECIALIST-MODEL-ADMISSION.md`
- `reconciliation/CROSS-DOMAIN-OWNERSHIP.md`


## Revision 5 — controlling mathematical admission
No new generic algorithm, shared type, solver, conversion, or fallback is authorised here. Compare existing and planned Common capabilities before admission; unresolved ownership or missing canonical API blocks implementation. Accounting and domains supply policy and interpret results; no state access or posting. All 300 finding obligations remain open unless individually evidenced. See the Revision 5 specification index in README.md.

## Revision 5 additions

- `specifications/ADVANCED-MODEL-COMPOSITION.md`
- `specifications/MATHEMATICAL-RECONCILIATION.md`
- `specifications/SPECIALIST-FORECASTING.md`
- `specifications/OPTIMISATION-FORMULATIONS.md`
- `specifications/COUNTERFACTUAL-CALCULATIONS.md`
- `specifications/MATHEMATICAL-ATTRIBUTION.md`
- `specifications/NUMERICAL-CONSISTENCY.md`
- `specifications/ACCURACY-CLASSIFICATION.md`
- `specifications/MODEL-CALIBRATION.md`
- `specifications/NUMERICAL-DEGRADATION.md`
- `specifications/CALCULATION-EQUIVALENCE.md`
- `specifications/CROSS-PLATFORM-PARITY.md`
- `specifications/PERFORMANCE-CONTRACTS.md`
- `verification/COMPOSITION-VERIFICATION.md`
- `verification/RECONCILIATION-VERIFICATION.md`
- `verification/FORECAST-VERIFICATION.md`
- `verification/OPTIMISATION-VERIFICATION.md`
- `verification/CALIBRATION-VERIFICATION.md`
- `verification/ACCURACY-VERIFICATION.md`
- `verification/LANGUAGE-PARITY-VERIFICATION.md`
- `reconciliation/CANONICAL-FORMULA-REGISTER.md`
- `reconciliation/ALGORITHM-DELEGATION-REGISTER.md`
- `reconciliation/MATHEMATICAL-CAPABILITY-MATRIX.md`
- `reconciliation/IMPLEMENTATION-READINESS.md`


## Revision 9 controlling valuation boundary

Common Valuation owns economic measurement and valuation-specific model semantics, including specialist valuation, calibration, scenarios, sensitivity and uncertainty. Delegate these capabilities; do not introduce competing models. Risk assumptions and accounting treatment remain with their authoritative owners. Earlier proposed paths are inventories only, not implementation authorisation. See `reconciliation/VALUATION-DESIGN-COMPARISON.md` (relative to Calculations root). Preserve interfaces and record missing Common APIs as blockers.


## Revision 10 controlling Statistics boundary

Common Statistics owns generic forecasting, regression, probability, simulation, sampling, optimisation, linear algebra and statistical validation. Delegate these capabilities; no competing implementation or fallback. Domain-specific formulations require distinct ownership evidence. Earlier proposed paths are migration inventories, not approved implementation targets. See `reconciliation/STATISTICS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 11 controlling actuarial boundary

Common Actuarial owns specialist actuarial models, including insurance, pensions, employee benefits, mortality, reserving, calibration and life-contingent mathematics. Common Statistics owns general probability and survival statistics; Financial Mathematics owns reusable discounting. No independent actuarial implementation or fallback is authorised. Any actuarial capability in this document is a migration candidate only; delegate to the canonical owner. Missing canonical APIs block migration; preserve consumers and feature coverage. Earlier proposed paths are inventories, not implementation approval. See `reconciliation/ACTUARIAL-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 12 controlling calendar boundary

Delegate temporal primitives, day counts, business-day adjustments, fiscal calendars, recurrence and financial schedules to Common Calendar. Earlier conflicting proposed paths are migration inventory only. See reconciliation/CALENDAR-DESIGN-COMPARISON.md. No Common changes authorised.


## Revision 13 controlling classification boundary

Common Classification owns taxonomies, codes, crosswalks, weighted mapping semantics, classification aggregation semantics and historical versions. Statistics owns generic weighting arithmetic; domains own business consequences. Calculations consumes validated, versioned classifications and must not implement competing classification infrastructure. Missing canonical APIs block migration; preserve features and consumers. Earlier conflicting paths remain migration inventories only.  See `reconciliation/CLASSIFICATION-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 14 controlling commodity boundary

Commodity identity, grade, composition, purity, moisture and commodity-specific conversion semantics belong to Common Commodities; generic conversions belong to Units. Valuation, market observations, holdings, costing and recognition remain with their respective owners. Do not introduce competing formulas or fallback models. Earlier conflicting paths are migration inventory only. See `reconciliation/COMMODITIES-DESIGN-COMPARISON.md` for evidence and migration requirements.


## Revision 15 controlling contracts boundary

Common Contracts owns contractual identity, terms, rights, obligations, conditions, covenants, amendments and deterministic contractual evaluation. Financial Instruments owns instrument-specific option characteristics; Valuation owns option pricing; Calendar owns date and schedule arithmetic. Financial Mathematics owns reusable repayment and discounting arithmetic. Accounting owns recognition and Ledger Core owns recording invariants. No competing contract engine or fallback is authorised. Missing canonical APIs block migration; preserve consumers and features. Earlier conflicting paths remain migration inventories only. See `reconciliation/CONTRACTS-DESIGN-COMPARISON.md`. No finding closed; Common unchanged.


## Revision 16 — controlling Currency boundary

Common Currency owns currency identity, versioned definitions, minor units, cash rounding metadata and redenomination definitions. Common Money executes exact monetary arithmetic and rounding. The six-decimal wire boundary is distinct from currency precision and internal algorithm precision. Market Data owns rate observations; Financial Mathematics owns generic multi-currency arithmetic; Accounting owns recognition and translation policy. No local Money, currency registry, fabricated rate, implicit conversion or rounding engine is authorised. Missing canonical APIs block migration rather than justify duplicate implementations. Earlier conflicting paths are migration inventory only.


## Revision 17 controlling economic-event boundary

Common Economic Events owns event definitions, relationships, participant roles and semantic validation (ECONOMIC-EVENTS-DESIGN.md §5). Calculations must consume validated immutable numerical inputs and provenance; it must not create or interpret events, manage their lifecycle, generate journals or duplicate Financial Mathematics, Statistics, Valuation or Actuarial. Missing authoritative APIs block migration; no local fallback. Earlier conflicting trees are migration inventories, not implementation authorization.


## Revision 18 — controlling financial instruments boundary

Financial Instruments owns instrument identities, characteristics, contractual cash-flow terms and lifecycle definitions; Contracts owns general contractual semantics. Valuation owns pricing models; Financial Mathematics owns generic interest and yield arithmetic; Statistics owns probability; Market Data owns observations. Accounting owns recognition; Ledger Core owns recording. Historical references to existing Calculations implementations are migration evidence, not permanent ownership. Missing canonical APIs block migration; no local fallback or deletion without equivalence evidence.

Apply this boundary wherever instrument-related inputs or algorithms appear; preserve earlier paths as migration inventory only.


## Revision 19 — controlling internationalisation boundary

Canonical typed inputs and results are locale-independent. Delegate parsing, formatting, terminology and localisation to Common Internationalisation; precision metadata to Currency and exact rounding to Money. Structured errors only; no local fallback. Earlier conflicting paths are migration inventories. See reconciliation/INTERNATIONALISATION-DESIGN-COMPARISON.md.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Apply the boundary to any market-dependent proposed function; otherwise no new market-data dependency is required.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.


## Revision 25 checkpoint

Collective domain evidence is incomplete. See `reconciliation/DOMAINS-COLLECTIVE-CHECKPOINT.md` for the provisional 16-package matrix and exact retrieval checkpoint. Preserve existing functionality; no final ownership transfer or deletion is authorized.


### Revision 26 domain evidence gate
All 49 domain designs have initial retrieval only. Apply `reconciliation/DOMAINS-INITIAL-RETRIEVAL-CHECKPOINT.md` from the Calculations root; retain existing functionality pending full comparison and parity. No new ownership or deletion is authorised by this checkpoint.


## Revision 27 — Accounting boundary

Apply `reconciliation/ACCOUNTING-DOMAIN-BOUNDARY.md` as the controlling reconciliation checkpoint. Interim numerical schedules are not ledger postings. Recognition, classification, consolidation policy and statement preparation remain Accounting responsibilities. Retain only unique pure numerical compositions after canonical delegation and equivalence verification.


## Revision 28 — Costing boundary (controlling)

See `reconciliation/COSTING-DOMAIN-BOUNDARY.md`. Preserve equivalent-unit, activity-based and job-settlement mathematical capabilities; compare variance and budgeted-cost overlaps before consolidation. Delegate generic allocation, regression, optimisation, discounting and valuation to canonical Common APIs. Costing owns policy and records; pure calculations receive explicit inputs and never access mutable domain state. No removal until parity is proven.


## Revision 29 — Taxation boundary

Taxation owns legal determination; retain only unique supplied-parameter tax mathematics. See `reconciliation/TAXATION-DOMAIN-BOUNDARY.md` for evidence and verification gates. Prior trees remain migration inventories, not implementation authorisation.


## Revision 30 — Risk reconciliation

Retain candidate specialised risk compositions under the risk boundary; no duplicate Common pricing or statistics. See `reconciliation/RISK-DOMAIN-BOUNDARY.md` for evidence and verification gates. All dispositions are provisional pending equivalence.


## Revision 31 — Analytics reconciliation

Analytics owns interpretation and projections; retain only unique pure indicators and delegate generic mathematical methods.

See `reconciliation/ANALYTICS-DOMAIN-BOUNDARY.md` for evidence, disposition and verification gates. All migration decisions remain conditional on equivalence.


## Revision 32 — Budgeting boundary

Budgeting owns planning and variance interpretation; retain only unique pure compositions. See `reconciliation/BUDGETING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Existing inventories are not deletion authority.


## Revision 33 — Finance boundary (controlling)

Finance consumes mathematical results; retain only unique numerical compositions. Canonical financial mathematics and calendar delegation takes precedence over historical proposed duplicate modules. See `reconciliation/FINANCE-DOMAIN-BOUNDARY.md`. All migrations conditional on equivalence; no deletion authorised.


## Revision 34 — Treasury reconciliation

Apply the Treasury ownership matrix to all FX, liquidity, debt and hedge capabilities; generic algorithms delegate to Common.

See `reconciliation/TREASURY-DOMAIN-BOUNDARY.md`. Migration requires equivalence and compatibility verification.


## Revision 35 — Reporting reconciliation

Reporting owns composition and controlled communication; retain only unique reporting numerical kernels. See `reconciliation/REPORTING-DOMAIN-BOUNDARY.md` for evidence and acceptance gates. Earlier conflicting ownership proposals are subordinate to this boundary; migration remains conditional.


## Revision 36 — Payroll boundary

Payroll owns remuneration calculations and operational orchestration. Do not create a competing payroll engine.

See `reconciliation/PAYROLL-DOMAIN-BOUNDARY.md` for evidence and verification gates. No deletion authorised.


## Revision 37 — Investment reconciliation

Investment lifecycle and decisions are excluded; the fifteen-path disposition matrix governs candidate migration.

See `reconciliation/INVESTMENT-DOMAIN-BOUNDARY.md`. All migrations conditional on equivalence; prior content retained as historical design evidence.


## Revision 38 — Audit boundary

Audit owns professional judgement and sampling methodology; Statistics owns generic sampling mathematics. Specialised assurance formulas are conditional retention candidates. See `reconciliation/AUDIT-DOMAIN-BOUNDARY.md`.


## Revision 39 — Assets reconciliation

Assets owns asset-specific application and schedules. Delegate generic depreciation, amortisation and discounting to Common; do not create asset lifecycle or inventory state engines.

See `reconciliation/ASSETS-DOMAIN-BOUNDARY.md` for controlling evidence, acceptance gates and unresolved ownership.


## Revision 40 — Automation boundary

See reconciliation/AUTOMATION-DOMAIN-BOUNDARY.md. Calculation functions accept explicit as-of dates, algorithm versions and numerical inputs; scheduling, retries, durable execution and workflow remain external. Cancellation must not yield fabricated success. No implicit clock or persistent task state. Verify trigger-independent results and partition-independent exact totals. Canonical delegation and equivalence gates remain open.


## Revision 41 — Banking boundary

Banking owns bank reconciliation, matching, statements and observations. Delegate generic arithmetic; do not infer reconciliation completeness from zero difference. See `reconciliation/BANKING-DOMAIN-BOUNDARY.md`.


## Revision 42 — Catalogue boundary
See `reconciliation/CATALOGUE-DOMAIN-BOUNDARY.md` (relative to calculations root). Catalogue resolves commercial rules; pure calculations consume explicit resolved terms. Delegate generic discount, margin, markup, allocation and conversion mathematics to authoritative Common capabilities. Costing supplies cost basis. Retain specialised compositions only after uniqueness and equivalence verification. No product state, eligibility or price-list management.


## Revision 43 — Compliance reconciliation

Compliance owns applicability, obligations and conclusions; pure specialised prudential composition is conditional on uniqueness. No compliance engine. See `reconciliation/COMPLIANCE-DOMAIN-BOUNDARY.md` for evidence, acceptance gates and unresolved migration conditions.


## Revision 44 — Contracts boundary

Contractual numerical composition is conditional on unique mathematics; contract interpretation and lifecycle remain external. See `reconciliation/CONTRACTS-DOMAIN-BOUNDARY.md` for evidence, disposition and acceptance gates.


## Revision 45 — Data boundary

See reconciliation/DATA-DOMAIN-BOUNDARY.md. Data owns dataset selection and transformation; delegate generic aggregation to Common. Retain only unique pure numerical composition. Require explicit missingness, compatible units/currencies, declared weights, precision and reduction order; reject incomplete results. No persistence or distributed orchestration. Migration requires canonical API and equivalence evidence.


## Revision 46 — Departmental boundary

Departmental is a consumer, not a new mathematical authority. See reconciliation/DEPARTMENTAL-DOMAIN-BOUNDARY.md; retain only unique specialised kernels.


## Revision 47 — Environmental reconciliation

Environmental reconciliation: preserve unique emissions compositions only after equivalence review; see reconciliation/ENVIRONMENTAL-DOMAIN-BOUNDARY.md.


## Revision 48 — Equity boundary

Equity owns capital lifecycle; retain only unique numerical compositions after canonical equivalence. See reconciliation/EQUITY-DOMAIN-BOUNDARY.md.


## Revision 49 — Human Resources reconciliation

HR owns leave and workforce semantics; Payroll owns monetary remuneration. Preserve only unique numerical compositions.
See `reconciliation/HUMAN-RESOURCES-DOMAIN-BOUNDARY.md` for evidence and acceptance criteria.


## Revision 50 — Identity boundary

No Identity calculation package; identity verification and ownership semantics remain external. See `reconciliation/IDENTITY-DOMAIN-BOUNDARY.md` for evidence and acceptance gates.


## Revision 51 — Insurance boundary

See `reconciliation/INSURANCE-DOMAIN-BOUNDARY.md`. Delegate actuarial pricing, claims development and life contingencies to Common Actuarial; generic probability to Statistics. Retain only demonstrably unique pure numerical compositions with explicit policy inputs. No insurance administration or recognition. Missing canonical APIs block migration; preserve existing interfaces until equivalence is proven.


## Revision 52 — Inventory boundary

Inventory reconciliation prohibits parallel cost-layer engines; preserve specialised costing and delegate generic foundations.

See `reconciliation/INVENTORY-DOMAIN-BOUNDARY.md` (relative to Calculations root). Existing migration inventories remain conditional.


## Revision 53 — Invoicing reconciliation

Invoicing owns document lifecycle and commercial policy; no competing invoice engine. Delegate generic arithmetic and preserve only unique tax compositions.

See `reconciliation/INVOICING-DOMAIN-BOUNDARY.md` for evidence, acceptance tests and migration gates.


## Revision 54 — Liabilities reconciliation

Liability-specific administration remains in Liabilities; six existing modules require conditional reconciliation, not deletion. See `reconciliation/LIABILITIES-DOMAIN-BOUNDARY.md` for gates and evidence.


## Revision 55 — Logistics reconciliation

No new Logistics package; shared optimisation delegates to Common Statistics and shipment costing reuses existing authoritative mathematics. See `reconciliation/LOGISTICS-DOMAIN-BOUNDARY.md`.


## Revision 56 — Maintenance reconciliation

No separate Maintenance package; delegate reusable reliability models and retain only unique pure financial compositions. See `reconciliation/MAINTENANCE-DOMAIN-BOUNDARY.md`.


## Revision 57 — Manufacturing reconciliation

See `reconciliation/MANUFACTURING-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve existing job settlement and equivalent-unit mathematics; Costing owns methodology, Manufacturing owns production evidence. Delegate generic statistics, optimisation, units and monetary arithmetic. Require cost conservation, explicit completion bases, zero-denominator errors and deterministic residuals. Migration conditional on equivalence; no new Manufacturing package.


## Revision 58 — Multimodal reconciliation

See `reconciliation/MULTIMODAL-DOMAIN-BOUNDARY.md` relative to calculations root. Consume validated typed numerical inputs only; recognition confidence is not financial authorisation. Delegate generic calibration, uncertainty, parsing and units to Common. Arithmetic consistency is not authenticity or regulatory compliance. Preserve explicit errors for ambiguous or missing values and deterministic precision. No OCR or recognition engine in Calculations.


## Revision 59 — NPO reconciliation

See `reconciliation/NPO-DOMAIN-BOUNDARY.md` (relative to calculations root). Preserve specialised costing and variance mathematics; delegate generic allocation, ratios, discounting and statistics. SROI composition is conditional on unique responsibility and explicit assumptions. No independent fund balance, spending policy, recognition or consolidation authority. Require exact allocation conservation and explicit invalid denominators; migration conditional on equivalence.


## Revision 60 — Ownership reconciliation

See `reconciliation/OWNERSHIP-DOMAIN-BOUNDARY.md` relative to calculations root. Exact rational interests and Money replace authoritative binary floating point. Preserve unique dilution, settlement, merger and consolidation numerical compositions only after equivalence; delegate generic arithmetic and valuation. Verified ownership/control inputs required; no universal threshold, registry, legal control determination or posting. Cyclic models require explicit semantics and verified convergence.


## Revision 61 — Partnerships
Partnerships: retain only unique pure settlement compositions; delegate generic allocation, valuation and interest. See `reconciliation/PARTNERSHIPS-DOMAIN-BOUNDARY.md`.


## Revision 62 — Payables
Payables: delegate allocation, ageing and interest primitives; retain only unique numerical compositions. See `reconciliation/PAYABLES-DOMAIN-BOUNDARY.md`.


## Revision 63 — Payments
Payments: retain only demonstrably unique pure settlement compositions; delegate generic fee, FX and allocation arithmetic. See `reconciliation/PAYMENTS-DOMAIN-BOUNDARY.md`.


## Revision 64 — Pensions
Reconcile both pension roll-forward implementations into one verified pure numerical authority; delegate actuarial models. See `reconciliation/PENSIONS-DOMAIN-BOUNDARY.md`.


## Revision 65 — Procurement
Procurement: delegate generic bid scoring, discounting and FX; retain only unique cost compositions after owner trace. See `reconciliation/PROCUREMENT-DOMAIN-BOUNDARY.md`.


## Revision 66 — Projects
Projects owns methodology and baselines; retain only unique numerical compositions after owner trace. See `reconciliation/PROJECTS-DOMAIN-BOUNDARY.md`.


## Revision 67 — Public Finance
Public Finance owns fiscal governance; retain only unique numerical compositions after owner trace. See `reconciliation/PUBLIC-FINANCE-DOMAIN-BOUNDARY.md`.


## Revision 68 — Purchases
Purchases owns lifecycle; retain only unique numerical compositions after owner trace. See `reconciliation/PURCHASES-DOMAIN-BOUNDARY.md`.


## Revision 69 — Receivables
Receivables owns obligations; reconcile existing credit-loss and ratio formulas without new package. See `reconciliation/RECEIVABLES-DOMAIN-BOUNDARY.md`.


## Revision 70 — Sales
Sales owns lifecycle; retain only unique numerical compositions after owner trace. See `reconciliation/SALES-DOMAIN-BOUNDARY.md`.


## Revision 71 — Security
Security owns policy decisions; no security calculation package. See `reconciliation/SECURITY-DOMAIN-BOUNDARY.md`.


## Revision 72 — Trade
Trade delegates valuation, duty and landed cost; no new Trade package. See `reconciliation/TRADE-DOMAIN-BOUNDARY.md`.


## Revision 73 — Transport
Transport operational metrics remain domain-owned; no new Transport package. See `reconciliation/TRANSPORT-DOMAIN-BOUNDARY.md`.


## Revision 74 — Workflow boundary

All 49 domain design documents retrieved; Workflow owns routing, quorum and approval policies. No Workflow package. Consolidate all 16 existing packages before approving final file structure.
See `reconciliation/WORKFLOW-DOMAIN-BOUNDARY.md`. OVL-116 and OVL-210 remain open.


## Revision 75 — Advisory disposition
No permanent Advisory mathematical kernel admitted. Preserve existing interfaces and functionality; candidate expansion rejected pending unique ownership evidence. See `reconciliation/ADVISORY-INTERNAL-RECONCILIATION.md` relative to Calculations root. Design-only migration; Common and Domains unchanged.


## Revision 76 — Assurance internal boundary
See `reconciliation/ASSURANCE-INTERNAL-RECONCILIATION.md`. Generic sampling, estimation and confidence bounds delegate to Common Statistics; Audit owns materiality, evidence, method selection and conclusions. Monetary-unit sampling and specialised projection are conditional candidates only; compare Advisory and canonical methods before admission. Preserve existing interfaces and tests until verified migration; no Common changes or finding closure.


## Revision 77 — internal Budgeting reconciliation
Budgeting is a conditional migration candidate; flexible-budget compositions require single-owner comparison with Variance and Cost Accounting. See `reconciliation/BUDGETING-INTERNAL-RECONCILIATION.md`. Migration and numerical equivalence pending.


## Revision 78 controlling capital valuation reconciliation
Delegate DCF, IRR, TVM, returns and appraisal mathematics to canonical Financial Mathematics and Valuation; preserve interfaces and prohibit duplicate fallback algorithms. Finance/Investment own decisions; Equity/Ownership own corporate events; Accounting owns recognition. See reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md for individual path dispositions and numerical vectors. No source migration authorised.


## Revision 79 — Cost Accounting internal reconciliation
Design-level retention supported for pure equivalent units, ABC and job settlement. Other specialist compositions remain conditional. Delegate generic allocation, optimisation, discounting and valuation; reconcile variance, target cost and margin duplicates before migration. Preserve existing interfaces and all features. See reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md. No source migration authorised.


## Revision 80 — Equity Payroll reconciliation
Conditional migration candidate; delegate actuarial, valuation and generic financial mathematics; Payroll, Equity, Ownership, Partnerships, Pensions and Accounting retain domain semantics. Compare pension duplicates and EPS composition before migration. No deletion or Common changes. See `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` relative to Calculations root for 29 path dispositions and acceptance vectors.


## Revision 81 — Group Accounting boundary
Conditional migration candidate. Accounting owns consolidation, recognition and eliminations; Common Valuation owns measurement, Actuarial owns pension models, Financial Mathematics owns reusable allocation and FX arithmetic. Compare duplicate pension, partnership, combination and goodwill paths before migration. Preserve all interfaces until verified parity. See `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` for all 29 path dispositions and numerical vectors. No Common changes or source deletion authorised.


## Revision 82 — IFRS internal boundary
IFRS is a conditional migration candidate. Delegate PV/EIR to Financial Mathematics, valuation to Valuation, actuarial models to Actuarial, credit risk assumptions to Risk; Accounting owns framework selection, recognition and measurement policy. Preserve existing interfaces and compare overlapping measurement formulas before migration. See `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` for individual path dispositions and acceptance vectors. No source migration or finding closure.


## Revision 83 — Market Risk reconciliation
Conditional retention of distinct financial loss compositions only; delegate generic statistics and valuation, preserve interfaces, Risk owns exposure models and Regulatory owns policy. Compare ECL, FX exposure and risk-return contracts before consolidation. See `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` for individual dispositions and acceptance vectors. No source migration authorised.


## Revision 84 — Performance Measures internal boundary
Performance Measures is a conditional migration candidate. Delegate generic ratios, weighting, FX and NRV to canonical Common owners; reconcile profit, throughput and inventory indicators with existing Cost Accounting and Ratios Statements. Analytics owns KPI semantics and interpretation; Accounting owns recognition. Preserve all interfaces until equivalence and consumer migration are verified. See reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md. No source deletion or Common changes authorised.


## Revision 85 — Ratios Statements boundary
Conditional migration only; generic ratios and growth delegate to Financial Mathematics, trend methods to Statistics. Accounting owns statements and consolidation, Reporting presentation, Analytics interpretation, Ledger Core recorded balances. No independent ledger replay or classification. Explicit denominator, period, currency, scope and snapshot; missing distinct from zero; no implicit annualisation. Preserve consumers pending parity. See `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md`.


## Revision 86 — Reporting boundary
Reporting is a conditional migration candidate; no permanent residual approved. Report assembly, XBRL, disclosure and policy remain outside Calculations. Delegate generic sums, ratios and conversions; cross-footing is conditional on uniqueness. ESG methodology belongs to Environmental; project measurement methodology to Projects. Preserve existing interfaces and block migration on missing canonical APIs. See `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` for all 20 path dispositions and numerical vectors. No finding closed.


## Revision 87 — tax boundary
Taxation owns statutory decisions; only unique pure tax compositions over supplied parameters are conditional retention candidates. Delegate generic arithmetic, valuation and allocation. Preserve interfaces pending equivalence; no competing group tax, tax risk or deferred tax engine. See `reconciliation/TAX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No source migration or finding closure authorised.


## Revision 88 — Tax Reporting boundary
Tax Reporting is a conditional migration candidate. Taxation owns statutory determination, Accounting owns current/deferred recognition and reconciliation semantics, Reporting owns XBRL. Delegate reusable ratios, exact arithmetic and dates to canonical Common interfaces. Compare Tax specialist compositions before retaining any numerical residual. Preserve existing interfaces until parity and consumer migration; no fallback, deletion or finding closure. See `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` (Calculations root) for all 20 path dispositions and acceptance vectors.


## Revision 89 — Treasury FX boundary
Conditional retention of unique funding gaps, liquidity buckets, repricing gaps and hedge residual/effectiveness compositions only. Delegate FX, pricing, generic statistics and interest arithmetic; Treasury/Risk/Accounting own policies. See `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` relative to Calculations root. No migration or finding closure authorised.


## Revision 90 — variance reconciliation
Variance is a conditional specialist retention candidate; one canonical owner per decomposition, no parallel labour/material/overhead formulas. Costing and Budgeting own standards and baselines; Common owns generic mathematics. Explicit sign, interaction, units, rounding and conservation contracts required. See `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` relative to Calculations root. All 16 internal package design reviews complete; final consolidation pending. No source migration authorised.


## Revision 91 — Cross-package authority
See `reconciliation/CROSS-PACKAGE-MATHEMATICAL-AUTHORITY.md`. Conditional target only; no source removal until API and consumer parity.

- Material, labour, overhead variance: variance. Costing supplies standards; actual-minus-standard; preserve legacy wrappers.
- Sales price-volume-mix: variance. Explicit interaction convention; reconcile total.
- Equivalent units, ABC, job settlement: cost_accounting. Preserve settle/JobSettlement; quantity and cost conservation.
- Margins, ratios, growth: Common Financial Mathematics. Domain supplies definitions; zero denominator typed undefined.
- NPV, IRR, discounting, effective interest: Common Financial Mathematics. Multiple roots explicit; dated cash flows and zero rate.
- Option and derivative pricing: Common Valuation. Model/version and inputs explicit.
- Forecasting, sampling, regression, quantiles: Common Statistics. Preserve method, weighting and uncertainty.
- Financial VaR/ES composition: market_risk. Delegate quantiles; loss sign and tail convention explicit.
- Credit loss composition: market_risk candidate. Risk supplies PD/LGD/EAD; Valuation measurement; Accounting recognition.
- FX observations and conversion: Common Market Data / Financial Mathematics. No missing-rate unity; quote direction and snapshot.
- Liquidity ladder, funding gap, residual hedge: treasury_fx. Treasury supplies cash eligibility, maturity and scenario.
- Pension models: Common Actuarial. Accounting roll-forward policy; preserve both interfaces until parity.
- Partnership allocations and dilution: Common allocation / Ownership / Partnerships. Rights and entitlements supplied; no inferred control.
- Progressive bands, compound VAT: tax. Taxation supplies rules, order and rounding; no statutory defaults.
- Tax provisions, deferred tax, group tax: Taxation / Accounting. Delegate tax arithmetic; no recognition in Calculations.
- Consolidation, goodwill, interim, segments: Accounting / Reporting. No independent balances or policy; delegate arithmetic.
- NRV, impairment, fair value: Common Valuation / Accounting. Measurement vs recognition distinct.
- XBRL and report construction: Reporting. No serialization or taxonomy engine in Calculations.
- ESG factors and physical measures: Environmental / Common Units. Factor version and dimensions explicit.
- Audit-specific sampling and projection: Audit / Common Statistics. Specialised residual candidate only if no equivalent API.


## Revision 92 — Capability interface inventory
See `reconciliation/CAPABILITY-PUBLIC-API-INVENTORY.md` relative to the Calculations root. Proposed contracts are not verified Rust signatures. Preserve all legacy capabilities pending canonical API and consumer parity evidence.


## Revision 93 — Conditional target directory architecture

See `reconciliation/TARGET-DIRECTORY-ARCHITECTURE.md` (relative to calculations root) for the proposed file-level structure. Earlier trees remain migration evidence; no deletion or source change authorised. 


## Revision 94 — Numerical and dependency contracts

See `reconciliation/DEPENDENCY-NUMERICAL-CONTRACTS.md` relative to Calculations root for all 21 operation contracts, formulas, preconditions and acceptance vectors. These supersede conflicting proposed numerical contracts; historical evidence remains preserved. No source migration authorised.


## Revision 95 migration gate
See `reconciliation/FEATURE-PRESERVING-MIGRATION.md` for 397 unique path records. No deletion or relocation until symbol-level destination, parity, consumer builds and approval are established. Proposed-only paths are not legacy implementations. Missing canonical APIs block migration.


## Revision 96 - individual findings
OVL-001 through OVL-030 have individual design dispositions and acceptance vectors in `reconciliation/FINDINGS-001-030.md`. All remain open. No external crate changes authorised.


## Revision 97 — Findings 031–060
See `reconciliation/FINDINGS-031-060.md` for individual original requirements, ownership, numerical tests and migration gates. Cumulative design review: 60/300; formally closed: 0. Common and Domains remain frozen.


### Revision 98 — OVL-061–090
See `reconciliation/FINDINGS-061-090.md` for individual decisions and acceptance gates. Protect target costing, inventory costing, assurance sampling and R&D credit arithmetic pending canonical equivalence. No ledger authority, independent FX table or statutory policy. 90 findings individually reviewed; none closed.


## Revision 99 — OVL-091–120
120/300 findings individually reviewed at design level; zero closed. See `reconciliation/FINDINGS-091-120.md`. OVL-116 requires canonical delegation across all consumers; missing APIs block migration. Runtime, Application, Ledger Services and platform authority remain external. No source changes authorised.


## Revision 100 reconciliation
OVL-121 through OVL-150 individually reviewed in reconciliation/FINDINGS-121-150.md. Exact Money and wire parity required; no infrastructure or security authority. Goodwill allocation and contractual cash-flow tests protected pending migration; scenario-weighted ECL composition candidate in Market Risk. All findings remain open.


## Revision 101 — findings 151–180
See `reconciliation/FINDINGS-151-180.md` for individual original requirements, decisions and acceptance gates. 180/300 design reviews; zero closures. Fair value and effective interest delegate to Common; provision, revenue and deferred tax recognition remain Accounting responsibilities. Protect existing specialised allocation and estimation until equivalence. No storage, writer, identity or runtime exceptions for Calculations. Resolved graph and numerical tests remain unverified.


## Revision 102 reconciliation
OVL-181–210 individually reviewed in reconciliation/FINDINGS-181-210.md. Preserve Banking rate authority under existing ADR; Common Market Data observations and Financial Mathematics conversion are distinct. No silent precision coercion, period closure prerequisite, or industry thresholds. Independent Rust vectors and separate dependency safety review required. Canonical index keys do not authorise physical path renaming. All findings remain open.


## Revision 103 — OVL-211–240
See `reconciliation/FINDINGS-211-240.md` for 30 individual indirect reviews. Calculations excludes commitment, receipt, reversal, draft, account and period lifecycle authority. Cash-gap composition uses supplied operands only; depreciation and prepayment arithmetic delegate to canonical Common APIs. No findings closed; 240/300 design-reviewed.


## Revision 104 — Findings OVL-241–270
See `reconciliation/FINDINGS-241-270.md` for 30 individual dispositions and acceptance gates. 270/300 individually reviewed; zero formally closed. Preserve exact Money, explicit allocation residuals, complete supplied populations and checked integer arithmetic. Calendar and Financial Mathematics remain canonical; no restoration, depreciation lifecycle, replication, persistence, tenancy or commitment authority enters Calculations. All migration gates remain pending.


## Revision 105 — final individual findings batch
OVL-271–300 individually reviewed in reconciliation/FINDINGS-271-300.md. All 300 design reviews now recorded across ten batches; zero formally closed. Preserve complete numerical populations, typed errors, immutable inputs, explicit resource budgets and feature-preserving migration. No database, security, tenancy or runtime authority enters Calculations. Final master conflict review and implementation readiness assessment remain pending.


## Revision 106 controlling consolidation
See `reconciliation/MASTER-ARCHITECTURE-CONSOLIDATION.md` (relative to Calculations root) for conflict precedence, protected residuals and migration sequencing. Five conditional retention candidates; 80 proposed files (19/18/14/16/13 for cost_accounting/variance/market_risk/treasury_fx/tax), 21 proposed operations, 397 migration records, 300 design-reviewed findings, zero closed. No source changes or deletion authorised.


## Revision 107 readiness decision
See reconciliation/IMPLEMENTATION-READINESS-ASSESSMENT.md (relative to Calculations root). Design assessment complete; implementation and release gates remain blocked pending source, canonical API, numerical tests, consumer and rollback evidence. All 300 findings remain open. No retirement authorised.


## Revision 108 source evidence
See reconciliation/SOURCE-RECONCILIATION-108.md for the newer pinned source baseline and partial inventory. Design decisions remain conditional.


## Revision 109 source evidence
Complete pinned inventory and all 16 manifests reviewed; see reconciliation/SOURCE-RECONCILIATION-109.md. Source bodies and transitive dependencies remain unverified. Preserve existing cross-package dependencies until verified migration.


## Revision 110 source evidence
See reconciliation/SOURCE-RECONCILIATION-110.md. Advisory initial chunks reviewed; all seven reads remain incomplete. No migration authorised.


## Revision 111 source evidence
See reconciliation/SOURCE-RECONCILIATION-111.md. Advisory contracts source reached EOF; six files remain partial. Existing interfaces protected; no implementation or closure claim.


## Revision 112 source evidence
See reconciliation/SOURCE-RECONCILIATION-112.md for Advisory continuation, covariance, ratio, vesting, sampling and covenant corrections. Existing implementations remain protected.


Revision 113: see reconciliation/SOURCE-RECONCILIATION-113.md for pinned Advisory evidence and proposed acceptance gates. No implementation approval implied.


Revision 114: see reconciliation/SOURCE-RECONCILIATION-114.md for Advisory source evidence and unexecuted acceptance gates. Existing migration protections remain in force.


## Revision 115 source evidence

See `reconciliation/SOURCE-RECONCILIATION-115.md`. Six Advisory files through EOF; studies continuation 18437. Repricing conservation, audit evidence sufficiency and signed/gross adjustment distinctions are mandatory migration gates. No source changes or finding closure.


## Revision 116: Advisory source retrieval complete
See reconciliation/SOURCE-RECONCILIATION-116.md. Migration remains conditional; no source changes or tests.


## Revision 117
Assurance source retrieval complete; see reconciliation/SOURCE-RECONCILIATION-117.md for evidence, ownership and acceptance gates. No migration authorised.


## Revision 118 — Budgeting source evidence
See `reconciliation/SOURCE-RECONCILIATION-118.md`. Eight files retrieved to EOF; targeted review outstanding. Preserve exact Money and all interfaces.


## Revision 119 — Budgeting targeted source review

See `reconciliation/SOURCE-RECONCILIATION-119.md` for corrected variance bridge, forecast conservation, explicit model and uncertainty requirements. Existing interfaces remain protected; no implementation or finding closure.


## Revision 120 — Capital Valuation source evidence
See `reconciliation/SOURCE-RECONCILIATION-120.md` (relative to calculations root). All 16 source files retrieved; selected-line review only. Transitional package remains protected. Canonical API and consumer verification outstanding.


## Revision 121 — targeted source reconciliation

See `reconciliation/SOURCE-RECONCILIATION-121.md` for verified IRR, capital budgeting, merger and queued inventory corrections. Canonical delegation and migration remain gated; no source removal authorized.


## Revision 122 source evidence

See `reconciliation/SOURCE-RECONCILIATION-122.md` (relative to Calculations root). Canonical delegation and feature-preserving migration gates remain mandatory.


## Revision 123

Three-package source retrieval complete (42/42); cumulative 78/179. See reconciliation/SOURCE-RECONCILIATION-123.md for targeted findings and migration safeguards. No finding closed.


## Revision 124
Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Context: `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Seven files retrieved to EOF; selected implementation lines examined, not exhaustive semantic review. Previous 30-file attempt did not return a completed result. No cause established. Group Accounting 3/11, IFRS 2/9, Reporting 2/10; cumulative 85/179. Remaining in this group: 23. No finding closed, no Rust tests or repository changes. All existing interfaces protected until verified migration. Common and Domains unchanged.
See reconciliation/SOURCE-RECONCILIATION-124.md for evidence and acceptance gates.


## Revision 125 — targeted source reconciliation

Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Eight files retrieved through EOF; selected formula lines reviewed, not exhaustive semantic verification. No implementation or tests. Preserve all interfaces until canonical API and consumer migration verified.

### group_accounting

- `group_accounting/src/buyout.rs` (blob `899b7e12e6f901c11c2db666f02c70ca5bb1530c`): Duplicate buyout/goodwill with Equity Payroll; zero total share requires typed validation.
- `group_accounting/src/combination.rs` (blob `bc794d3c822b38c0acc8dc7467bdc75df08c947e`): Acquisition and goodwill recognition overlap business_combination; Accounting owns recognition.
- `group_accounting/src/divestiture.rs` (blob `a18593b54ffcfd17229055ae062825c8f0015641`): Separate disposal arithmetic from Accounting treatment; preserve wire compatibility.
- `group_accounting/src/partnership.rs` (blob `90f90965c26fdcfa97085e52c1286d58759eb005`): Zero sum shares defaults to equal weights; require supplied agreement and exact allocation.

### ifrs

- `ifrs/src/lease_management.rs` (blob `78deda27cdf28e680d18e591bdd06f357d2246e3`): Fixed 20% liability allocation and 70% payment principal; missing/invalid amounts become zero. Delegate schedule arithmetic to Financial Math and Calendar; Accounting owns recognition. Fixture opening 10000, periodic rate .01, payment 1000: interest 100, principal 900, closing 9100.

### reporting

- `reporting/src/annual.rs` (blob `39ab84c48f379dfe73038054a694714a259632ae`): Annual report construction belongs to Reporting.
- `reporting/src/documents.rs` (blob `1a19d03fa390860bda89553f746a5072b5e8e886`): Document generation belongs to Documents; numeric parsing fallback and line tax arithmetic require typed inputs and supplied tax rules.
- `reporting/src/esg.rs` (blob `527897415fcb92c24903603d7bf4cb9d391a6e22`): Missing observations and targets default to zero; require explicit units and missingness.

Retrieval: Group Accounting 7/11, IFRS 3/9, Reporting 5/10; overall 93/179. Findings closed 0/300. Common, Domains and Ledger Core unchanged.


# Source reconciliation 126

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Persistent context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Eight files retrieved through EOF using automatic pagination; selected implementation lines inspected, not exhaustive review. No tests executed or findings closed.

## Group Accounting
- consolidation.rs (cca1fc8106b0b4c21c4784b2cc164b4a22e619aa): ownership-weighted revenue and profit, average NCI percentage. For controlled subsidiaries under full consolidation use full balances before eliminations and individual NCI attribution. Parent revenue 1000, subsidiaries 500 and 300, ownership 80% and 60%: full revenue 1800 before eliminations, not 1580. Subsidiary profits 100 and 50: NCI 20+20=40. Accounting determines scope and adjustments.
- consolidation_views.rs (f696cedf383719864340706fa593e6d91e710d11): fixed consideration base 6000000 and NCI base 1500000, FX fallback 1.0, positive goodwill floor. Require actual evidence, signed residual and explicit recognition outside Calculations. Market Data and Financial Math canonical FX; missing rate typed error.
- lib.rs (a191d4d5b67af3422eff550358d8f05eac8ceb0c) and tests.rs (75b7c8ee406bcf48ea5990696075a17716002a5b): retrieved, detailed interface and test review pending. Preserve both.

## IFRS
- interim.rs (19f9ff01d831183a91bb2d4ec722dc3612316101): fixed period revenue, tax 25%, liabilities 60% of assets, assets eight times revenue, YTD profit 12% of revenue. No fabricated actuals; explicit simulation inputs only. Accounting and Reporting own statements; Taxation supplies applicable inputs.

## Reporting
- management.rs (d1952773366df64ec3d8c4b1dbb72723612aa1c7): fallback numeric inputs, local ratios and variance status. Delegate generic ratios and variance; preserve missingness and explicit sign convention.
- project_accounting.rs (c126d35a853bb4a07cc2946f08604aa88eb289e7): fixed labour rate 75, missing numbers zero. Supplied rate 12 times 100 hours = 1200, not 7500. Projects and Costing supply evidence, Accounting owns recognition.
- regulatory.rs (a2a520ad78a7f7a1220e0000ee7b48300a5a2fff): missing numeric fields default zero. Regulatory and Reporting own requirements; no invented observations.

## Gates
Preserve existing interfaces and features pending canonical API, independent numerical tests and consumer migration. OVL-059,065,066,069,071,073,116,148,210 remain open. Group Accounting 11/11, IFRS 4/9, Reporting 8/10; overall 101/179 retrieved. 0/300 closed. No changes outside Calculations design archive. Next: IFRS instruments, lease_accounting, revenue, share_based, lib; Reporting analysis and lib.


## Revision 127 — source reconciliation

## Status and gates
Group Accounting 11/11, IFRS 9/9, Reporting 10/10 retrieved; overall 108/179 (60.3%), 71 remaining. OVL-050, 069, 070, 073, 116, 149, 150, 151, 153, 210 remain open; 0/300 closed. IFRS and Reporting remain transitional; preserve every public interface and capability until canonical API, numerical equivalence, consumer migration and independent tests establish safe retirement. No Common, Domains or Ledger Core changes. Next: Market Risk and Treasury FX.

See reconciliation/SOURCE-RECONCILIATION-127.md.


# Source reconciliation 128

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Repository context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Five files retrieved through EOF; selected implementation lines inspected, not exhaustive semantic review. Previous upstream HTTP 503 bypassed. Inventory: Market Risk 9, Treasury FX 18. Overall 113/179 Rust files retrieved; 0/300 findings closed.

## Market Risk
- credit.rs (39f40233b98489d1b0e9813a9e17be9c75ff5827): composite financial*.7 + qualitative*.3, fixed rating thresholds, lifetime PD constant-hazard conversion with 365-day convention, unexpected loss 2.33*EL, historical PD confidence arithmetic. Risk owns model and calibration; Calendar owns time convention; Statistics owns inference. Retain supplied PD*LGD*EAD composition only if canonical API equivalence warrants it. Validate probabilities, exposure dimensions, horizons, recovery and zero denominators. Fixture .02*.4*100000=800. Unexpected loss is not universally a multiple of EL.
- distress.rs (53b599013f25a102a00080b12e19a1e7ec7357ab): asset and liability denominator guards. Preserve scoring capability pending model equivalence; require explicit model, applicability, missing/undefined ratios, no risk classification policy in Calculations.
- var.rs (e71e2be975a43f066e804dc3ea93e62505ff11d3): weighted volatility multiplied by .85; fixed ES coefficient 2.063 and stress multiples. Replace heuristic diversification with supplied covariance, validated symmetric positive semidefinite matrix and signed exposures; Statistics owns linear algebra and distribution quantiles. Explicit confidence, horizon, distribution and loss sign; distinguish VaR, ES and stress. Two equal weights with volatility .2 each: correlation +1 => .2, 0 => sqrt(.02), -1 => 0; heuristic .17 is not generally valid. Zero net exposure does not imply zero risk. Preserve legacy interfaces pending consumer migration.

## Treasury FX
- fx_rates.rs (0b9923cfd69b2958b0b971ae09b5b03ea7497ee7): local half-up/even rounding, conversion rounded using currency decimal metadata with default 2; formatting and rate lookup. Common Money owns exact rounding, Currency metadata, Market Data observations, Financial Math conversion. Unknown currency/rate explicit errors; same-currency identity only for validated identity. No premature rounding or float-to-money silent fallback. Preserve triangulation and transaction validation compatibility pending equivalence. Fixture EUR100 at supplied USD/EUR1.1 => USD110; missing rate rejected.
- fx_translation.rs (2b65ce40a2afeba6ce642fd2ec2bf200c672c6aa): local closing/average rate multiplication, goodwill translation, exchange difference computed from monetary total times rate difference. Accounting supplies applicable rates and translation methodology; validate complete signed populations and reconciliation residual; do not assume this difference is universally the translation reserve. Exact Money, explicit dates and rate direction.

## Gates
OVL-050,051,058,065,066,069,077,116,150,151,210 remain open. No Rust tests run. No repository, Common, Domains or Ledger Core modifications. Next: remaining 22 files in Market Risk and Treasury FX; detailed body review, canonical APIs and consumer verification outstanding. No deletion authorised.


## Revision 129 source evidence

# Revision 129 — targeted Market Risk and Treasury FX source reconciliation

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Seven files retrieved through EOF via persistent context; selected lines inspected, not exhaustive semantic review. No implementation or tests executed.

| Source relative to calculations | Blob SHA | Evidence and required correction |
|---|---|---|
| market_risk/src/options.rs | 855bef10fe9c56dd3f4c00cdc54f23176bd572d4 | Local Black-Scholes d1, gamma, theta and vega; fixed theta threshold -10000. Delegate pricing and Greeks to Valuation, normal distribution to Statistics; explicit Greek units, expiry and zero-volatility handling; Risk owns thresholds. |
| market_risk/src/regulatory.rs | 17f1d60a9dcf8405b03ffba371359fabff2e620e | Tier1 and total capital ratios use RWA, leverage uses total assets, liquidity uses net loans. Verify denominator definitions against supplied framework; zero denominator undefined; Regulatory owns applicability. |
| market_risk/src/operational.rs | 3faae8a8a2d4e265ec9d12f4e1a04644b1d3940c | max * 2.5 labelled VaR99.9, capital = VaR * beta; invalid inputs zero. No quantile guarantee; supplied model, confidence, horizon and typed errors; Statistics quantiles, Risk/Regulatory methodology. |
| market_risk/src/fraud.rs | 2e27000b31e105cfc077e08e4a73cb8a6c06e0c9 | Fixed score boundaries 70/40; Audit/Risk owns scoring policy, not probability without calibration. |
| treasury_fx/src/liquidity.rs | c4619a27b81ae5e3ae56d01096d4a00ac450396c | net inflows = liabilities * .1, denominator = outflows - inflows * .75, ASF = liabilities * .95, RSF = liquid assets * .5, fixed coverage thresholds. Replace proxies with supplied classified flows and weights; distinguish inflow cap from multiplication; zero denominator typed undefined; Treasury/Risk/Regulatory policy. |
| treasury_fx/src/cash_forecast.rs | 036e1b2fafd6e71d4ea501a5270034539a1e8700 | Chunk ending cash fallback to starting cash, runway conditional on positive burn. Verify empty horizon and period continuity; no fabricated flows; explicit no depletion versus unknown; Statistics forecasting, Treasury assumptions, specialist gap composition candidate. |
| treasury_fx/src/forwards.rs | 0ee19b7f632daf0205f445b911e1ca4d88e5e218 | MTM = notional * (contract forward rate - current spot), sensitivity uses TIME_TO_DELIVERY constant. Require direction, currencies, actual maturity, market forward curve and discounting; Valuation owns pricing; Treasury FX retains hedge residual composition only. |

## Acceptance specifications (not executed)
- LCR supplied eligible assets 150000 / supplied net outflows 100000 = 150%; zero outflows must have explicit status, not fabricated ratio.
- Under a supplied 75% inflow cap, outflows 100 and eligible inflows 40 yield net outflows 60, not 70; inflows 90 yield 25. Framework applicability outside Calculations.
- Cash opening 100 + receipts 40 - payments 180 = -40; no missing flows silently zero.
- Option expiry intrinsic value and zero volatility must follow explicit model contract; no division by zero. Preserve Greek units and signed positions.
- Max loss alone cannot identify a 99.9% quantile. Missing model/observations must not produce certified VaR.
- Preserve all existing public wrappers until canonical APIs and consumers verified. No Common, Domains or Ledger Core changes. No retirement authorised.

Progress: 120/179 Rust files retrieved, 59 remaining; Market Risk 7/9, Treasury FX 5/18. All 300 findings remain open. Next: market_risk lib/tests; treasury_fx analytics, cash, credit_derivatives, derivatives, exotics, fx_hedging, hedging_analytics, lib, multi_currency, operations, options, payment_optimization, tests.


## Revision 130 — source evidence

# Source reconciliation 130 — Treasury FX

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Persistent repository context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Six files retrieved through EOF; selected implementation lines inspected, not exhaustive semantic review.

| Source under treasury_fx/src | Blob SHA | Evidence and required design correction |
|---|---|---|
| credit_derivatives.rs | 9440d2e1c9f60cfaeb558917ec4bf6386c5a42ef | EXPECTED_LOSS_RATE constant; missing spread falls back to position spread; require explicit model inputs, distinguish missing observations; delegate pricing to Valuation. |
| exotics.rs | 7109ad754531ae47b67de61f7e26734daed19a6d | Local Black-Scholes and Greeks; reconcile exotic model semantics and expiry/zero-volatility boundary with Valuation; validate spot/strike and observation schedule. |
| hedging_analytics.rs | eb9d37a921e1c4291ad1ecd490865a3fc36045c7 | Fixed .05 interest, .15 hedge cost multiplier, .02 basis-risk threshold; supplied rates, model and policy; distinguish missing budget price from supplied fallback. |
| multi_currency.rs | ef913957c45776be895e5c7d6c98971601de6d53 | fixed_pair_rate, .002 spread, .01 non-USD charge; Market Data observations, Financial Math conversion, Currency metadata, explicit fee schedule. Transaction and hedge lifecycle outside pure calculations. |
| payment_optimization.rs | 3b99e7a4c9a16c6dda399c370fb576949efc1791 | Missing string and integer inputs default empty/zero; validate supplied constraints, preserve numerical optimisation candidate pending equivalence; no execution. |
| options.rs | 51e7d33cd97bbd36fcf8a98419bf62ef940157fa | Local Greeks, theta warning -10000; canonical Valuation and Statistics; explicit Greek units and portfolio aggregation, policy outside. |

Acceptance specifications (not executed): debt 100000 at .08 yields interest 8000; shock +.02 yields 10000 and incremental 2000. Missing rate is an error, not .05. Currency conversion must use supplied rate and fee; zero fee differs from missing fee. Expired option intrinsic value and zero-volatility limits must follow canonical model contract. Signed hedge exposure +100 and -80 yields residual +20; preserve units and exact monetary settlement. Compare option pricing across Market Risk, Treasury FX, exotics and IFRS share-based interfaces before migration. No removal or Common changes authorized.

Progress: Treasury FX 11/18, Market Risk 7/9; overall 126/179 retrieved. Remaining in these packages: market_risk lib/tests; treasury_fx analytics, cash, derivatives, fx_hedging, lib, operations, tests. 0/300 findings formally closed. OVL-048,050,051,058,065,066,069,116,151,210 remain open. Canonical API and consumer verification, exhaustive source review and independent tests outstanding.


## Revision 131 source evidence

# Source reconciliation 131 — Market Risk and Treasury FX

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Repository context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Nine files retrieved to EOF; targeted inspection only. Overall 135/179; Market Risk 9/9; Treasury FX 18/18. No finding closed; no Rust tests executed.

| Source relative to calculations/ | Blob SHA | Requirement |
|---|---|---|
| market_risk/src/lib.rs | e851005b5db0751cb4d79b7a766bcc95b845489f | Preserve exports; detailed consumer review pending. |
| market_risk/src/tests.rs | 53e899be1f8a703464f6765643c73c8f80fed537 | Preserve put-call parity regression; verify canonical pricing equivalence. |
| treasury_fx/src/analytics.rs | 11b1494f27ce809ada9501f0bf6e975aadfbb163 | Preserve analyze_treasury interface; detailed ownership review pending. |
| treasury_fx/src/cash.rs | ba8aaf35fa40b17611a12d67ff424a23e7eaa7ff | Explicit cash threshold instead of default 10000; Calendar owns date arithmetic; Banking/Accounting own reconciliation workflow. |
| treasury_fx/src/derivatives.rs | c58c06fa7b9a1c1e14b57e3e2d351e192ba3a983 | Missing FX must not default to 1; validate OIS versus contractual rate semantics; delegate swaps to Valuation; supplied risk thresholds instead of 1m or 10%. |
| treasury_fx/src/fx_hedging.rs | ea6176bfd54c4f609e609d01337ae084e74444be | Market Data supplies rates; explicit fee model instead of 0.002 or volatility times 0.1; confidence and model parameters explicit; verify potential loss units and factor 100. |
| treasury_fx/src/operations.rs | 81f5ec963ad42395a3beee3dad5e549432d6c916 | Validate missing versus zero monetary input; Treasury owns operations. |
| treasury_fx/src/lib.rs | 2fb690a8709349a85b7c183dec631719e8a5a68e | Preserve exports; consumer verification pending. |
| treasury_fx/src/tests.rs | 641c10c83a4cd16d1c6c5447357ccb374f75b328 | Existing theta quirk versus textbook fixture requires explicit compatibility decision; do not silently change units or convention. |

## Numerical acceptance fixtures
- EUR 100000 at USD/EUR 1.10 = USD 110000; missing rate typed error, not USD 100000. Same currency identity is distinct from missing cross-currency observation.
- Signed exposure +100 and hedge -80 gives residual +20; offset 80% under explicitly supplied convention. Zero exposure ratio undefined.
- Calendar leap-day transition 2024-02-28 + 1 day = 2024-02-29; invalid date explicit error. No local calendar implementation.
- Option parity under zero dividends: C-P=S-K exp(-rT); verify tolerances, expiry, units and theta convention against canonical model.

## Authority and migration gates
Market Risk candidates: loss tail, credit loss, risk weighted exposure compositions. Treasury FX candidates: liquidity, funding, repricing gaps, hedge residual and effectiveness. Common Calendar, Money, Currency, Market Data, Financial Math, Statistics and Valuation remain authoritative. Banking, Accounting, Risk, Treasury and Analytics own workflows and policy. Preserve all interfaces and specialist capabilities until canonical APIs, independent fixtures, consumers and compatibility are verified. OVL-050, 058, 065, 066, 069, 116, 151, 210 remain open. No changes outside Calculations design documents. Next: Performance Measures, Ratios Statements, Tax, Tax Reporting (44 remaining Rust files).


## Revision 132 source evidence
# Source reconciliation 132 — Performance Measures
Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Repository context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Eight files retrieved to EOF; targeted inspection, not exhaustive semantic review.

| Source | Blob SHA | Required design correction |
|---|---|---|
| controls.rs | 9b8b12ca990680945fbcf30bfbac3776e6632fb8 | Audit owns deficiency classification; fixed 5% boundary is policy. Validate sample and exception counts. |
| fx.rs | 312bca9e0d0f4cda64a35d2766563a810533430f | Canonical Market Data and Financial Math; remove fixed 0.002 hedge cost; reconcile Treasury FX duplicate. |
| inventory.rs | 40d3d29c5a45b36d465ceb8affb33968815a8697 | Preserve exact Money and costing methods; reject malformed or absent cost/quantity rather than zero; explicit method and chronology. |
| profit.rs | a02aa8cd154a6cfc450ad20d49e9b8cff50207e4 | Canonical margin and aggregation; validate years and denominator; Taxation supplies tax treatment. |
| realizable.rs | dbeb1ed9ad9290453089ea6afdf46efea6dd78a1 | Common Valuation owns NRV, scrap and residual models; reject invalid money and checked year conversion. |
| scorecard.rs | 1a83ac6e95fa8fc4e3ff82cc07ee6b0dd9cf5d07 | Analytics supplies perspectives, weights and thresholds; no fixed divisor four; undefined zero weight. |
| lib.rs | aa616326dbfc8c4b42f3d4f842d501213f92231e | Preserve exports; detailed consumer review pending. |
| tests.rs | 82fca7b88f2332549a67ad10b495ecbd999680b9 | Preserve tests; detailed test review and execution pending. |

Fixtures: opening 100 x 10 plus purchase 100 x 14, sale 120: FIFO cost 1280 closing 1120; weighted average cost 1440 closing 960; both conserve 2400. Three equally weighted perspective scores 90,80,70 yield 80, not 60. Missing cost differs from zero cost. No recognition, posting or policy in Calculations. Inventory costing remains protected pending canonical API and consumer equivalence; no deletion authorised. OVL-065,066,069,073,079,080,116,210 remain open. Performance Measures 8/8; overall 143/179; 0/300 findings closed. No Rust tests or repository edits.


## Revision 133 — source evidence

# Source reconciliation 133 — Ratios Statements

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Eight files retrieved to EOF through repository context; targeted excerpts inspected, not exhaustive semantic review.

| Source (ratios_statements/src/) | Blob SHA | Evidence and required disposition |
|---|---|---|
| ratios.rs | 8bd9b5e69987b84683bf9163ac6256d2443257ae | EBIT defaults to net income; market cap defaults to equity times three; fixed score thresholds. Require evidence and canonical ratios. |
| ledger_controls.rs | 56c52007f10e830d7c31a0073b83c4589239388f | Coverage ratio zero denominator branches; canonical Financial Math; inspect exact branch semantics before migration. |
| trial_balance.rs | 07550b71da04566028ad604d25b71071bc2c6347 | Missing numeric values default zero; generate/validate/adjusted interfaces. Ledger Core retains authoritative integrity; Accounting owns adjustments; pure residual only. |
| statements.rs | 05029f6df182b533871e4a106ae0cc27dac6398d | Missing statements default empty; fixed health scoring. Accounting and Reporting own preparation; preserve missingness. |
| income_statement.rs | 057e69bafc01095526e1c949adaca6924dbadff9 | Tax computed on positive pretax profit; require authoritative tax treatment, not a universal tax formula. |
| trading_account.rs | 02ea62d83cd14a1c43d031308f21473440b911f6 | Gross profit percentage zero-denominator branch; preserve arithmetic via canonical API. |
| interim_reporting.rs | e2b5e31f6e2c0b3fbb940aa667da739ae15ec975 | Default STANDARD_TAX_RATE; require supplied applicable rate. |
| segment_reporting.rs | 52c97c1d03d1c337e80e09a017f84e01eba4219b | Local rounding, zero denominator branches, generated segment identifiers; Accounting/Reporting own classification and presentation. |

## Acceptance fixtures
- Equity 500000 with absent market cap: unavailable, not 1500000. Missing EBIT remains missing.
- Debits 10000+5000, credits 12000+3000: residual zero, not proof of ledger integrity. Use exact Money; no posting or adjustment authority in Calculations.
- Zero denominator: typed undefined result; no invented ratios. Preserve signed inputs and explicit rounding.
- Missing statutory rate: explicit missing input, not default rate.

## Migration gates
Retain all interfaces until canonical APIs, consumers, exact numerical equivalence and error semantics are verified. No changes to Common, Domains, Ledger Core or repository source. OVL-059, 069, 071, 072, 073, 116, 210 remain open; no Rust tests executed. Ratios Statements remains transitional. Source retrieval 151/179; package 8/16. Next: comparative, consolidation, investor_metrics, lib, management_accounts, management_pack, ratio_analysis, working_capital.


## Revision 134 — source evidence

# Source reconciliation 134 — Ratios Statements

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Repository context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Eight files retrieved to EOF; targeted inspection, not exhaustive semantic review.

| File under ratios_statements/src | Blob SHA | Evidence and design requirement |
|---|---|---|
| comparative.rs | 77e1b1cef492ff9cddeaac78ea3af99c574449f9 | generate_periods uses BASE_REVENUE and fixed 5% increment; synthetic scenarios must be labelled and isolated from actuals. Validate zero baseline, delegate CAGR and variance. |
| consolidation.rs | c0e7e953d78f6bd68315d05da4b080478d8d5187 | Missing revenue 2m, profit 300k, assets 5m, liabilities 2.5m; ownership-weighted revenue/profit and averaged NCI; separate NCI defaults profit 500k equity 2.5m; goodwill bases 6m and 1.5m. Require actual evidence, full balances for controlled entities under full consolidation, per-entity NCI; Accounting owns treatment. |
| investor_metrics.rs | 7edd4b40e7dba4c42ad07faede36e418d2cdac81 | Local DuPont, turnover, CROIC, EVA, EPS; 365-day assumption; Money parse failure zero. Delegate generic math, protect EPS specialist capability until equivalent. |
| lib.rs | f3edc1c6d0a2f3bf43921097db029662ba82cef5 | JSON wrappers include trial balance and management; numeric conversion fallback zero. Preserve signatures pending consumer verification. |
| management_accounts.rs | 04bb38b9a4179d02d7ab46dfe984c485ca38bc88 | Numeric defaults and local ratios; Accounting/Reporting own statements, Common owns arithmetic. |
| management_pack.rs | cbb4a1a2d58d7e56efbe141b50fa4d2d29a2664b | Default revenue 10m, KPI 90/100 thresholds, malformed inputs zero. Explicit scenario inputs and Analytics policy. |
| ratio_analysis.rs | 559627fd846597c894e236bd6f75881e66e4404e | Market cap equity times three, missing peer metrics zero, first exact-match percentile fallback index zero. Common Statistics explicit tie/rank convention and missingness; Market Data observations. |
| working_capital.rs | 3f82e6ca58fd64e7f029a746f34be29f26c786ad | Fixed 365 days in one path, supplied days in another, fixed 60/90 thresholds. Explicit period and denominator convention, supplied financing rates; Finance/Treasury decisions. |

## Verification requirements (not executed)
- Full consolidation before eliminations: parent revenue 1m, controlled subsidiaries 500k and 300k at 80% and 60% ownership: 1.8m, not 1.58m. Subsidiary profit 100k and 50k gives NCI 20k + 20k = 40k assuming proportional attribution and no adjustments.
- Missing subsidiary balances or market cap must remain missing; no synthetic actuals. Explicit simulation only.
- DSO 30, DIO 45, DPO 20 gives CCC 55 days; zero denominator typed undefined; no universal favourable label.
- Preserve all interfaces and tests; no migration or retirement until canonical API, numerical equivalence and consumer verification. Calculations does not own ledger integrity, accounting recognition or reporting.

## Status
Ratios Statements 16/16 retrieved; total 159/179 (88.8%); 14/16 packages retrieved. Tax 11 and Tax Reporting 9 remain. OVL-059, 065, 069, 071, 073, 116, 148, 210 remain open; 0/300 closed. No Rust tests run; no repository edits.

## Revision 135 — Tax source reconciliation

Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. All eleven tax Rust files retrieved to EOF through repository context; targeted inspection only. Overall 170/179 retrieved; 0/300 findings closed.

| Source under tax/src | Blob SHA | Required design correction |
|---|---|---|
| `capital_gains.rs` | `56d4d9d10161ffc913f2d9cad97a57e171a10941` | Preserve capital gains arithmetic; statutory treatment outside. |
| `corporate.rs` | `0348f37436fc0b96e6edc1434f4f3992ae57789e` | Default Zimbabwe brackets and fixed 15% branch; supplied versioned bands, exact arithmetic. |
| `filings.rs` | `1d0b89c57eacc1e5b63dbaa23402785801d8e3a6` | Invalid numeric values become zero; filing policy outside. |
| `group.rs` | `5f95464e6c2f1e79100e8e1ca386f819752eed1a` | Group income times rate; eligibility and consolidation outside. |
| `lib.rs` | `bddcbaf4f2b5979908e85d0b45f60d4783019b32` | Preserve JSON interfaces; reject malformed numeric inputs. |
| `rd_credit.rs` | `7178b496a86ab0f56967bc33186f7639cfebb743` | Preserve regular and alternative credit arithmetic; qualifying costs and method supplied. |
| `returns.rs` | `13723bcdecf4e7f743169a19dbb7055002766b64` | Missing adjustments, deferred tax and credits default zero; Accounting and Taxation own treatment. |
| `risk.rs` | `a5df45fba305c2200909c03bd0e00adf57824e76` | Fixed monetary risk thresholds; Risk policy outside. |
| `service.rs` | `5360444b7392a46d5cf56c3d594f00dbdd5da513` | Integer division 12/number before float conversion; missing income zero; fixed 5% transfer pricing threshold. |
| `statutory.rs` | `e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d` | Net tax divided by four; payment schedule supplied by Taxation and Calendar. |
| `transfer_pricing.rs` | `b7fa7eca3254f93e3465b0ffe9451188eb66b5a9` | Missing comparable price defaults to transaction; fixed 5% threshold; explicit missing evidence. |

Retain progressive bands, inclusive tax and compound tax as provisional specialist candidates. Protect R&D credit and capital gains until canonical equivalence is proven. Taxation owns jurisdiction, eligibility, rates, filing and payment policy; Accounting owns recognition; Risk owns classifications; Common owns exact Money, rounding, generic arithmetic and calendar. No changes to those components. Validate ordered nonoverlapping bands, explicit gaps, open-ended final band, rates and currency; distinguish missing from zero. Use explicit rounding stage and conserve band totals. Fixture: 7000 over seven months annualized proportionally = 12000, not 7000; reject zero period. Illustrative bands 0–10000 at 0%, 10000–20000 at 10%, excess at 20%: 25000 yields 2000. These are not statutory rates. Preserve existing interfaces until consumer migration and independent tests. OVL-061,062,069,078,116,154,210 remain open. No Rust tests executed. Next: nine tax_reporting files.


## Revision 136 — Tax Reporting source evidence

Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Initial HTTP 503; smaller batch retry succeeded. Nine files retrieved to EOF, targeted inspection only.

| Source | Blob SHA | Reconciliation |
|---|---|---|
| `tax_reporting/src/credit.rs` | `f8aacbb0ffe35001785d8ae76105c894b473d13a` | Qualifying expenditure times supplied regular and alternative rates; reconcile with tax/rd_credit; preserve both results and explicit eligibility. |
| `tax_reporting/src/grants.rs` | `7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e` | Recognition belongs to Accounting; preserve numerical allocation over supplied useful life and conditions. |
| `tax_reporting/src/group.rs` | `f41bde113ba8fb8edd45edd74d3f1a809b783dce` | Consolidated income times supplied group rate duplicates tax/group; Taxation determines scope and loss eligibility. |
| `tax_reporting/src/lib.rs` | `6acdb6d3a75ab9407000fffee7f6e7fc5f100df1` | Protect exports until consumer migration. |
| `tax_reporting/src/provision.rs` | `f12a7c50b0287fea7911c65d7784a0e29fe51b80` | Current tax floors taxable income at zero; temporary differences use absolute difference times statutory rate. Verify sign, recovery rate and recognition with Accounting and Taxation; no universal floor. |
| `tax_reporting/src/risk.rs` | `a5d1662bf61ff8c3e89993a8dad5bf4d5b0e74da` | Duplicates tax/risk thresholds 25000,100000,500000 overall and 10000,50000,250000 individual. Risk supplies currency-aware policy; Common supplies probability-weighted arithmetic. |
| `tax_reporting/src/tests.rs` | `db41a7a8782d56fe0d2f99b00c54a33c1990fcfe` | Retrieved to EOF; preserve tests; detailed assertions and execution pending. |
| `tax_reporting/src/vat.rs` | `f3657575a83c2d99f12cfabf636f3b21d87532e6` | Preserve input/output VAT arithmetic; Taxation determines recoverability and return preparation. |
| `tax_reporting/src/xbrl.rs` | `515166d5e1e9c22819026608681c3b5b5666d953` | Reporting owns taxonomy and XBRL generation; preserve compatibility. |

Fixtures: inclusive 1150 at supplied 15% gives net 1000 and tax 150; exclusive 1000 gives gross 1150. Qualified expenditure 1000 at supplied 10% and 15% gives 100 and 150 respectively; eligibility and selection external. Use exact Money, explicit rounding and typed missingness.

179/179 Rust files and 16/16 manifests retrieved across 16 packages; 17 Common and 49 Domain design reviews previously completed. Retrieval is not exhaustive semantic verification. Tax Reporting remains transitional; no deletion authorized. OVL-061,062,069,074,078,116,154,210 remain open; 0/300 closed. Next: cross-package capability and dependency reconciliation, canonical API and consumer verification, independent tests. No Rust or repository changes.


## Revision 137
See `reconciliation/CROSS-PACKAGE-AUTHORITY-137.md` for 15 capability groups and equivalence gates. All ownership provisional; no retirement authorized.


## Revision 138 — Canonical interface gate

# Revision 138 — Canonical interface inventory gate

Common pinned design baseline ba0466dca2a0e33d60f482d6bab25210bc2128e7; repository context inventory complete, 50 entries, three pages. Calculations source baseline differs (77fab4aae4704665ce848f2b9cacdaf500b8b285); re-pin both before implementation.

Financial Math, Valuation, Statistics, Actuarial, Calendar, Market Data and Units directories contain design documents only at this Common baseline. Existing root source includes money.rs, fx.rs, dates.rs, normal.rs, numbers.rs, currencies.rs and lib.rs. File existence is not proof of callable interfaces or numerical equivalence. No individual Common Rust files were read in this revision, consistent with design-only reconciliation.

| Capability | Inventory evidence | Migration gate |
|---|---|---|
| NPV/IRR/discounting/ratios | Financial Math design only | Blocked pending implemented API |
| Derivative pricing/NRV | Valuation design only | Blocked |
| Forecasting/quantiles | Statistics design only; root normal.rs exists | Blocked; verify specific functions |
| Pension models | Actuarial design only | Blocked |
| Money/FX/dates | root source files exist | Candidate; signatures and equivalence unverified |
| Market observations/units | design only | Blocked |

Retain all existing implementations and interfaces until replacement is verified. No Common changes, no local duplicate fallback, no retirement. Verify current same-commit inventory, public exports, feature flags, error/precision contracts, independent fixtures and consumer graph before migration. All 300 findings remain open. No tests run.


## Revision 139 consumer dependency gate
See reconciliation/CONSUMER-DEPENDENCY-GATE-139.md. External consumer search is incomplete; no retirement authorised.


## Revision 140 consumer gate
All sixteen workspace memberships confirmed; external consumers remain unverified. See reconciliation/CONSUMER-WORKSPACE-140.md. No retirement authorised.


# Revision 141 — Consumer inventory and route contracts

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Persistent context `f018f0a5-8b22-4d8b-b913-b227dc797cb0` now contains six pages and 262 entries; inventory incomplete. A larger scan request was rejected as outside the allowed range; retry with eight pages and twenty seconds advanced three pages.

`rust/CALCULATOR-PORT.md` (blob `eb64e4c306b951e2e9d50b3bfb31da532fe904c1`) retrieved to EOF across revisions 140–141. Selected tracker mappings, not verified dispatch code:

| Route | Documented implementation |
|---|---|
| /npv | finance::discounting::quick_npv |
| merger-valuation-value | capital_valuation::merger |
| deal-structuring-structure | capital_valuation::corporate_events |
| kpi-tracking-track | reporting::analysis |
| ifrs-9-classify | ifrs::instruments |
| ifrs-2-calculate | ifrs::share_based |
| ifrs-15-recognize | ifrs::revenue |
| tax-calculate | tax::corporate |

Preserve percentage versus decimal rate semantics, route names, JSON contracts, errors, parity tests, gateway addresses and offline callers. Tracker references `tests/test_unrouted_maths.py`, `rust/apps/api-server/tests/parity` and `scripts/gateway_addresses.py`; actual files and execution remain unverified. Historical tracker references are not proof of current dispatch or runtime behaviour. NPV fixture: outlay 100, receipt 110, percentage input 10, decimal rate 0.10, NPV zero before rounding. Do not silently reinterpret rates.

## Manifest candidates discovered

- rust/apps/api-server/Cargo.toml
- rust/apps/local-runtime/Cargo.toml
- rust/apps/store-move/Cargo.toml
- rust/apps/sync-server/Cargo.toml
- rust/apps/worker/Cargo.toml
- rust/crates/adapters/database/Cargo.toml
- rust/crates/adapters/gateway/Cargo.toml

These are candidates only; inspect dependency declarations, aliases, features and actual call sites before assigning consumer edges. Continue inventory from saved context, then inspect dispatch and lockfile. No retirement authorised, no code changes, no tests executed, 0/300 findings closed. All existing interfaces remain protected.


## TRUST design upgrade: implementation handoff

Vimbai Common owns exact value and unit semantics. Calculations remains consumer-independent and pure; no calculation result establishes ledger posting, payment or policy approval.

See [repository adoption and verification](../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 100 reconciliation.** Keep existing response shapes and scalar semantics until versioned replacement qualifies independently. Placeholder forecasts or fixed FX are not authoritative evidence. See [xtask companion coverage](../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

**Batch 099 reconciliation.** Keep existing response shapes and scalar semantics until versioned replacement qualifies independently. Placeholder forecasts or fixed FX are not authoritative evidence. See [xtask companion coverage](../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

**Batch 098 reconciliation.** Keep existing response shapes and scalar semantics until versioned replacement qualifies independently. Placeholder forecasts or fixed FX are not authoritative evidence. See [xtask companion coverage](../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

**Batch 097 reconciliation.** Keep existing response shapes and scalar semantics until versioned replacement qualifies independently. Placeholder forecasts or fixed FX are not authoritative evidence. See [xtask companion coverage](../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

**Batch 096 reconciliation.** Keep existing response shapes and scalar semantics until versioned replacement qualifies independently. Placeholder forecasts or fixed FX are not authoritative evidence. See [xtask companion coverage](../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

**Batch 082 implementation handoff reconciliation.** Exact frozen shares sum to recognized merchant cost; payer self-share does not create a settlement. See [operation contracts](../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Allocate exact minor units with pinned deterministic earliest-period remainder in the synthetic USD profile. See [operation contracts](../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 078 implementation handoff reconciliation.** Reduce immutable exact inputs only; blocked currency conversion does not erase native balances. See [operation contracts](../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 103 reconciliation.** Preserve legacy float and synthetic results; require scoped exact input, budget, method revision and explicit rounding for qualified calculations. See [depth review](../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md).

**Batch 115 reconciliation.** Separate illustrative payroll, pension and tax defaults from explicitly scoped qualified policy and pure exact candidate evidence. See [depth review](../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md).

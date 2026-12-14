# Revision 92 — Capability and public interface inventory

Design-level inventory, not extracted Rust symbols. All names below are proposed contracts, not verified existing APIs. No migration or deletion is authorised. Preserve every legacy signature until consumers and parity are verified. Common and Domains remain unchanged.

## Candidate public contracts

| Package | Proposed operation | Required inputs | Result |
|---|---|---|---|
| cost_accounting | `equivalent_units` | completed quantity, WIP quantity, completion fractions, method | equivalent quantities by cost element |
| cost_accounting | `activity_allocation` | cost pools, driver quantities, explicit residual policy | allocated costs and residual |
| cost_accounting | `job_settlement` | supplied job cost components | settlement total and reconciliation |
| cost_accounting | `joint_cost_allocation` | joint cost, supplied weights | allocated costs |
| cost_accounting | `overhead_absorption` | cost pool, capacity and activity | rate and absorbed amount |
| variance | `material_decomposition` | actual and standard quantities and prices | price, usage, total |
| variance | `labour_decomposition` | actual and standard hours and rates | rate, efficiency, total |
| variance | `overhead_decomposition` | actual, budget, absorbed amounts | expenditure, volume, total |
| variance | `sales_decomposition` | actual and baseline prices and quantities, convention | price, volume, interaction, total |
| variance | `mix_yield_decomposition` | actual mix, standard mix, yield basis | mix and yield effects |
| market_risk | `loss_tail_composition` | loss observations, weights, confidence, quantile convention | VaR and expected shortfall |
| market_risk | `credit_loss_composition` | supplied exposure, probability, severity, scenario weights | weighted loss |
| market_risk | `risk_weighted_exposure` | exposures and supplied weights | weighted exposure |
| treasury_fx | `liquidity_gap` | dated cash flows, supplied buckets, available cash | bucket and cumulative gaps |
| treasury_fx | `funding_gap` | liquidity gap, supplied funding availability | residual shortfall |
| treasury_fx | `hedge_residual` | aligned signed exposures and hedges | residual exposure |
| treasury_fx | `hedge_effectiveness` | aligned changes, supplied method | numerical offset measure |
| treasury_fx | `repricing_gap` | dated repricing assets and liabilities, buckets | bucket gaps |
| tax | `progressive_bands` | taxable base, ordered bands and rates | band amounts and total |
| tax | `inclusive_tax` | gross amount, supplied rate and rounding | base and tax |
| tax | `compound_tax` | base, ordered supplied rates and dependency rules | component taxes and gross |

All operations are deterministic, checked, side-effect-free and use authoritative Common types. Monetary values retain currency and explicit rounding; quantities retain units; rates and probabilities are validated; missing inputs and undefined denominators produce typed errors. No I/O, policy selection, posting or implicit market data. Approximate risk estimates carry method and precision metadata. Delegate generic arithmetic, statistics, valuation and date handling; absence of canonical API blocks migration. Preserve settle/JobSettlement compatibility; exact signatures require source audit.

## Complete design path inventory

Each row inherits its prior provisional disposition. A path is not proof of a public symbol. Before migration record actual signature, visibility, feature flags, callers, error and rounding semantics, destination symbol, differential vectors and consumer build evidence. All these evidence fields remain pending.

| Path | Prior disposition | Evidence document |
|---|---|---|
| `capital_valuation/Cargo.toml` | Preserve manifest | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/lib.rs` | Compatibility facade | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/acquisition_financing.rs` | Finance / Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/allocation.rs` | Financial Mathematics / Statistics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/appraisal.rs` | Finance / Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/capital_budgeting.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/capital_returns.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/corporate_events.rs` | Equity / Ownership | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/dcf.rs` | Valuation / Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/growth.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/irr.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/merger.rs` | Valuation / Equity / Accounting | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/payback.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/queued.rs` | Runtime | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/risk_return.rs` | Risk / Financial Mathematics / Statistics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/time_value.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/valuation.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/enterprise/mod.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/enterprise/free_cash_flow.rs` | Valuation / Finance | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/enterprise/terminal_value.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/enterprise/adjusted_present_value.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/enterprise/comparable_companies.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/securities/mod.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/securities/equity.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/securities/bonds.rs` | Valuation / Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/securities/preferred_shares.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/securities/convertible_instruments.rs` | Valuation / Financial Instruments | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/investment_appraisal/mod.rs` | Finance / Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/investment_appraisal/profitability_index.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/investment_appraisal/modified_irr.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/investment_appraisal/equivalent_annual_cost.rs` | Financial Mathematics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/investment_appraisal/capital_rationing.rs` | Finance / Statistics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/uncertainty/mod.rs` | Valuation / Statistics | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/uncertainty/sensitivity.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/src/uncertainty/scenario_valuation.rs` | Valuation | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/tests/valuation_vectors.rs` | Preserve valuation vectors | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/tests/multiple_irr_roots.rs` | Preserve solver vectors | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `capital_valuation/tests/precision.rs` | Preserve precision vectors | `reconciliation/CAPITAL-VALUATION-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/Cargo.toml` | Preserve manifest | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/lib.rs` | Pure public interface | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/absorption.rs` | Specialist absorption | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/activity_based.rs` | Strengthen existing ABC | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/actual_cost.rs` | Pure cost composition | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/budgeted_cost.rs` | Compare Budgeting | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/cost_accounting_core.rs` | Unique numerical primitives only | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/cost_centre.rs` | Costing owns objects; allocation only | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/cost_of_capital.rs` | Delegate Financial Mathematics | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/equivalent_units.rs` | Retain authoritative equivalent units | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/job_costing.rs` | Preserve settle and JobSettlement | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/labour_variance.rs` | Consolidate Variance | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/lifecycle.rs` | Delegate discounting; unique composition only | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/limiting_factor.rs` | Delegate optimisation Statistics | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/make_or_buy.rs` | Numerical comparison only | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/margin_safety.rs` | Compare Performance Measures | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/marginal.rs` | Contribution mathematics | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/material_variance.rs` | Consolidate Variance | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/order_acceptance.rs` | Relocate decision; preserve numerical comparison | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/overhead.rs` | Consolidate overhead formulas | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/overhead_apportionment.rs` | Specialist allocation composition | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/overhead_variance.rs` | Consolidate Variance | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/prime_cost.rs` | Pure cost composition | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/standard_cost.rs` | Pure arithmetic; supplied standards | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/target_cost.rs` | Compare target_costing | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/target_costing.rs` | One target cost implementation | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/throughput.rs` | Specialist throughput | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/total_production_cost.rs` | Pure production cost composition | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/wire.rs` | Compatibility; canonical encoding | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/process_costing/mod.rs` | Candidate process facade | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/process_costing/fifo.rs` | FIFO process equivalent units, not inventory FIFO | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/process_costing/weighted_average.rs` | Weighted average process equivalent units | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/process_costing/normal_loss.rs` | Supplied normal loss method | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/process_costing/abnormal_loss.rs` | Supplied abnormal loss method | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/joint_products/mod.rs` | Candidate joint cost facade | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/joint_products/physical_units.rs` | Physical weights via Units and allocation | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/joint_products/sales_value.rs` | Supplied sales values and allocation | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/joint_products/net_realizable_value.rs` | Supplied NRV from Valuation; allocation only | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/capacity/mod.rs` | Candidate capacity facade | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/capacity/idle_capacity.rs` | Idle capacity arithmetic | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/capacity/practical_capacity.rs` | Supplied practical capacity arithmetic | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/optimization/mod.rs` | No generic solver facade | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/optimization/product_mix.rs` | Specialist formulation; Statistics solver | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/optimization/constraint_models.rs` | Constraints supplied; Statistics solver | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/src/optimization/relevant_cost.rs` | Numerical relevant cost comparison only | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/tests/allocation_conservation.rs` | Conservation tests | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/tests/process_costing.rs` | Process cost tests | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `cost_accounting/tests/variance_consistency.rs` | Cross-package variance parity tests | `reconciliation/COST-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `Cargo.toml` | Preserve until consumer migration | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/lib.rs` | Compatibility interface | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/eps.rs` | Accounting methodology; unique pure EPS composition candidate | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/partnership.rs` | Partnerships; canonical allocation | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/partnership_changes.rs` | Partnerships and Ownership | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/partnership_closure.rs` | Partnerships and Accounting | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/payroll.rs` | Payroll | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/payroll_accounting.rs` | Accounting and Payroll | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/pension.rs` | Common Actuarial, Pensions and Accounting; compare group_accounting pension | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/share_capital.rs` | Equity and Ownership | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/share_registry.rs` | Ownership | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/remuneration/mod.rs` | Payroll | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/remuneration/gross_to_net.rs` | Payroll and Taxation | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/remuneration/net_to_gross.rs` | Payroll; canonical solver, explicit discontinuities and nonunique roots | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/remuneration/overtime.rs` | Payroll; supplied eligibility and rate | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/remuneration/prorating.rs` | Payroll and Calendar | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/remuneration/benefits_valuation.rs` | Valuation and Actuarial | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/equity/mod.rs` | Equity | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/equity/dilution.rs` | Equity and Financial Mathematics | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/equity/rights_issue.rs` | Equity and Valuation | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/equity/bonus_issue.rs` | Equity and Ownership | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/equity/dividend_allocation.rs` | Equity and Financial Mathematics | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/retirement/mod.rs` | Pensions | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/retirement/contributions.rs` | Pensions and Payroll | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/retirement/projected_benefits.rs` | Actuarial | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `src/retirement/funding_ratio.rs` | Pensions; canonical ratio arithmetic | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `tests/payroll_vectors.rs` | Preserve regression tests | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `tests/equity_vectors.rs` | Preserve regression tests | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `tests/pension_consistency.rs` | Preserve cross-package equivalence tests | `reconciliation/EQUITY-PAYROLL-INTERNAL-RECONCILIATION.md` |
| `group_accounting/Cargo.toml` | Preserve manifest | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/lib.rs` | Compatibility facade | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/business_combination.rs` | Accounting / Valuation | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/buyout.rs` | Equity / Ownership / Valuation | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/combination.rs` | Accounting; compare business_combination | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/consolidation.rs` | Accounting; delegate arithmetic | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/consolidation_views.rs` | Accounting / Reporting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/divestiture.rs` | Accounting / Equity | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/impairment.rs` | Accounting / Valuation | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/partnership.rs` | Partnerships; compare equity_payroll | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/pension.rs` | Actuarial; compare equity_payroll | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/tests.rs` | Preserve tests | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/acquisition/mod.rs` | Accounting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/acquisition/goodwill.rs` | Accounting; exact arithmetic | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/acquisition/purchase_price_allocation.rs` | Accounting / Valuation | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/acquisition/non_controlling_interest.rs` | Accounting / Ownership | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/acquisition/contingent_consideration.rs` | Valuation / Accounting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/elimination/mod.rs` | Accounting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/elimination/intercompany_balances.rs` | Accounting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/elimination/intercompany_profit.rs` | Accounting / Costing | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/elimination/dividends.rs` | Accounting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/ownership_changes/mod.rs` | Accounting / Ownership | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/ownership_changes/step_acquisition.rs` | Accounting / Valuation | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/ownership_changes/loss_of_control.rs` | Accounting / Ownership | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/equity_method/mod.rs` | Accounting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/equity_method/associates.rs` | Accounting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/src/equity_method/joint_ventures.rs` | Accounting | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/tests/consolidation_vectors.rs` | Preserve tests | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `group_accounting/tests/elimination_conservation.rs` | Preserve conservation tests | `reconciliation/GROUP-ACCOUNTING-INTERNAL-RECONCILIATION.md` |
| `ifrs/Cargo.toml` | Preserve manifest | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/lib.rs` | Compatibility facade | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/instruments.rs` | Financial Instruments / Valuation / Accounting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/interim.rs` | Accounting / Reporting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/lease_accounting.rs` | Accounting; delegate PV | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/lease_management.rs` | Contracts / Accounting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/provisions.rs` | Accounting / Valuation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/revenue.rs` | Accounting; delegate allocation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/segments.rs` | Accounting / Reporting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/share_based.rs` | Accounting / Valuation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/financial_instruments/mod.rs` | Compatibility or relocation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/financial_instruments/amortized_cost.rs` | Financial Mathematics / Accounting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/financial_instruments/effective_interest.rs` | Financial Mathematics | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/financial_instruments/expected_credit_loss.rs` | Risk / Valuation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/financial_instruments/modification.rs` | Contracts / Accounting / Valuation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/leases/mod.rs` | Compatibility or relocation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/leases/present_value.rs` | Financial Mathematics | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/leases/remeasurement.rs` | Accounting / Valuation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/leases/modifications.rs` | Contracts / Accounting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/revenue_measurement/mod.rs` | Accounting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/revenue_measurement/transaction_price.rs` | Accounting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/revenue_measurement/variable_consideration.rs` | Accounting / Financial Mathematics | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/revenue_measurement/allocation.rs` | Financial Mathematics | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/insurance_measurement/mod.rs` | Accounting / Actuarial | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/insurance_measurement/fulfilment_cash_flows.rs` | Actuarial / Valuation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/insurance_measurement/contractual_service_margin.rs` | Accounting; specialist composition candidate | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/insurance_measurement/risk_adjustment.rs` | Actuarial / Valuation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/measurement/mod.rs` | Compatibility or relocation | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/measurement/recoverable_amount.rs` | Valuation / Accounting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/measurement/hyperinflation.rs` | Financial Mathematics / Accounting | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/src/measurement/decommissioning.rs` | Valuation / Financial Mathematics | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/tests/measurement_vectors.rs` | Preserve numerical regression tests | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `ifrs/tests/standards_versioning.rs` | Preserve framework compatibility tests | `reconciliation/IFRS-INTERNAL-RECONCILIATION.md` |
| `Cargo.toml` | Compatibility manifest | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/lib.rs` | Pure interface | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/credit.rs` | Specialist loss composition candidate; Risk supplies exposures | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/distress.rs` | Specialist score candidate; Risk supplies coefficients and interpretation | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/fraud.rs` | Risk/Audit/Intelligence; Statistics algorithms | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/operational.rs` | Risk; Statistics distributions | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/options.rs` | Common Valuation | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/regulatory.rs` | Parameterised arithmetic only; Regulatory rules | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/var.rs` | Specialist loss composition candidate; Statistics quantiles | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `src/tests.rs` | Preserve regression tests | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `market/mod.rs` | Conditional specialist interface | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `market/historical_var.rs` | Loss composition; Statistics quantile | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `market/parametric_var.rs` | Loss composition; Statistics distribution | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `market/expected_shortfall.rs` | Tail loss composition; Statistics tail estimator | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `market/factor_exposure.rs` | Risk/Statistics | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `credit/probability_of_default.rs` | Risk/Statistics | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `credit/loss_given_default.rs` | Risk/Valuation | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `credit/exposure_at_default.rs` | Risk/Financial Instruments | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `credit/migration_matrix.rs` | Risk/Statistics | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `stress_testing/mod.rs` | Risk | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `stress_testing/historical.rs` | Risk/Market Data | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `stress_testing/hypothetical.rs` | Risk/Valuation | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `stress_testing/reverse_stress.rs` | Risk/Statistics | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `concentration/mod.rs` | Risk | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `concentration/counterparty.rs` | Risk; delegate aggregation | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `concentration/sector.rs` | Risk/Classification | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `validation/mod.rs` | Risk | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `validation/backtesting.rs` | Risk/Statistics | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `validation/calibration.rs` | Statistics/Valuation | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `tests/risk_vectors.rs` | Preserve | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `tests/stress_scenarios.rs` | Preserve | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `tests/statistical_accuracy.rs` | Preserve | `reconciliation/MARKET-RISK-INTERNAL-RECONCILIATION.md` |
| `Cargo.toml` | Preserve until migration | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/lib.rs` | Compatibility interface | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/controls.rs` | Audit/Compliance/Analytics policy; no control decisions in mathematics | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/fx.rs` | Financial Mathematics; Treasury FX unique exposure only | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/inventory.rs` | Inventory/Costing/Analytics; generic ratios delegate | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/profit.rs` | Cost Accounting unique composition; generic ratios delegate | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/realizable.rs` | Valuation NRV; Accounting recognition | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/scorecard.rs` | Analytics KPI definitions; Statistics weighting | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/tests.rs` | Preserve regression coverage | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/profitability/mod.rs` | Conditional interface | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/profitability/economic_value_added.rs` | Finance supplies NOPAT, capital and rate; Financial Mathematics arithmetic | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/profitability/residual_income.rs` | Finance supplies income and capital charge | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/profitability/return_on_capital.rs` | Financial Mathematics ratio; Analytics defines basis | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/productivity/mod.rs` | Analytics | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/productivity/labour.rs` | Analytics/HR; explicit hours and output units | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/productivity/capital.rs` | Analytics/Finance | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/productivity/resource_efficiency.rs` | Analytics/Units | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/operational/mod.rs` | Operational domains | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/operational/utilization.rs` | Analytics/domain; explicit capacity basis | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/operational/throughput.rs` | Compare Cost Accounting throughput; Manufacturing owns observations | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `src/operational/efficiency.rs` | Analytics/domain; explicit benchmark | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `tests/measure_vectors.rs` | Preserve vectors | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `tests/dimensional_consistency.rs` | Preserve dimension checks | `reconciliation/PERFORMANCE-MEASURES-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/Cargo.toml` | Preserve manifest; trace consumers | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/lib.rs` | Compatibility forwarding only | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/comparative.rs` | Analytics / Reporting; delegate change arithmetic | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/consolidation.rs` | Accounting; no consolidation engine | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/income_statement.rs` | Accounting / Reporting; supplied totals only | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/interim_reporting.rs` | Accounting / Reporting; no period-close prerequisite | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/investor_metrics.rs` | Investment / Financial Mathematics; supplied share weights | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ledger_controls.rs` | Ledger Core / Audit; no independent balance or control authority | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/management_accounts.rs` | Accounting; no recognition | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/management_pack.rs` | Reporting / Analytics; no report assembly | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratio_analysis.rs` | Analytics; delegate ratios | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratios.rs` | Financial Mathematics; no duplicate division contract | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/segment_reporting.rs` | Accounting / Reporting; supplied segment membership | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/statements.rs` | Accounting / Reporting; no statement construction | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/trading_account.rs` | Accounting; supplied classifications | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/trial_balance.rs` | Accounting using authoritative Ledger balances; no replay | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/working_capital.rs` | Finance / Treasury; delegate subtraction | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratio_models/mod.rs` | Compatibility only | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratio_models/liquidity.rs` | Financial Mathematics / Treasury | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratio_models/profitability.rs` | Financial Mathematics / Analytics | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratio_models/solvency.rs` | Financial Mathematics / Risk | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratio_models/efficiency.rs` | Financial Mathematics / Analytics | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratio_models/leverage.rs` | Financial Mathematics / Finance | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/ratio_models/coverage.rs` | Financial Mathematics / Finance | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/comparisons/mod.rs` | Analytics / Reporting | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/comparisons/horizontal.rs` | Financial Mathematics / Analytics | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/comparisons/vertical.rs` | Financial Mathematics / Analytics | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/comparisons/common_size.rs` | Financial Mathematics / Reporting | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/src/comparisons/trend_index.rs` | Financial Mathematics / Statistics | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/tests/ratio_vectors.rs` | Preserve regression vectors | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/tests/zero_denominators.rs` | Preserve typed error vectors | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `ratios_statements/tests/authoritative_balance_inputs.rs` | Preserve authority and snapshot integration vectors | `reconciliation/RATIOS-STATEMENTS-INTERNAL-RECONCILIATION.md` |
| `reporting/Cargo.toml` | Compatibility; preserve dependencies | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/lib.rs` | Compatibility facade only | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/analysis.rs` | Analytics; Common Financial Mathematics ratios | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/annual.rs` | Reporting composition; Accounting recognition | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/documents.rs` | Documents rendering; Reporting composition | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/esg.rs` | Environmental methodology; Units conversion; supplied GWP factors | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/financial.rs` | Accounting authoritative facts; Reporting composition | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/management.rs` | Reporting composition; Analytics KPI semantics | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/project_accounting.rs` | Projects earned-value methodology; Costing settlement; Accounting recognition | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/regulatory.rs` | Regulatory requirements; Reporting submission | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/xbrl.rs` | Reporting fact mapping and serialization; Common Classification taxonomy | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/quantitative/mod.rs` | Conditional numerical interface | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/quantitative/comparative_totals.rs` | Common exact sums; Reporting comparable scopes | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/quantitative/percentages.rs` | Common Financial Mathematics; explicit denominator | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/quantitative/quantitative_disclosures.rs` | Reporting disclosure selection; Accounting measurement | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/reconciliation/mod.rs` | Conditional numerical interface | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/reconciliation/cross_footing.rs` | Candidate pure row/column cross-footing; delegate exact sums | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/src/reconciliation/consistency_checks.rs` | Reporting semantic checks; pure discrepancy arithmetic only | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/tests/report_arithmetic.rs` | Preserve regression tests at canonical owner | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `reporting/tests/reconciliation_vectors.rs` | Preserve reconciliation and migration vectors | `reconciliation/REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax/Cargo.toml` | Compatibility manifest | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/lib.rs` | Compatibility interface | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/capital_gains.rs` | Taxation; Valuation and Financial Mathematics | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/corporate.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/filings.rs` | Taxation / Reporting | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/group.rs` | Taxation; reconcile tax_reporting | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/rd_credit.rs` | Taxation; supplied credit composition candidate | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/returns.rs` | Taxation / Reporting | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/risk.rs` | Taxation / Risk | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/service.rs` | Taxation service | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/statutory.rs` | Taxation / Regulatory | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/transfer_pricing.rs` | Taxation / Valuation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/direct/mod.rs` | Conditional numerical interface | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/direct/personal_income.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/direct/progressive_bands.rs` | Specialist progressive band candidate | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/direct/corporate_income.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/direct/withholding.rs` | Taxation; delegate multiplication | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/indirect/mod.rs` | Conditional numerical interface | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/indirect/value_added.rs` | Taxation; inclusive/exclusive composition candidate | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/indirect/sales_tax.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/indirect/excise.rs` | Taxation / Units | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/indirect/customs.rs` | Taxation / Trade | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/adjustments/mod.rs` | Conditional numerical interface | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/adjustments/allowances.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/adjustments/loss_carryforward.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/adjustments/credits.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/adjustments/apportionment.rs` | Common exact allocation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/international/mod.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/international/foreign_tax_credit.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/international/treaty_calculations.rs` | Taxation / Regulatory | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/src/international/minimum_tax.rs` | Taxation | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/tests/effective_dated_rules.rs` | Preserve historical parameter tests | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/tests/unknown_jurisdiction.rs` | Preserve missing context tests | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/tests/progressive_bands.rs` | Preserve band regression tests | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax/tests/tax_reconciliation.rs` | Preserve conservation tests | `reconciliation/TAX-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/Cargo.toml` | Preserve manifest and dependency compatibility | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/lib.rs` | Temporary forwarding facade | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/credit.rs` | Taxation; compare tax credits and R&D credit | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/grants.rs` | Accounting grant recognition; Taxation tax effects | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/group.rs` | Taxation group determination; compare tax/src/group.rs | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/provision.rs` | Accounting recognition; Taxation statutory amounts | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/risk.rs` | Risk and Taxation; compare tax/src/risk.rs | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/vat.rs` | Taxation; compare tax indirect VAT candidate | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/xbrl.rs` | Reporting serialization and taxonomy mapping | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/tests.rs` | Preserve regression coverage | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/reconciliation/mod.rs` | Conditional numerical facade | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/reconciliation/effective_tax_rate.rs` | Financial Mathematics ratio; Accounting numerator and denominator selection | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/reconciliation/current_tax.rs` | Taxation determination; Accounting recognition | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/reconciliation/tax_to_accounting.rs` | Accounting reconciliation and supplied difference arithmetic | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/deferred_tax/mod.rs` | Conditional numerical facade | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/deferred_tax/temporary_differences.rs` | Accounting classification; checked subtraction only | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/deferred_tax/reversal_schedule.rs` | Accounting reversal assumptions; Calendar dates | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/src/deferred_tax/rate_change_effect.rs` | Accounting recognition; supplied rate difference arithmetic | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/tests/provision_vectors.rs` | Preserve provision vectors | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `tax_reporting/tests/deferred_tax_vectors.rs` | Preserve deferred tax vectors | `reconciliation/TAX-REPORTING-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/Cargo.toml` | Preserve dependencies; verify canonical APIs | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/lib.rs` | Compatibility facade; no duplicated algorithms | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/analytics.rs` | Treasury/Analytics; delegate ratios | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/cash.rs` | Candidate cash-flow composition; exclude restricted cash explicitly | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/cash_forecast.rs` | Statistics forecasting; Treasury assumptions | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/credit_derivatives.rs` | Valuation pricing; Risk exposure | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/derivatives.rs` | Financial Instruments terms; Valuation pricing | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/exotics.rs` | Valuation exotic pricing | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/forwards.rs` | Valuation/Financial Mathematics; explicit quote direction | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/fx_hedging.rs` | Treasury hedge decisions; Risk exposure | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/fx_rates.rs` | Market Data observations; reject missing rates | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/fx_translation.rs` | Accounting translation policy; Financial Mathematics arithmetic | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/hedging_analytics.rs` | Candidate effectiveness composition; supplied method | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/liquidity.rs` | Candidate liquidity gap composition | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/multi_currency.rs` | Financial Mathematics conversion | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/operations.rs` | Treasury operations; no execution | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/options.rs` | Valuation option pricing | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/payment_optimization.rs` | Statistics optimisation; no payment execution | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/tests.rs` | Preserve regression coverage | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/funding/mod.rs` | Conditional interface | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/funding/funding_gap.rs` | Candidate funding gap | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/funding/debt_service.rs` | Financial Mathematics debt service | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/funding/refinancing.rs` | Treasury/Finance decisions | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/liquidity/maturity_ladder.rs` | Candidate maturity buckets; Calendar boundaries | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/liquidity/cash_buffer.rs` | Treasury buffer policy; arithmetic only | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/liquidity/liquidity_stress.rs` | Risk scenarios; Treasury policy | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/interest_rate/mod.rs` | Compatibility interface | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/interest_rate/duration.rs` | Financial Mathematics/Valuation duration | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/interest_rate/convexity.rs` | Valuation convexity | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/interest_rate/repricing_gap.rs` | Candidate repricing gap | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/hedging/mod.rs` | Conditional interface | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/hedging/hedge_ratio.rs` | Financial Mathematics/Statistics ratio | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/hedging/effectiveness.rs` | Candidate effectiveness; explicit aligned observations | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/src/hedging/residual_exposure.rs` | Candidate residual exposure; signed positions | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/tests/dated_fx_vectors.rs` | Preserve dated FX vectors | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/tests/hedge_vectors.rs` | Preserve hedge vectors | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `treasury_fx/tests/liquidity_vectors.rs` | Preserve liquidity vectors | `reconciliation/TREASURY-FX-INTERNAL-RECONCILIATION.md` |
| `variance/Cargo.toml` | Preserve dependency contract; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/lib.rs` | Compatibility facade; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/generic.rs` | Common arithmetic; specialist decomposition only; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/labour.rs` | Consolidate Cost Accounting labour variance; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/sales.rs` | Sales price/volume/mix composition; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/materials/mod.rs` | Conditional interface; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/materials/price.rs` | Material price attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/materials/usage.rs` | Material usage attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/materials/mix.rs` | Material mix attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/materials/yield.rs` | Material yield attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/overhead/mod.rs` | Conditional interface; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/overhead/expenditure.rs` | Overhead expenditure attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/overhead/efficiency.rs` | Overhead efficiency attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/overhead/capacity.rs` | Capacity attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/overhead/volume.rs` | Volume attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/financial/mod.rs` | Conditional interface; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/financial/exchange_rate.rs` | Delegate FX; retain unique attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/financial/interest_rate.rs` | Delegate interest; retain unique attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/financial/budget_variance.rs` | Budgeting baseline; delegate generic difference; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/decomposition/mod.rs` | Conditional interface; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/decomposition/price_volume_mix.rs` | Price-volume-mix attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/decomposition/interaction_effect.rs` | Explicit interaction attribution; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/src/decomposition/reconciliation.rs` | Conservation check; delegate summation; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/tests/variance_vectors.rs` | Regression vectors; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/tests/decomposition_conservation.rs` | Conservation vectors; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |
| `variance/tests/cross_package_consistency.rs` | Cross-package equivalence; verify canonical API and consumers before migration | `reconciliation/VARIANCE-INTERNAL-RECONCILIATION.md` |

## Acceptance gates

No duplicate canonical implementation; compatibility wrappers delegate only after equivalence. Test zero and missing values, mixed currencies, dimensional mismatch, overflow, deterministic residuals, historical parameter versions and partition invariance where applicable. All 300 findings remain open.


## Revision 95 migration gate
See `reconciliation/FEATURE-PRESERVING-MIGRATION.md` for 397 unique path records. No deletion or relocation until symbol-level destination, parity, consumer builds and approval are established. Proposed-only paths are not legacy implementations. Missing canonical APIs block migration.

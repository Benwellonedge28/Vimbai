**Status:** design specification. It is not evidence that anything described here is implemented.

### Vimbai Liabilities — Comprehensive System Design

Proposed crate: `rust/crates/domains/liabilities/`

Proposed package: `vimbai_liabilities`

Design target: D4 implementation readiness, followed by production verification.

The Liabilities crate should become Vimbai's authoritative domain for liability lifecycle management, obligations, liability-specific financial measurement, debt schedules, provisions, settlement allocation and liability reconciliation.

It must support individuals, households, communities, sole traders, companies, financial institutions, governments and international organisations.

It must operate from a single offline mobile device to distributed, federated and self-hosted financial infrastructure without duplicating Ledger Core, Accounting, Assets, Actuarial, Contracts, Currency, Statistics or Economic Events.

### 1\. Repository verification

I queried the actual Vimbai repository through the Mukandara Repository Manager.

Inspected repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai)

Pinned commit: `718925871700777cda3ec27d6618e352e852bbf1`

The initial inspection returned an important finding:

Directory not found

`rust/crates/domains/liabilities/`

Unlike the Assets crate, the requested Liabilities directory was not found during the direct repository lookup.

Therefore, the correct architectural approach is to identify existing liability-related implementations across Vimbai, consolidate their appropriate responsibilities and establish a dedicated Liabilities crate without introducing competing implementations.

### 1.1 Existing liability-related implementations

The complete directory enumeration of `rust/crates/` at the pinned commit identified the following relevant existing files.

| Existing repository path                      | Responsibility                                            |
| --------------------------------------------- | --------------------------------------------------------- |
| domains/treasury/src/debt_management.rs       | Loan registration, repayment schedules and debt summaries |
| domains/payables/src/purchases_ledger.rs      | Creditor transactions and reconciliation                  |
| domains/payables/src/expenses.rs              | Employee expense claims                                   |
| domains/accounting/src/aged_payables.rs       | Outstanding supplier obligations and ageing               |
| domains/accounting/src/accruals.rs            | Accruals and prepayments                                  |
| domains/accounting/src/payroll.rs             | Payroll accounting                                        |
| domains/accounting/src/tax_ledger.rs          | Tax accounting records                                    |
| domains/accounting/src/revenue_recognition.rs | Revenue recognition                                       |
| domains/assets/src/lease_termination.rs       | Lease termination processing                              |
| calculations/ifrs/src/provisions.rs           | Provisions and contingencies                              |
| calculations/ifrs/src/lease_accounting.rs     | Lease liability and right-of-use measurement              |
| calculations/ifrs/src/lease_management.rs     | Lease management                                          |
| calculations/equity_payroll/src/pension.rs    | Pension calculations                                      |
| calculations/group_accounting/src/pension.rs  | Pension-related calculations                              |
| calculations/tax_reporting/src/provision.rs   | Tax provisions                                            |
| domains/treasury/src/sovereign_treasury.rs    | Sovereign treasury capabilities                           |

I also verified the existence of the following common foundation design documents:

* `common/actuarial/ACTUARIAL-DESIGN.md`

* `common/contracts/CONTRACTS-DESIGN.md`

* `common/financial_instruments/FINANCIAL-INSTRUMENTS.md`

These three directories currently contain design documents rather than implemented Rust crates in the inspected inventory.

[Inspect the repository at the pinned commit](https://github.com/Benwellonedge28/Vimbai/tree/718925871700777cda3ec27d6618e352e852bbf1/rust/crates)

### 1.2 Verified implementation findings

Inspection of selected existing source portions identified several architectural concerns.

| Finding                                                        | Required action                                                   |
| -------------------------------------------------------------- | ----------------------------------------------------------------- |
| Debt management already uses vimbai_common::Money              | Preserve exact monetary arithmetic                                |
| Debt management implements monthly repayment calculations      | Generalise to contractual schedules and day-count conventions     |
| Provisions use floating-point monetary values                  | Replace authoritative monetary calculations with exact decimals   |
| Provision probability defaults to true when omitted            | Require explicit recognition evidence                             |
| Lease accounting uses f64 for liability measurement            | Adopt controlled decimal calculations                             |
| Payables already maintains creditor transaction records        | Preserve its ownership; do not introduce another purchases ledger |
| Accounting already calculates outstanding supplier obligations | Reuse or consolidate the calculation rather than duplicate it     |
| Accrual corrections use reversing entries                      | Preserve historical correction semantics                          |
| Accruals are described as period-end journals                  | Expand orchestration to support continuous recognition            |

These findings are based on actual source excerpts. A complete line-by-line audit of every identified file remains outstanding.

### 2\. Purpose and architectural mandate

The Liabilities crate shall own the domain-specific representation, lifecycle, measurement and reconciliation of recognised liabilities and related potential obligations.

It must answer questions such as:

* What does an individual or organisation owe?

* To whom is the obligation owed?

* Why does the obligation exist?

* When does it become payable?

* What is its current carrying amount?

* How much interest has accrued?

* What portion is principal, interest, fees or penalties?

* What has already been settled?

* What remains outstanding?

* What is the contractual maturity profile?

* What would happen under restructuring or early settlement?

* What was the liability position at any historical time?

* Which obligations remain contingent rather than recognised?

* Which liabilities are secured, guaranteed, disputed or overdue?

The crate must not independently determine authoritative accounting balances.

Contracts defines what was agreed. Economic Events describes what happened. Liabilities manages the resulting obligation. Accounting determines financial recognition. Ledger Core preserves authoritative financial records.

### 3\. Fundamental design principles

| Principle        | Requirement                                                         |
| ---------------- | ------------------------------------------------------------------- |
| Correctness      | All liability-specific invariants must be enforced                  |
| Atomicity        | Liability changes and financial effects cannot silently diverge     |
| Determinism      | Identical inputs and execution conditions produce identical results |
| Exactness        | Authoritative monetary calculations use exact decimal primitives    |
| Immutability     | Confirmed historical events remain traceable                        |
| Idempotency      | Retries cannot duplicate obligations or settlements                 |
| Extensibility    | New liability classes do not require rewriting the engine           |
| Sovereignty      | Self-hosting and local ownership are supported                      |
| Offline-first    | Permitted operations remain available without connectivity          |
| Scalability      | No fixed business limits on portfolio size                          |
| Security         | Every operation participates in zero-trust enforcement              |
| Recoverability   | Interrupted operations can be resumed or reconciled                 |
| Interoperability | Canonical contracts support external systems                        |
| Reproducibility  | Historical calculations can be independently reconstructed          |
| Safe Rust        | Unsafe code is forbidden within the crate                           |

### 4\. Domain boundaries

Conceptual information flow through application orchestration, not direct domain-to-domain Rust dependencies.

### 4.1 Ownership matrix

| Component             | Authoritative responsibility                                                     |
| --------------------- | -------------------------------------------------------------------------------- |
| Liabilities           | Liability lifecycle, obligation measurement and settlement effects               |
| Ledger Core           | Journals, authoritative balances and posting integrity                           |
| Accounting            | Accounting principles, recognition, presentation and account mapping             |
| Assets                | Asset lifecycle and asset-specific measurement                                   |
| Payables              | Supplier bills, creditor operations and expense claims                           |
| Receivables           | Customer claims and amounts owed to the reporting entity                         |
| Treasury              | Financing strategy, liquidity, borrowing operations and debt portfolio decisions |
| Contracts             | Contractual terms, rights, obligations and conditions                            |
| Financial Instruments | Instrument definitions and contractual characteristics                           |
| Actuarial             | Actuarial mathematics and uncertain future obligation models                     |
| Statistics            | General statistical methods                                                      |
| Currency              | Currency definitions and conversion                                              |
| Economic Events       | Shared economic event semantics                                                  |
| Tax                   | Tax computation and jurisdiction-specific taxation                               |
| Payroll               | Employee compensation calculations                                               |
| Security              | Authorisation and security policy enforcement                                    |
| Database              | Durable storage and transaction infrastructure                                   |
| Synchronisation       | Replication and distributed coordination                                         |
| Reporting             | Financial report presentation and rendering                                      |

### 4.2 Prohibited duplication

The Liabilities crate must not contain its own:

* Ledger engine or chart of accounts.

* Monetary or currency type.

* General interest mathematics library.

* Actuarial or statistical engine.

* Contract execution engine.

* Financial instrument registry.

* Payroll or taxation engine.

* Supplier invoice administration system.

* Payment processing network.

* Authentication or encryption infrastructure.

* Database transaction manager.

* Distributed consensus or replication engine.

* General accounting standards engine.

Where existing code already implements a required capability, it must be reused, consolidated or migrated under a clearly established ownership boundary.

### 5\. Universal liability coverage

The architecture must support recognised liabilities, potential obligations and contractual commitments while preserving the distinctions between them.

| Liability category         | Examples                                                 |
| -------------------------- | -------------------------------------------------------- |
| Trade payables             | Supplier invoices and creditor obligations               |
| Other payables             | Non-trade amounts payable                                |
| Accrued liabilities        | Unbilled expenses and accrued interest                   |
| Personal debt              | Household loans and informal borrowing                   |
| Commercial debt            | Business loans and financing arrangements                |
| Mortgage liabilities       | Property-secured borrowing                               |
| Revolving credit           | Overdrafts and credit facilities                         |
| Debt securities            | Bonds, notes and debentures                              |
| Sovereign debt             | Domestic and external government borrowing               |
| Municipal debt             | Local authority obligations                              |
| Lease liabilities          | Recognised lessee payment obligations                    |
| Employee liabilities       | Unpaid wages, bonuses and leave obligations              |
| Pension liabilities        | Defined benefit and other recognised pension obligations |
| Insurance liabilities      | Recognised insurance contract obligations                |
| Tax liabilities            | Current and deferred tax obligations                     |
| Contract liabilities       | Consideration received before performance                |
| Refund liabilities         | Expected refunds and customer repayments                 |
| Provisions                 | Litigation, warranties and restructuring obligations     |
| Environmental liabilities  | Restoration and remediation obligations                  |
| Financial guarantees       | Recognised guarantee obligations                         |
| Derivative liabilities     | Negative-value financial instrument positions            |
| Social benefit liabilities | Applicable government benefit obligations                |
| Deposit liabilities        | Customer deposits and refundable deposits                |
| Intercompany liabilities   | Obligations between related entities                     |
| Contingent liabilities     | Potential obligations requiring assessment               |
| Non-monetary liabilities   | Obligations settled through goods or services            |
| Other obligations          | Extensible jurisdiction-specific liability categories    |

A contractual commitment is not automatically a recognised liability. Recognition depends on the applicable accounting framework, past events and other relevant conditions.

### 6\. Proposed comprehensive directory structure

The following structure is a proposed new crate, informed by the existing repository implementations. It is not a claim that these directories or files currently exist.

```text
rust/crates/domains/liabilities/
├── Cargo.toml
├── README.md
├── LIABILITIES-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── identifiers.rs
│   │   ├── liability_record.rs
│   │   ├── liability_scope.rs
│   │   ├── obligation_reference.rs
│   │   ├── counterparty_reference.rs
│   │   ├── liability_state.rs
│   │   ├── measurement_basis.rs
│   │   ├── effective_time.rs
│   │   ├── invariants.rs
│   │   └── errors.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── taxonomy.rs
│   │   ├── liability_classes.rs
│   │   ├── financial.rs
│   │   ├── non_financial.rs
│   │   ├── current.rs
│   │   ├── non_current.rs
│   │   ├── secured.rs
│   │   ├── unsecured.rs
│   │   ├── contingent.rs
│   │   ├── reclassification.rs
│   │   └── custom_categories.rs
│   │
│   ├── register/
│   │   ├── mod.rs
│   │   ├── registration.rs
│   │   ├── amendments.rs
│   │   ├── relationships.rs
│   │   ├── external_references.rs
│   │   ├── duplicate_detection.rs
│   │   ├── history.rs
│   │   ├── bulk_registration.rs
│   │   └── validation.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── state_machine.rs
│   │   ├── transitions.rs
│   │   ├── origination.rs
│   │   ├── recognition.rs
│   │   ├── activation.rs
│   │   ├── modification.rs
│   │   ├── suspension.rs
│   │   ├── dispute.rs
│   │   ├── default.rs
│   │   ├── settlement.rs
│   │   ├── extinguishment.rs
│   │   └── derecognition.rs
│   │
│   ├── recognition/
│   │   ├── mod.rs
│   │   ├── present_obligation.rs
│   │   ├── past_event_reference.rs
│   │   ├── legal_obligation.rs
│   │   ├── constructive_obligation.rs
│   │   ├── recognition_evidence.rs
│   │   ├── recognition_assessment.rs
│   │   └── policy_application.rs
│   │
│   ├── measurement/
│   │   ├── mod.rs
│   │   ├── initial_measurement.rs
│   │   ├── subsequent_measurement.rs
│   │   ├── carrying_amount.rs
│   │   ├── amortized_cost.rs
│   │   ├── fair_value_reference.rs
│   │   ├── present_value_reference.rs
│   │   ├── fulfillment_value.rs
│   │   ├── settlement_value.rs
│   │   ├── transaction_costs.rs
│   │   ├── discounts.rs
│   │   ├── premiums.rs
│   │   ├── measurement_changes.rs
│   │   ├── uncertainty.rs
│   │   └── measurement_history.rs
│   │
│   ├── debt/
│   │   ├── mod.rs
│   │   ├── debt_record.rs
│   │   ├── origination.rs
│   │   ├── drawdown.rs
│   │   ├── principal.rs
│   │   ├── outstanding_amount.rs
│   │   ├── maturity.rs
│   │   ├── grace_period.rs
│   │   ├── balloon_payment.rs
│   │   ├── prepayment.rs
│   │   ├── refinancing.rs
│   │   ├── capitalization.rs
│   │   ├── debt_history.rs
│   │   │
│   │   ├── loans/
│   │   │   ├── mod.rs
│   │   │   ├── personal.rs
│   │   │   ├── household.rs
│   │   │   ├── commercial.rs
│   │   │   ├── mortgage.rs
│   │   │   ├── syndicated.rs
│   │   │   ├── intercompany.rs
│   │   │   ├── microfinance.rs
│   │   │   └── informal.rs
│   │   │
│   │   ├── revolving/
│   │   │   ├── mod.rs
│   │   │   ├── credit_facility.rs
│   │   │   ├── overdraft.rs
│   │   │   ├── utilization.rs
│   │   │   ├── available_credit.rs
│   │   │   └── statement_cycle.rs
│   │   │
│   │   └── securities/
│   │       ├── mod.rs
│   │       ├── bond_liability.rs
│   │       ├── notes_payable.rs
│   │       ├── debentures.rs
│   │       ├── coupon_obligation.rs
│   │       ├── redemption.rs
│   │       ├── convertible_components.rs
│   │       └── instrument_reference.rs
│   │
│   ├── interest/
│   │   ├── mod.rs
│   │   ├── interest_terms.rs
│   │   ├── accrued_interest.rs
│   │   ├── effective_interest.rs
│   │   ├── contractual_interest.rs
│   │   ├── fixed_rate.rs
│   │   ├── floating_rate.rs
│   │   ├── rate_reset.rs
│   │   ├── benchmark_reference.rs
│   │   ├── negative_rate_policy.rs
│   │   ├── interest_capitalization.rs
│   │   ├── day_count_reference.rs
│   │   ├── compounding_reference.rs
│   │   └── rounding_reconciliation.rs
│   │
│   ├── repayment/
│   │   ├── mod.rs
│   │   ├── repayment_terms.rs
│   │   ├── installment.rs
│   │   ├── principal_allocation.rs
│   │   ├── interest_allocation.rs
│   │   ├── fee_allocation.rs
│   │   ├── allocation_priority.rs
│   │   ├── partial_repayment.rs
│   │   ├── advance_repayment.rs
│   │   ├── overpayment.rs
│   │   ├── missed_payment.rs
│   │   ├── early_settlement.rs
│   │   └── repayment_reconciliation.rs
│   │
│   ├── schedules/
│   │   ├── mod.rs
│   │   ├── schedule_contract.rs
│   │   ├── schedule_generation.rs
│   │   ├── contractual_cash_flows.rs
│   │   ├── amortization_schedule.rs
│   │   ├── maturity_schedule.rs
│   │   ├── interest_schedule.rs
│   │   ├── irregular_payments.rs
│   │   ├── payment_holidays.rs
│   │   ├── frequency_reference.rs
│   │   ├── calendar_reference.rs
│   │   ├── incremental_generation.rs
│   │   ├── schedule_revision.rs
│   │   └── reconciliation.rs
│   │
│   ├── trade_obligations/
│   │   ├── mod.rs
│   │   ├── payable_reference.rs
│   │   ├── supplier_obligation.rs
│   │   ├── invoice_linkage.rs
│   │   ├── credit_note_effect.rs
│   │   ├── settlement_reference.rs
│   │   └── reconciliation.rs
│   │
│   ├── accruals/
│   │   ├── mod.rs
│   │   ├── accrued_obligation.rs
│   │   ├── unbilled_expense.rs
│   │   ├── estimation.rs
│   │   ├── accrual_increment.rs
│   │   ├── invoice_matching.rs
│   │   ├── estimate_revision.rs
│   │   ├── reversal.rs
│   │   └── reconciliation.rs
│   │
│   ├── lease_liabilities/
│   │   ├── mod.rs
│   │   ├── lease_reference.rs
│   │   ├── recognition_inputs.rs
│   │   ├── initial_measurement.rs
│   │   ├── payment_obligations.rs
│   │   ├── discount_rate_reference.rs
│   │   ├── subsequent_measurement.rs
│   │   ├── interest_accretion.rs
│   │   ├── variable_payments.rs
│   │   ├── index_linked_payments.rs
│   │   ├── residual_guarantees.rs
│   │   ├── renewal_options.rs
│   │   ├── reassessment.rs
│   │   ├── modifications.rs
│   │   ├── partial_termination.rs
│   │   ├── full_termination.rs
│   │   └── asset_linkage.rs
│   │
│   ├── provisions/
│   │   ├── mod.rs
│   │   ├── provision_record.rs
│   │   ├── recognition_assessment.rs
│   │   ├── best_estimate.rs
│   │   ├── probability_reference.rs
│   │   ├── expected_value_reference.rs
│   │   ├── discounting_reference.rs
│   │   ├── discount_unwinding.rs
│   │   ├── estimate_revision.rs
│   │   ├── utilization.rs
│   │   ├── reversal.rs
│   │   ├── reimbursement_reference.rs
│   │   ├── provision_movements.rs
│   │   │
│   │   └── categories/
│   │       ├── mod.rs
│   │       ├── litigation.rs
│   │       ├── warranties.rs
│   │       ├── restructuring.rs
│   │       ├── onerous_contracts.rs
│   │       ├── environmental.rs
│   │       ├── decommissioning.rs
│   │       ├── remediation.rs
│   │       └── custom_provision.rs
│   │
│   ├── contingencies/
│   │   ├── mod.rs
│   │   ├── potential_obligation.rs
│   │   ├── uncertainty_assessment.rs
│   │   ├── probability_evidence.rs
│   │   ├── recognition_transition.rs
│   │   ├── disclosure_assessment.rs
│   │   ├── reassessment.rs
│   │   └── expiry.rs
│   │
│   ├── employee_obligations/
│   │   ├── mod.rs
│   │   ├── payroll_reference.rs
│   │   ├── unpaid_compensation.rs
│   │   ├── bonus_obligation.rs
│   │   ├── leave_obligation.rs
│   │   ├── termination_benefits.rs
│   │   ├── contribution_payables.rs
│   │   └── settlement_reference.rs
│   │
│   ├── pension_liabilities/
│   │   ├── mod.rs
│   │   ├── scheme_reference.rs
│   │   ├── benefit_obligation.rs
│   │   ├── actuarial_valuation_reference.rs
│   │   ├── defined_benefit_measurement.rs
│   │   ├── defined_contribution_payable.rs
│   │   ├── plan_asset_reference.rs
│   │   ├── service_cost_effect.rs
│   │   ├── net_interest_effect.rs
│   │   ├── remeasurement_effect.rs
│   │   ├── contributions.rs
│   │   └── settlement.rs
│   │
│   ├── insurance_liabilities/
│   │   ├── mod.rs
│   │   ├── insurance_contract_reference.rs
│   │   ├── measurement_result_reference.rs
│   │   ├── remaining_coverage.rs
│   │   ├── incurred_claims.rs
│   │   ├── fulfillment_cash_flows.rs
│   │   ├── risk_adjustment_reference.rs
│   │   ├── contractual_service_margin.rs
│   │   ├── loss_component.rs
│   │   ├── remeasurement.rs
│   │   └── settlement.rs
│   │
│   ├── tax_obligations/
│   │   ├── mod.rs
│   │   ├── tax_assessment_reference.rs
│   │   ├── current_tax_payable.rs
│   │   ├── deferred_tax_liability.rs
│   │   ├── withholding_payable.rs
│   │   ├── indirect_tax_payable.rs
│   │   ├── uncertain_tax_reference.rs
│   │   └── tax_settlement_reference.rs
│   │
│   ├── contract_liabilities/
│   │   ├── mod.rs
│   │   ├── contract_reference.rs
│   │   ├── consideration_received.rs
│   │   ├── advance_receipts.rs
│   │   ├── performance_reference.rs
│   │   ├── release_effect.rs
│   │   ├── refund_obligation.rs
│   │   ├── customer_deposits.rs
│   │   └── reconciliation.rs
│   │
│   ├── financial_guarantees/
│   │   ├── mod.rs
│   │   ├── guarantee_reference.rs
│   │   ├── guaranteed_obligation.rs
│   │   ├── recognition_inputs.rs
│   │   ├── credit_loss_reference.rs
│   │   ├── subsequent_measurement.rs
│   │   ├── guarantee_call.rs
│   │   ├── expiry.rs
│   │   └── release.rs
│   │
│   ├── derivative_liabilities/
│   │   ├── mod.rs
│   │   ├── instrument_reference.rs
│   │   ├── negative_value_position.rs
│   │   ├── valuation_reference.rs
│   │   ├── collateral_reference.rs
│   │   └── settlement_effect.rs
│   │
│   ├── deposit_liabilities/
│   │   ├── mod.rs
│   │   ├── deposit_reference.rs
│   │   ├── refundable_deposit.rs
│   │   ├── demand_obligation.rs
│   │   ├── term_obligation.rs
│   │   ├── interest_effect.rs
│   │   └── redemption.rs
│   │
│   ├── public_sector/
│   │   ├── mod.rs
│   │   ├── sovereign_obligations.rs
│   │   ├── municipal_obligations.rs
│   │   ├── external_debt.rs
│   │   ├── domestic_debt.rs
│   │   ├── multilateral_debt.rs
│   │   ├── bilateral_debt.rs
│   │   ├── concessional_financing.rs
│   │   ├── social_benefit_obligations.rs
│   │   ├── public_guarantees.rs
│   │   └── fiscal_risk_inputs.rs
│   │
│   ├── non_monetary/
│   │   ├── mod.rs
│   │   ├── delivery_obligation.rs
│   │   ├── service_obligation.rs
│   │   ├── in_kind_settlement.rs
│   │   ├── quantity_reference.rs
│   │   └── fulfillment_measurement.rs
│   │
│   ├── collateral/
│   │   ├── mod.rs
│   │   ├── collateral_reference.rs
│   │   ├── security_interest.rs
│   │   ├── pledged_asset_reference.rs
│   │   ├── collateral_valuation_reference.rs
│   │   ├── priority_reference.rs
│   │   ├── coverage_measurement.rs
│   │   ├── substitution.rs
│   │   └── release.rs
│   │
│   ├── covenants/
│   │   ├── mod.rs
│   │   ├── covenant_reference.rs
│   │   ├── financial_covenants.rs
│   │   ├── non_financial_covenants.rs
│   │   ├── measurement_inputs.rs
│   │   ├── compliance_assessment.rs
│   │   ├── breach.rs
│   │   ├── waiver.rs
│   │   └── cure_period.rs
│   │
│   ├── fees_and_penalties/
│   │   ├── mod.rs
│   │   ├── fee_terms.rs
│   │   ├── origination_fees.rs
│   │   ├── commitment_fees.rs
│   │   ├── late_payment_penalties.rs
│   │   ├── prepayment_fees.rs
│   │   ├── waiver.rs
│   │   └── allocation.rs
│   │
│   ├── restructuring/
│   │   ├── mod.rs
│   │   ├── modification_request.rs
│   │   ├── modification_assessment.rs
│   │   ├── substantial_modification.rs
│   │   ├── non_substantial_modification.rs
│   │   ├── maturity_extension.rs
│   │   ├── interest_reduction.rs
│   │   ├── principal_reduction.rs
│   │   ├── payment_deferral.rs
│   │   ├── debt_exchange.rs
│   │   ├── debt_equity_conversion.rs
│   │   ├── refinancing_effect.rs
│   │   └── modification_history.rs
│   │
│   ├── distress/
│   │   ├── mod.rs
│   │   ├── arrears.rs
│   │   ├── default_status.rs
│   │   ├── acceleration.rs
│   │   ├── forbearance.rs
│   │   ├── moratorium.rs
│   │   ├── insolvency_reference.rs
│   │   ├── disputed_obligation.rs
│   │   └── resolution.rs
│   │
│   ├── settlement/
│   │   ├── mod.rs
│   │   ├── settlement_request.rs
│   │   ├── settlement_allocation.rs
│   │   ├── cash_settlement_reference.rs
│   │   ├── non_cash_settlement.rs
│   │   ├── partial_settlement.rs
│   │   ├── full_settlement.rs
│   │   ├── third_party_settlement.rs
│   │   ├── offset_assessment.rs
│   │   ├── settlement_confirmation.rs
│   │   ├── settlement_reversal.rs
│   │   └── reconciliation.rs
│   │
│   ├── extinguishment/
│   │   ├── mod.rs
│   │   ├── discharge.rs
│   │   ├── cancellation.rs
│   │   ├── forgiveness.rs
│   │   ├── expiry_assessment.rs
│   │   ├── novation.rs
│   │   ├── derecognition_effect.rs
│   │   ├── gain_loss.rs
│   │   └── closure_validation.rs
│   │
│   ├── currency_exposure/
│   │   ├── mod.rs
│   │   ├── denomination_reference.rs
│   │   ├── functional_currency_reference.rs
│   │   ├── conversion_inputs.rs
│   │   ├── remeasurement_effect.rs
│   │   ├── settlement_difference.rs
│   │   └── exposure_summary.rs
│   │
│   ├── maturity/
│   │   ├── mod.rs
│   │   ├── due_dates.rs
│   │   ├── maturity_buckets.rs
│   │   ├── contractual_maturity.rs
│   │   ├── expected_maturity.rs
│   │   ├── callable_obligations.rs
│   │   ├── current_portion.rs
│   │   └── maturity_profile.rs
│   │
│   ├── measurement_profiles/
│   │   ├── mod.rs
│   │   ├── financial_basis.rs
│   │   ├── regulatory_basis.rs
│   │   ├── tax_basis.rs
│   │   ├── management_basis.rs
│   │   ├── personal_basis.rs
│   │   └── basis_reconciliation.rs
│   │
│   ├── policies/
│   │   ├── mod.rs
│   │   ├── policy_reference.rs
│   │   ├── policy_resolution.rs
│   │   ├── measurement_policy.rs
│   │   ├── classification_policy.rs
│   │   ├── settlement_policy.rs
│   │   ├── jurisdiction_profile.rs
│   │   ├── policy_version.rs
│   │   └── policy_transition.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── liability_event.rs
│   │   ├── recognition_event.rs
│   │   ├── drawdown_event.rs
│   │   ├── accrual_event.rs
│   │   ├── measurement_event.rs
│   │   ├── modification_event.rs
│   │   ├── settlement_event.rs
│   │   ├── extinguishment_event.rs
│   │   └── event_validation.rs
│   │
│   ├── financial_effects/
│   │   ├── mod.rs
│   │   ├── effect_proposal.rs
│   │   ├── recognition_effect.rs
│   │   ├── interest_effect.rs
│   │   ├── accrual_effect.rs
│   │   ├── provision_effect.rs
│   │   ├── remeasurement_effect.rs
│   │   ├── restructuring_effect.rs
│   │   ├── settlement_effect.rs
│   │   ├── derecognition_effect.rs
│   │   ├── posting_reference.rs
│   │   └── reconciliation.rs
│   │
│   ├── continuous_processing/
│   │   ├── mod.rs
│   │   ├── incremental_accrual.rs
│   │   ├── due_effects.rs
│   │   ├── measurement_refresh.rs
│   │   ├── processing_watermark.rs
│   │   ├── catch_up.rs
│   │   ├── recomputation.rs
│   │   └── projection_freshness.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_dates.rs
│   │   ├── recorded_dates.rs
│   │   ├── as_of_measurement.rs
│   │   ├── historical_reconstruction.rs
│   │   ├── backdated_events.rs
│   │   ├── future_events.rs
│   │   ├── restatement.rs
│   │   └── temporal_consistency.rs
│   │
│   ├── queries/
│   │   ├── mod.rs
│   │   ├── liability_query.rs
│   │   ├── obligation_query.rs
│   │   ├── counterparty_query.rs
│   │   ├── portfolio_query.rs
│   │   ├── historical_query.rs
│   │   ├── outstanding_query.rs
│   │   ├── movement_query.rs
│   │   ├── filters.rs
│   │   └── pagination.rs
│   │
│   ├── disclosures/
│   │   ├── mod.rs
│   │   ├── liability_movements.rs
│   │   ├── maturity_inputs.rs
│   │   ├── financing_movements.rs
│   │   ├── provision_movements.rs
│   │   ├── contingent_obligations.rs
│   │   ├── collateral_inputs.rs
│   │   ├── covenant_breaches.rs
│   │   ├── default_inputs.rs
│   │   └── uncertainty_inputs.rs
│   │
│   ├── reconciliation/
│   │   ├── mod.rs
│   │   ├── register_to_ledger.rs
│   │   ├── payable_reconciliation.rs
│   │   ├── debt_reconciliation.rs
│   │   ├── interest_reconciliation.rs
│   │   ├── settlement_reconciliation.rs
│   │   ├── schedule_reconciliation.rs
│   │   ├── counterparty_reconciliation.rs
│   │   ├── discrepancy.rs
│   │   └── correction_proposal.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── obligation_evidence.rs
│   │   ├── contract_evidence.rs
│   │   ├── measurement_evidence.rs
│   │   ├── settlement_evidence.rs
│   │   ├── valuation_evidence.rs
│   │   ├── actuarial_evidence.rs
│   │   ├── document_reference.rs
│   │   └── provenance.rs
│   │
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── liability_repository.rs
│   │   ├── measurement_repository.rs
│   │   ├── contract_provider.rs
│   │   ├── instrument_provider.rs
│   │   ├── policy_provider.rs
│   │   ├── valuation_provider.rs
│   │   ├── actuarial_provider.rs
│   │   ├── evidence_provider.rs
│   │   ├── posting_confirmation.rs
│   │   └── transaction_context.rs
│   │
│   ├── consistency/
│   │   ├── mod.rs
│   │   ├── operation_identity.rs
│   │   ├── version_preconditions.rs
│   │   ├── idempotency_context.rs
│   │   ├── conflict_detection.rs
│   │   └── invariant_validation.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── provisional_measurement.rs
│   │   ├── pending_operations.rs
│   │   ├── cached_policy_validation.rs
│   │   ├── stale_rate_detection.rs
│   │   ├── stale_valuation_detection.rs
│   │   └── conflict_resolution_rules.rs
│   │
│   ├── migration/
│   │   ├── mod.rs
│   │   ├── legacy_debt.rs
│   │   ├── legacy_payables.rs
│   │   ├── legacy_provisions.rs
│   │   ├── legacy_leases.rs
│   │   ├── opening_obligations.rs
│   │   ├── historical_import.rs
│   │   ├── decimal_conversion.rs
│   │   ├── duplicate_resolution.rs
│   │   └── migration_validation.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_requests.rs
│   │   ├── legacy_responses.rs
│   │   ├── legacy_exports.rs
│   │   ├── legacy_json.rs
│   │   └── deprecation_policy.rs
│   │
│   ├── verification/
│   │   ├── mod.rs
│   │   ├── calculation_verification.rs
│   │   ├── lifecycle_verification.rs
│   │   ├── schedule_verification.rs
│   │   ├── settlement_verification.rs
│   │   ├── reconciliation_verification.rs
│   │   └── reproducibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── validation_report.rs
│       ├── measurement_diagnostics.rs
│       ├── consistency_report.rs
│       └── processing_diagnostics.rs
│
├── tests/
│   ├── foundation/
│   ├── classification/
│   ├── lifecycle/
│   ├── recognition/
│   ├── measurement/
│   ├── debt/
│   ├── interest/
│   ├── repayment/
│   ├── schedules/
│   ├── provisions/
│   ├── contingencies/
│   ├── lease_liabilities/
│   ├── employee_obligations/
│   ├── pension_liabilities/
│   ├── insurance_liabilities/
│   ├── financial_guarantees/
│   ├── sovereign_debt/
│   ├── restructuring/
│   ├── settlement/
│   ├── extinguishment/
│   ├── temporal/
│   ├── accounting_conformance/
│   ├── ledger_integration/
│   ├── concurrency/
│   ├── offline/
│   ├── recovery/
│   ├── migration/
│   ├── security/
│   ├── property_tests/
│   └── regression/
│
├── benches/
│   ├── debt_portfolio.rs
│   ├── repayment_schedules.rs
│   ├── incremental_accrual.rs
│   ├── historical_queries.rs
│   ├── provision_measurement.rs
│   └── reconciliation.rs
│
└── docs/
    ├── ARCHITECTURE.md
    ├── DOMAIN_BOUNDARIES.md
    ├── LIABILITY_LIFECYCLE.md
    ├── CLASSIFICATION.md
    ├── RECOGNITION.md
    ├── MEASUREMENT.md
    ├── MONETARY_PRECISION.md
    ├── DEBT_MANAGEMENT.md
    ├── INTEREST_AND_SCHEDULES.md
    ├── PROVISIONS.md
    ├── LEASE_LIABILITIES.md
    ├── ACTUARIAL_INTEGRATION.md
    ├── SETTLEMENT.md
    ├── ACCOUNTING_INTEGRATION.md
    ├── LEDGER_INTEGRATION.md
    ├── CONTINUOUS_PROCESSING.md
    ├── CONCURRENCY.md
    ├── OFFLINE_OPERATION.md
    ├── SECURITY.md
    ├── MIGRATION.md
    ├── VERIFICATION.md
    ├── CONFORMANCE.md
    ├── PERFORMANCE.md
    ├── IMPLEMENTATION_PLAN.md
    └── READINESS.md
```

Every proposed file must contain substantive implementation responsibilities. Shared mathematical operations must be delegated to their authoritative foundations, and overlapping modules must be consolidated during detailed contract design.

### 7\. Universal liability record

Each liability must possess a canonical identity that remains stable throughout its lifecycle.

| Attribute group   | Required information                            |
| ----------------- | ----------------------------------------------- |
| Identity          | Liability ID and external references            |
| Scope             | Book and organisation                           |
| Classification    | Liability class and measurement profile         |
| Counterparty      | Creditor or beneficiary reference               |
| Origin            | Contract and economic event references          |
| Recognition       | Recognition evidence and effective date         |
| Principal         | Original and outstanding contractual principal  |
| Measurement       | Current carrying amount and measurement basis   |
| Interest          | Applicable interest terms and accrued amounts   |
| Currency          | Denomination and functional currency references |
| Maturity          | Due dates and repayment schedule                |
| Security          | Collateral and guarantee references             |
| Lifecycle         | Active, disputed, settled or derecognised state |
| Policies          | Applicable framework and policy versions        |
| Evidence          | Supporting documents and valuation references   |
| Temporal          | Effective time and recorded time                |
| Concurrency       | Record version and operation references         |
| Financial linkage | Authoritative ledger posting references         |

One liability may have multiple measurement bases, but it must not acquire multiple competing identities merely because it is reported under different frameworks.

### 8\. Liability lifecycle

Illustrative lifecycle. Restructuring and dispute resolution may return an obligation to active status rather than extinguish it.

Each transition must define its preconditions, required evidence, applicable policy, financial effects, authorisation requirements and resulting state.

Settlement, forgiveness, cancellation, novation and expiry must be distinguished. A liability must not be derecognised merely because it is overdue or disputed.

### 9\. Liability recognition

The Liabilities domain must support evidence-based recognition assessments using accounting policies supplied by the authoritative Accounting domain.

Recognition must consider the existence of a present obligation, its originating event, contractual or constructive characteristics, applicable recognition criteria and measurement reliability.

The current provisions implementation's behaviour of treating an omitted probability flag as true must not become the production recognition policy.

Missing evidence must produce an explicit incomplete or indeterminate assessment rather than silently assuming recognition.

| Assessment result      | Meaning                                          |
| ---------------------- | ------------------------------------------------ |
| Recognisable           | Applicable recognition criteria are satisfied    |
| Not recognisable       | Recognition criteria are not satisfied           |
| Disclosure required    | Applicable disclosure criteria are satisfied     |
| Indeterminate          | Required information is unavailable              |
| Reassessment required  | New evidence may change the treatment            |
| Derecognition eligible | Applicable extinguishment criteria are satisfied |

### 10\. Monetary precision

The Liabilities crate must reuse Vimbai's authoritative monetary primitives.

It must not introduce another monetary representation or perform authoritative liability calculations using binary floating-point numbers.

Required capabilities include exact addition and subtraction, controlled decimal multiplication and division, deterministic allocation, currency validation, explicit rounding and precision-aware numerical methods.

The previously established six-decimal wire boundary must be respected without prematurely rounding internal calculations.

Interest rates, discount factors, probabilities and quantities must use appropriate shared numerical representations rather than treating every numerical value as money.

### 11\. Debt and repayment architecture

The existing Treasury debt-management implementation should be expanded through consolidation, not copied into a second debt engine.

The Liabilities domain should own debt carrying amounts, contractual payment schedules and liability-specific repayment allocation. Treasury should retain borrowing strategy, funding operations and portfolio management.

### 11.1 Supported repayment structures

| Structure               | Behaviour                                              |
| ----------------------- | ------------------------------------------------------ |
| Equal instalments       | Combined principal and interest payments               |
| Equal principal         | Fixed principal reduction with variable interest       |
| Interest-only           | Interest payments with principal remaining outstanding |
| Bullet repayment        | Principal settled at maturity                          |
| Balloon repayment       | Large final contractual payment                        |
| Irregular repayment     | Individually specified payment dates and amounts       |
| Revolving credit        | Repeated drawdowns and repayments                      |
| Grace period            | Contractually deferred payments                        |
| Payment holiday         | Authorised suspension or modification                  |
| Zero-interest borrowing | Principal-only repayment                               |
| Floating-rate borrowing | Recalculation following rate resets                    |
| Indexed borrowing       | Contractually defined index adjustments                |
| In-kind repayment       | Settlement through non-monetary consideration          |

Payment frequencies, day-count conventions, calendars and allocation priorities must be configurable through authoritative contractual definitions.

### 11.2 Illustrative debt schedule

### Loan measurement illustration

Principal ($)

Annual interest rate

12%

Repayment term

24 months

Monthly repayment

### $470.73

Total interest

### $1,297.63

| Month | Interest | Principal | Balance  |
| ----- | -------- | --------- | -------- |
| 1     | $100.00  | $370.73   | $9629.27 |
| 2     | $96.29   | $374.44   | $9254.82 |
| 3     | $92.55   | $378.19   | $8876.64 |
| 4     | $88.77   | $381.97   | $8494.67 |
| 24    | $4.66    | $466.07   | $0.00    |

Illustrative fixed-rate monthly loan, excluding fees. This calculator is not the proposed production decimal engine.

### 12\. Interest and amortised cost

The Liabilities domain must distinguish contractual interest from effective interest, principal repayments, financing fees, discounts and premiums.

A simplified amortised-cost movement is:

L_t=L_{t-1}+I_t-P_t+A_t

Where:

| Symbol | Meaning                                  |
| ------ | ---------------------------------------- |
|        | Closing liability carrying amount        |
|        | Opening carrying amount                  |
|        | Effective interest expense               |
|        | Applicable cash payments                 |
|        | Other authorised measurement adjustments |

General discounting, compounding, root-finding and financial mathematics must be provided by shared calculation capabilities.

The Liabilities domain applies those calculations to a particular recognised obligation and preserves the measurement evidence.

### 13\. Continuous financial processing

Vimbai users must be able to obtain their liability position without waiting for the end of a financial month or year.

This includes continuous interest accrual, accrued expenses, maturity reclassification, provision revisions, lease measurement, repayments and liability movements.

| Query interval  | Supported information                     |
| --------------- | ----------------------------------------- |
| Any minute      | Applicable as-of liability position       |
| Any hour        | Accrued and outstanding obligations       |
| Any day         | Repayment, interest and maturity position |
| Any month       | Liability movement and reconciliation     |
| Any year        | Historical liability position             |
| Custom interval | Movement and settlement analysis          |
| Future date     | Clearly labelled projected obligations    |

Continuous measurement must not create unnecessary journal entries every second.

The domain should calculate incremental effects, while accounting orchestration determines when recognition and authoritative posting occur.

The system must distinguish posted amounts, accrued but unposted amounts, provisional measurements and future projections.

Formal reporting-period controls remain applicable, but they must not prevent users from obtaining current financial information.

### 14\. Provisions and contingencies

The provisions subsystem must support uncertain obligations involving litigation, warranties, environmental restoration, restructuring, onerous contracts and other applicable circumstances.

It must support single-outcome assessments, probability-weighted estimates, discounting where required, uncertainty ranges, evidence revisions, provision utilisation and reversals.

A contingent liability must not automatically become an authoritative financial balance. Its treatment must follow the applicable recognition and disclosure requirements.

### 15\. Integration with Actuarial

The existing `ACTUARIAL-DESIGN.md` explicitly assigns actuarial mathematics to the common Actuarial foundation.

Liabilities must respect that boundary.

| Actuarial owns                         | Liabilities owns                          |
| -------------------------------------- | ----------------------------------------- |
| Mortality tables                       | Recognised pension obligation records     |
| Survival probabilities                 | Application of approved valuation results |
| Longevity models                       | Liability measurement history             |
| Insurance mathematics                  | Recognised insurance liability movements  |
| Pension mathematics                    | Pension liability lifecycle               |
| Demographic projections                | Applicable obligation measurement inputs  |
| Stochastic actuarial models            | Measurement evidence references           |
| Life-contingent cash-flow calculations | Liability-specific financial effects      |

For example, Actuarial may calculate an approved pension benefit obligation of $12 million. Liabilities records and manages the applicable obligation measurement, while Accounting determines its financial treatment and Ledger Core records the authoritative journal effects.

Liabilities must not independently implement mortality models, actuarial reserving mathematics, survival analysis or general pension projection algorithms.

Insurance and pension administration systems must also remain separate from liability measurement.

### 16\. Integration with Contracts

Contracts owns the contractual definition of rights, obligations, payment conditions and agreements.

Liabilities consumes those definitions to manage the financial obligation resulting from the contract.

| Contract information   | Liability application            |
| ---------------------- | -------------------------------- |
| Principal terms        | Initial debt obligation          |
| Interest terms         | Interest accrual                 |
| Payment dates          | Repayment schedules              |
| Covenant conditions    | Compliance assessment            |
| Collateral agreement   | Secured obligation references    |
| Modification agreement | Liability reassessment           |
| Termination conditions | Derecognition assessment         |
| Guarantees             | Guaranteed obligation references |

A contract amendment must not silently rewrite historical liability measurements. It must trigger an appropriately authorised and historically traceable reassessment.

### 17\. Integration with Assets

Certain transactions create both an asset and a liability.

| Transaction                   | Assets responsibility       | Liabilities responsibility |
| ----------------------------- | --------------------------- | -------------------------- |
| Machinery purchased on credit | Machinery recognition       | Payment obligation         |
| Lease commencement            | Right-of-use asset          | Lease liability            |
| Environmental restoration     | Qualifying asset cost       | Restoration provision      |
| Mortgage-financed property    | Property measurement        | Mortgage debt              |
| Secured borrowing             | Pledged asset reference     | Secured debt               |
| Inventory bought on credit    | Inventory valuation         | Supplier obligation        |
| Pension plan                  | Applicable asset references | Pension obligation         |

Neither crate should directly modify the other's internal records.

Application orchestration must coordinate the operation using shared contracts and authoritative ledger posting.

### 18\. Integration with Ledger Core

The Liabilities crate produces financial effect proposals, not independently posted journals.

### Example: borrowing $10,000

| Account        | Debit   | Credit  |
| -------------- | ------- | ------- |
| Cash           | $10,000 |         |
| Loan liability |         | $10,000 |

### Example: accruing $100 interest

| Account                  | Debit | Credit |
| ------------------------ | ----- | ------ |
| Interest expense         | $100  |        |
| Accrued interest payable |       | $100   |

### Example: paying $500, including $100 interest

| Account                  | Debit | Credit |
| ------------------------ | ----- | ------ |
| Loan liability           | $400  |        |
| Accrued interest payable | $100  |        |
| Cash                     |       | $500   |

These are illustrative accounting treatments. Actual accounts and recognition rules must be resolved by Accounting.

### 18.1 Financial effect proposal

Every proposal must include a liability reference, operation identity, originating economic event, exact monetary effects, measurement basis, effective date, policy version, calculation evidence and expected record version.

Ledger Core retains ownership of authoritative journal posting, balancing, atomicity, durability, financial sequencing, posting idempotency and immutable financial history.

### 19\. Liability settlement

Settlement must support full, partial, advance, third-party, non-cash and legally permitted offset arrangements.

The domain must allocate settlements according to applicable contractual and accounting policies.

A payment may include principal, contractual interest, overdue interest, fees, penalties and other components.

Allocation order must not be hardcoded globally.

The Liabilities crate records settlement effects and consumes authoritative payment confirmation. It must not transfer money, operate payment rails or act as a payment intermediary.

### 20\. Debt restructuring and extinguishment

The domain must support refinancing, maturity extensions, payment deferrals, interest reductions, principal forgiveness, debt exchanges, debt-to-equity conversions and other authorised modifications.

A modification must be assessed under the applicable accounting policy to determine whether it changes the existing liability or requires derecognition and recognition of a new liability.

Historical terms, original measurements, modification evidence and resulting financial effects must remain available.

Debt forgiveness must not be implemented as deleting the outstanding balance.

### 21\. Sovereign and public-sector obligations

Vimbai must support governments, municipalities, public institutions and international organisations.

The Liabilities domain should support domestic debt, external debt, concessional financing, multilateral loans, bilateral loans, sovereign guarantees, municipal obligations and applicable social benefit obligations.

Treasury retains ownership of public financing strategy, debt sustainability analysis, liquidity planning and borrowing decisions.

Liabilities provides authoritative domain facts and measurement inputs to those capabilities.

Public-sector obligations must support multiple currencies, jurisdictions, reporting frameworks, funding arrangements and organisational hierarchies.

### 22\. Global accounting framework support

The following standards represent important design coverage targets.

| Standard        | Liability-specific relevance                      |
| --------------- | ------------------------------------------------- |
| IAS 1 / IFRS 18 | Applicable liability presentation requirements    |
| IAS 12          | Current and deferred tax liabilities              |
| IAS 19          | Employee benefit obligations                      |
| IAS 21          | Foreign currency liabilities                      |
| IAS 23          | Borrowing cost inputs                             |
| IAS 32          | Financial liability classification                |
| IAS 37          | Provisions and contingencies                      |
| IFRS 7          | Financial instrument disclosures                  |
| IFRS 9          | Financial liability measurement and derecognition |
| IFRS 13         | Fair value measurement inputs                     |
| IFRS 15         | Contract and refund liabilities                   |
| IFRS 16         | Lease liabilities                                 |
| IFRS 17         | Insurance contract liabilities                    |
| IPSAS 19        | Provisions and contingencies                      |
| IPSAS 39        | Employee benefits                                 |
| IPSAS 41        | Financial instruments                             |
| IPSAS 42        | Social benefits                                   |
| IPSAS 43        | Leases                                            |
| IPSAS 46        | Measurement                                       |
| IPSAS 47        | Revenue-related obligations                       |
| IPSAS 48        | Transfer expense-related obligations              |

National accounting standards, IFRS for SMEs and jurisdiction-specific regulatory frameworks must also be supported through versioned policy resolution.

The Liabilities crate must not hardcode one universal recognition policy for all frameworks.

This list is not a completed standards conformance audit.

### 23\. Historical reconstruction

Vimbai must distinguish effective time from recorded time.

For example, an organisation may receive a loan on 1 January but enter it into Vimbai on 5 January.

The system must be able to reconstruct both the economic liability position on 1 January and what the system actually knew on that date.

Every material liability measurement must preserve the applicable inputs, policy version, algorithm version, valuation references and rounding convention.

Historical corrections must use authorised adjustments rather than destructive replacement.

### 24\. Concurrency and consistency

Multiple users and devices may interact with the same obligation simultaneously.

| Concurrent operations              | Required behaviour                              |
| ---------------------------------- | ----------------------------------------------- |
| Two repayments                     | Prevent duplicate or excessive allocation       |
| Repayment and interest accrual     | Apply deterministic effective-time ordering     |
| Repayment and restructuring        | Validate liability version and applicable terms |
| Two loan registrations             | Detect duplicate originating obligations        |
| Provision revision and utilisation | Preserve consistent carrying amounts            |
| Settlement and forgiveness         | Prevent duplicate extinguishment                |
| Concurrent credit drawdowns        | Enforce applicable facility constraints         |
| Offline liability modifications    | Detect incompatible changes                     |

The domain defines its invariants and conflict semantics. Database and synchronisation infrastructure enforce durable coordination.

No financial conflict may be silently resolved through last-write-wins behaviour.

### 25\. Offline-first operation

An offline Vimbai device must be capable of performing authorised liability operations using locally available information.

Offline capabilities should include liability registration, repayment recording, local interest calculations, maturity queries, debt summaries and provisional measurement.

Operations dependent on unavailable exchange rates, expired policies, missing actuarial valuations or unconfirmed payment evidence must remain explicitly provisional or pending where appropriate.

### 26\. End-to-end security

Every liability operation must participate in Vimbai's zero-trust architecture.

Protected operations include origination, recognition, interest changes, restructuring, forgiveness, settlement, historical correction, collateral release and disclosure of sensitive creditor information.

Security decisions must use authoritative identity, RBAC, ABAC, book scope, organisation scope and applicable policy evidence.

Liabilities defines operation-specific attributes and invariants. The Security domain evaluates authorisation.

The crate must not independently implement authentication, cryptography, access-token management or security policy engines.

### 27\. Liability intelligence without AI

The Liabilities domain should provide deterministic, explainable facts and indicators to Vimbai Intelligence.

| Capability                     | Purpose                                         |
| ------------------------------ | ----------------------------------------------- |
| Duplicate obligation detection | Prevent repeated recognition                    |
| Maturity monitoring            | Identify approaching obligations                |
| Overdue detection              | Identify unpaid amounts                         |
| Interest anomaly detection     | Identify unexpected interest calculations       |
| Covenant assessment            | Identify potential breaches                     |
| Settlement discrepancies       | Identify inconsistent allocations               |
| Refinancing exposure inputs    | Support Treasury analysis                       |
| Foreign currency exposure      | Identify currency-sensitive obligations         |
| Stale valuation detection      | Identify measurements requiring reassessment    |
| Provision uncertainty          | Identify significant estimation uncertainty     |
| Debt concentration inputs      | Support portfolio risk assessment               |
| Reconciliation alerts          | Identify differences from authoritative records |

General reasoning, forecasting, cross-domain analysis and statistical engines remain outside Liabilities.

### 28\. Scalability and resource management

Individual

Personal loans, unpaid bills and household obligations.

Community

Member obligations, collective borrowing and shared commitments.

Business

Supplier obligations, financing, leases and provisions.

Financial institution

Deposit liabilities, issued debt and complex obligations.

Government

Sovereign borrowing, guarantees and public-sector obligations.

International organisation

Distributed, multi-currency and multi-jurisdiction portfolios.

The system must use incremental measurement, streaming queries, cursor-based pagination, bounded working memory, configurable batching, cancellation, backpressure and partition-aware processing.

There must be no hardcoded maximum number of liabilities, creditors, repayment schedules, liability classes or supported organisations in business logic.

Configurable operational and security limits remain necessary.

Billions of obligations constitute a scalability target requiring benchmark evidence, not an already established capability.

### 29\. Resilience and failure recovery

| Failure                       | Required response                                    |
| ----------------------------- | ---------------------------------------------------- |
| Application crash             | Resume or reconcile interrupted operations           |
| Database failure              | Preserve transaction integrity                       |
| Duplicate request             | Return the existing operation outcome                |
| Posting failure               | Do not mark the liability effect as posted           |
| Missing exchange rate         | Return an explicit unavailable or provisional result |
| Missing actuarial evidence    | Prevent unsupported authoritative measurement        |
| Synchronisation conflict      | Preserve competing evidence and require resolution   |
| Partial distributed operation | Resume durable coordination                          |
| Corrupted projection          | Reconstruct from authoritative records               |
| Organisation-specific failure | Isolate the affected organisation                    |

The Liabilities crate must not introduce independent recovery infrastructure. It must participate in Vimbai's shared persistence, transaction and recovery mechanisms.

### 30\. Migration from existing repository implementations

The creation of Liabilities must be treated as an architectural consolidation.

| Existing implementation   | Proposed treatment                                                                              |
| ------------------------- | ----------------------------------------------------------------------------------------------- |
| Treasury debt management  | Consolidate liability measurement and schedules; retain Treasury financing operations           |
| Payables purchases ledger | Retain creditor operational ownership and expose authoritative obligation facts                 |
| Payables expense claims   | Retain claim administration                                                                     |
| Accounting aged payables  | Reuse authoritative outstanding-obligation facts and retain presentation responsibilities       |
| Accounting accruals       | Consolidate liability-specific accrual behaviour; retain accounting recognition and prepayments |
| IFRS provisions           | Consolidate provision measurement and assessment                                                |
| IFRS lease accounting     | Separate liability measurement, asset measurement and accounting policy                         |
| IFRS lease management     | Preserve contract administration responsibilities                                               |
| Assets lease termination  | Coordinate asset derecognition and liability extinguishment                                     |
| Pension calculations      | Consolidate actuarial mathematics under Actuarial                                               |
| Tax provisions            | Retain tax computation; consume approved liability measurements                                 |
| Sovereign treasury        | Retain public financing strategy and treasury operations                                        |

No existing module should be removed until its callers, persistence records, API contracts, tests and replacement behaviour have been verified.

There must be one authoritative owner for each calculation and record type.

### 31\. Migration from external systems

Liabilities must support migration from existing accounting systems, spreadsheets, loan statements, creditor registers, handwritten records and financial documents.

OCR and multimodal extraction remain outside Liabilities.

The domain receives structured candidate obligations and validates original principal, outstanding amounts, accrued interest, maturity dates, historical settlements, contractual references and measurement evidence.

Imported historical obligations must reconcile with authorised opening ledger balances.

Historical journals already represented in opening balances must not be posted again.

### 32\. Proposed Cargo architecture

The package should inherit its edition, version, licensing and authorship from the existing Rust workspace.

A preliminary manifest would follow this pattern:

```toml
[package]
name = "vimbai_liabilities"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Universal liability lifecycle and measurement domain"

[dependencies]
vimbai_common = { path = "../../common" }
serde = { workspace = true }
```

The final dependencies must be reconciled with the actual workspace.

The proposed Actuarial, Contracts and Financial Instruments packages must not be added as functioning dependencies until their implementations exist and their contracts have been verified.

The crate should begin with:

```rust
#![forbid(unsafe_code)]
```

Persistence and other external operations should be exposed through appropriately owned interfaces rather than embedding database-specific behaviour into liability mathematics.

### 33\. Fundamental invariants

| Invariant                | Requirement                                                         |
| ------------------------ | ------------------------------------------------------------------- |
| Identity uniqueness      | One canonical identity per obligation                               |
| Scope integrity          | No unauthorised cross-book or cross-organisation mutation           |
| Principal conservation   | Principal movements reconcile with outstanding principal            |
| Settlement conservation  | Allocated amounts reconcile with confirmed consideration            |
| Interest integrity       | Interest follows applicable terms and policies                      |
| Currency integrity       | Incompatible currency amounts cannot be combined silently           |
| Measurement consistency  | Carrying amounts reconcile with authorised movements                |
| Historical integrity     | Confirmed history cannot be destructively rewritten                 |
| Posting integrity        | Unconfirmed financial effects cannot appear as posted               |
| Derecognition integrity  | Extinguishment requires appropriate evidence                        |
| Classification integrity | Current and non-current classifications follow applicable policies  |
| Recognition integrity    | Missing evidence cannot silently become recognised liability        |
| Schedule integrity       | Schedule revisions preserve contractual and historical traceability |

A credit balance arising from an overpayment must not be silently discarded or forced into a zero liability balance without appropriate treatment.

### 34\. Testing and verification

### Production acceptance criteria

0/22

Exact monetary measurement

Zero-interest and floating-rate borrowing

Irregular and partial repayments

Effective-interest measurement

Provision recognition and reversal

Contingency classification

Lease liability reassessment

Actuarial result integration

Pension and insurance liability movements

Foreign currency measurement

Debt restructuring and forgiveness

Settlement allocation conservation

Current and non-current classification

Historical reconstruction

Ledger reconciliation

Concurrent repayment safety

Offline conflict detection

Crash recovery

Cross-organisation isolation

Legacy migration

Large portfolio scalability

Accounting framework conformance

Proposed verification checklist. No tests have been executed or marked passed by this repository inspection.

Testing must include unit, integration, property-based, differential, regression, conformance, concurrency, fault-injection, security and performance tests.

### 35\. Documentation standards

Every substantive file must have an implementation contract specifying its purpose, ownership, dependencies, inputs, outputs, invariants, precision requirements, security considerations, concurrency semantics, failure handling, resource expectations, test requirements and freeze criteria.

Every design document must distinguish existing implementation evidence from proposed behaviour.

The final documentation structure must comply with the applicable repository `AGENTS.md` instructions and Vimbai's existing documentation standards.

### 36\. Implementation roadmap

| Phase | Required work                                                         |
| ----- | --------------------------------------------------------------------- |
| 1     | Complete inspection of all existing liability-related implementations |
| 2     | Inspect applicable repository instructions                            |
| 3     | Reconcile domain and common foundation boundaries                     |
| 4     | Establish canonical liability contracts                               |
| 5     | Create the Liabilities crate foundation                               |
| 6     | Consolidate debt measurement and repayment schedules                  |
| 7     | Correct floating-point monetary calculations                          |
| 8     | Consolidate provisions and contingencies                              |
| 9     | Implement lease liability integration                                 |
| 10    | Integrate employee, pension and insurance obligations                 |
| 11    | Implement specialised liability categories                            |
| 12    | Implement settlement and extinguishment                               |
| 13    | Integrate Accounting and Ledger Core                                  |
| 14    | Implement continuous and historical processing                        |
| 15    | Implement offline consistency and reconciliation                      |
| 16    | Complete compatibility and migration                                  |
| 17    | Verify security, concurrency and resilience                           |
| 18    | Execute standards conformance and scalability tests                   |
| 19    | Complete D4 readiness assessment                                      |
| 20    | Establish production readiness through implementation evidence        |

### 37\. Current readiness

Repository crate inventory

Complete

Existing liability-related files identified

Complete

Selected source inspection

Complete

Full source and consumer audit

Partial

Actuarial design existence verified

Complete

Dedicated Liabilities crate

Not found

Target architecture

Proposed

Implementation contracts

Pending

D4 readiness

Not established

Production implementation

Not performed

### 38\. Final architectural mandate

Vimbai Liabilities shall become a universal liability management and measurement domain capable of representing obligations from an informal household loan to complex multinational and sovereign financial liabilities.

It must preserve the following architectural relationship:

One liability identity. Multiple measurement bases. Continuous financial processing. Exact monetary arithmetic. Complete historical traceability. One authoritative ledger.

The dedicated Liabilities crate is architecturally justified, but its creation must consolidate existing responsibilities rather than duplicate them.

The repository inventory and selected source portions were inspected at the pinned commit, including the Actuarial, Contracts and Financial Instruments design introductions. The complete source audit, full design-document reconciliation and per-file implementation contracts remain necessary before this specification can be frozen at D4.



## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/liabilities/LIABILITIES-DESIGN.md:11](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/liabilities/LIABILITIES-DESIGN.md#L11).

Observed source: The pinned master places liability lifecycle, debt schedules, settlement allocation and reconciliation with Liabilities, separate from Ledger and Accounting ownership.

Required boundary: An obligation, proposed allocation, observed settlement and independent posting receipt must remain separately identified and scoped to the exact liability and currency; a matching amount alone cannot be considered paid or posted. No duplicate financial effects on recovery.

**File-specific proposed acceptance (NotRun):** Toy liability L has balance USD100, proposed allocation USD40, and a settlement receipt for different obligation M. Expected L retains confirmed balance USD100 and proposed allocation separately; neither payment nor posting inferred, NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns obligation and liability specification.

## Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

## Invariants

Revision 56 source observation at 2187ba166dcc (blob 98138de81585551ba67c2315772b5b2cda4d46e6): The domain directory has a design but no Rust crate manifest.
Proposed qualified behavior: Do not claim implementation; obligations keep immutable terms revisions and precise components; settlement/application/posting need owner evidence, not passage of a due date.

## Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
obligation and liability specification
   ↓
qualified reconciliation and treasury consumers
```

## Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

## Determinism

Pin approved revisions, units, method and stable ordering.

## Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

## Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

## Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

## Testing

Proposed acceptance IDs LQX07, LQX08, LQX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---





#### Revision 82: Evidence-qualified liability obligations and debt conversion

**Status:** planned; CE82 acceptance cases NotRun. The Liabilities implementation-at-pin is design-only.

1. Identify Book, authoritative debtor/creditor, instrument, obligation occurrence, exact currency and amount basis, terms revision, evidence cut and original operation. Keep offer, contracted obligation, drawdown observed, recognized carrying amount and posted receipt independent. Expose distinct absent, unsupported, verified zero and unknown. Pin calculation, calendar and benchmark profile to the effective terms; if the identified reset evidence is unavailable, report affected interval incomplete.
2. For a USD 100 repayment allocated 10 fee, 20 interest and 70 principal, conserve every native component and decrease principal only by 70. Require exact independently verified owner facts and both capacity/revision fences under an atomic effect plus outcome boundary; without it decline qualified writes. Recover missing result via original operation and reject changed material input. No debt record initiates payment. Keep proposed waiver and lender-authorized waiver separate, and preserve earlier measurement history under immutable versions.
3. Discharge evidence, observed cash, recognized changes and posted effects are independent. When considering a debt-for-equity conversion require qualified extinguished debt amount, authorized issuance and separately committed Ownership and ledger evidence under one correlation identity. Material partial evidence remains pending, never fabricated completion. Use separate recoverable intents when domain owners cannot share a transaction. Before implementing writes, pass backend recovery and owner-identity cutover tests; do not replace incompatible legacy views with inferential guesses.

### Rev137: Liabilities measurement, settlement and compatibility

[Acceptance and implementation gates](LIABILITIES-ACCEPTANCE-137.md): 442 remaining parsed Rust targets now have companion designs. This does not change code, approve owner policy or complete runtime acceptance.

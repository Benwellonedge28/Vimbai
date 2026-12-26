**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Pension and Retirement Infrastructure

### Comprehensive design document for `domains/pensions/`

The `vimbai_pensions` crate shall become Vimbai's authoritative domain for pension scheme administration, retirement savings, employee retirement benefits, pension funds, member entitlements, contributions, benefit obligations, retirement income and social security pension programmes.

It shall support individuals, households, employers, communities, pension administrators, financial institutions, governments and international organisations.

It shall accommodate funded and unfunded pension arrangements, private and public pension systems, defined benefit schemes, defined contribution schemes, hybrid arrangements and future pension models without requiring the entire crate to be rewritten.

Pensions shall manage pension schemes and their economic lifecycle. Actuarial shall perform actuarial mathematics. Investment shall manage investment portfolios. Accounting shall determine financial recognition. Ledger Core shall protect authoritative financial recording.

### 1\. Repository verification

I inspected the repository through the Repository Manager, including all three pages of the current domain directory inventory.

| Attribute               | Specification                                                           |
| ----------------------- | ----------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                                  |
| Inspected commit        | 14082a193b1a5dabb83f7cbe768c62e02fbed801                                |
| Proposed location       | rust/crates/domains/pensions/                                           |
| Proposed package        | vimbai_pensions                                                         |
| Design document         | PENSIONS-DESIGN.md                                                      |
| Architectural layer     | Specialist economic domain                                              |
| Language                | Safe Rust                                                               |
| Target design readiness | D4                                                                      |
| Deployment              | Offline, mobile, desktop, self-hosted, cloud, distributed and federated |

[Inspect the verified repository snapshot](https://github.com/Benwellonedge28/Vimbai/tree/14082a193b1a5dabb83f7cbe768c62e02fbed801/rust/crates/domains).

The inspected domain directory contains 291 entries. There is currently no standalone `domains/pensions/` directory in that snapshot.

The repository already contains pension-related functionality elsewhere. Therefore, the new pensions crate must consolidate appropriate domain responsibilities rather than independently reimplement existing pension mathematics, payroll benefits or accounting calculations.

The repository also now contains design documents for assets, liabilities, ownership, investment, insurance, risk and treasury. The pensions design must respect their respective boundaries.

### 1.1 Verified pension-related repository structure

```text
rust/crates/
│
├── common/
│   └── actuarial/
│       └── ACTUARIAL-DESIGN.md
│
├── calculations/
│   ├── equity_payroll/
│   │   └── src/
│   │       └── pension.rs
│   └── group_accounting/
│       └── src/
│           └── pension.rs
│
├── domains/
│   ├── accounting/
│   ├── assets/
│   ├── equity/
│   ├── finance/
│   ├── insurance/
│   │   └── INSURANCE-DESIGN.md
│   ├── investment/
│   │   └── INVESTMENT-DESIGN.md
│   ├── liabilities/
│   │   └── LIABILITIES-DESIGN.md
│   ├── ownership/
│   │   └── OWNERSHIP-DESIGN.md
│   ├── payroll/
│   │   └── src/
│   │       ├── lib.rs
│   │       └── benefits.rs
│   ├── risk/
│   └── treasury/
│
└── kernel/
    └── ledger-core/
        └── src/
            ├── lib.rs
            ├── analytics.rs
            ├── double_entry.rs
            ├── hash_chain.rs
            └── reversal.rs
```

### 1.2 Actual source findings

| Existing component                   | Verified functionality                                                                  |
| ------------------------------------ | --------------------------------------------------------------------------------------- |
| equity_payroll/src/pension.rs        | Defined benefit obligation movements, plan assets, funded position and pension expenses |
| group_accounting/src/pension.rs      | Similar defined benefit calculations, net interest and balance sheet information        |
| payroll/src/benefits.rs              | Benefit plans, employee enrolment, contribution percentages and beneficiary information |
| common/actuarial/ACTUARIAL-DESIGN.md | Proposed actuarial mathematical infrastructure                                          |
| kernel/ledger-core/src/lib.rs        | Double-entry validation, hash-chain verification and reversal validation                |

### 1.3 Existing weaknesses requiring reconciliation

### A. Duplicated pension accounting calculations

Both calculation crates implement substantially similar pension obligation and plan asset roll-forward calculations.

There must be one authoritative implementation of each accounting calculation.

The new pensions crate must not introduce a third competing implementation.

### B. Floating-point monetary calculations

Both existing pension calculation implementations use `f64` for monetary amounts.

The target architecture shall use Vimbai's authoritative exact monetary representation for:

* Contributions.

* Pension balances.

* Benefit payments.

* Plan assets.

* Pension obligations.

* Expenses.

* Transfers.

* Settlement amounts.

* Administrative fees.

Actuarial probability calculations may use appropriate numerical representations under explicitly documented precision and error contracts.

### C. Incorrect distinction between zero and missing values

Both inspected pension calculation functions substitute expected investment returns when actual investment returns equal zero.

A genuine zero investment return is valid financial information.

The target implementation shall distinguish:

```rust
enum Observation<T> {
    Observed(T),
    Estimated(T),
    Unavailable,
    NotApplicable,
}
```

An observed zero must never silently become an estimated positive return.

### D. Premature monetary rounding

The existing calculation implementations round monetary outputs through shared rounding helpers.

The target architecture must preserve authoritative monetary precision and apply rounding only at explicitly defined contractual, accounting, settlement or presentation boundaries.

### E. Limited pension administration

The inspected payroll implementation provides general benefit administration, including pension enrolment.

It does not establish the existence of a comprehensive pension scheme administration engine.

Payroll shall remain responsible for employment and payroll operations. Pensions shall own pension-specific membership, contribution allocation, entitlement and retirement administration.

### F. Accounting correctness

The existing pension roll-forward functions require specialist reconciliation against applicable employee benefit accounting standards, including the treatment of net interest, remeasurements and asset ceilings.

Their current presence must not be interpreted as verified IAS 19 compliance.

### 2\. Fundamental architectural mandate

The pensions crate shall:

* Use Safe Rust exclusively for its own implementation.

* Operate offline without compulsory external services.

* Support independent self-hosting.

* Support distributed and federated pension administration.

* Remain independent of particular countries, currencies and pension providers.

* Support historically reproducible pension calculations.

* Preserve complete member and scheme histories.

* Support continuous pension reporting.

* Prevent unauthorised changes to pension entitlements.

* Avoid arbitrary hardcoded business limits.

* Support configurable and versioned pension rules.

* Support deterministic processing under declared execution conditions.

* Maintain organisational and Book isolation.

* Avoid circular dependencies.

* Remain independently testable.

* Support international interoperability.

* Preserve financial correctness across migrations and upgrades.

* Scale from one member to national and multinational pension systems.

Resource consumption shall remain bounded through configurable execution budgets, pagination, streaming, backpressure and workload isolation rather than arbitrary fixed business limits.

### 3\. Universal pension coverage

| Pension category                | Required support                                                      |
| ------------------------------- | --------------------------------------------------------------------- |
| Personal retirement             | Individual retirement accounts and savings plans                      |
| Occupational pensions           | Employer-sponsored retirement arrangements                            |
| Defined benefit                 | Salary-based, service-based and formula-based benefits                |
| Defined contribution            | Individual contribution-based retirement balances                     |
| Hybrid pensions                 | Combined benefit and contribution arrangements                        |
| Cash balance                    | Notional balances and guaranteed crediting arrangements               |
| Collective defined contribution | Pooled retirement benefits                                            |
| Government pensions             | Civil service, military and public employee schemes                   |
| Social security                 | National retirement and social protection programmes                  |
| Pay-as-you-go                   | Current contributions financing current benefits                      |
| Fully funded                    | Benefits supported by accumulated plan assets                         |
| Partially funded                | Mixed funding arrangements                                            |
| Unfunded                        | Benefits financed through future sponsor resources                    |
| Multi-employer                  | Shared schemes across multiple employers                              |
| Community pensions              | Community-based retirement arrangements                               |
| Cooperative pensions            | Cooperative and mutual retirement systems                             |
| Informal-sector pensions        | Flexible contributions for informal workers                           |
| Micro-pensions                  | Small and irregular retirement contributions                          |
| International pensions          | Cross-border employment and retirement arrangements                   |
| Survivor pensions               | Benefits payable to eligible survivors                                |
| Disability pensions             | Retirement-related disability benefits                                |
| Deferred pensions               | Benefits payable after a future qualifying event                      |
| Annuity arrangements            | Retirement income through applicable insurance contracts              |
| Custom pensions                 | Versioned jurisdiction-specific or organisation-specific arrangements |

New pension models shall be supported through extensible definitions and rule contracts, not through an exhaustive hardcoded list.

### 4\. Complete proposed directory structure

The following is the target structure, not a claim that these files currently exist.

### 4.1 Crate root

```text
rust/crates/domains/pensions/
├── Cargo.toml
├── README.md
├── PENSIONS-DESIGN.md
├── CHANGELOG.md
├── SECURITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── CONFORMANCE.md
├── src/
├── schemas/
├── data/
├── contracts/
├── docs/
├── examples/
├── tests/
└── benches/
```

### 4.2 Root source structure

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
├── schemes/
├── governance/
├── sponsors/
├── membership/
├── beneficiaries/
├── eligibility/
├── employment/
├── contributions/
├── member_accounts/
├── service/
├── vesting/
├── entitlements/
├── benefits/
├── retirement/
├── annuities/
├── transfers/
├── withdrawals/
├── portability/
├── funding/
├── pension_assets/
├── pension_obligations/
├── actuarial_integration/
├── valuation_integration/
├── investment_integration/
├── treasury_integration/
├── insurance_integration/
├── risk_integration/
├── payroll_integration/
├── liabilities_integration/
├── ownership_integration/
├── social_security/
├── international/
├── settlements/
├── reconciliation/
├── accounting_integration/
├── economic_events/
├── reporting/
├── projections/
├── compliance/
├── taxation_integration/
├── operations/
├── workflows/
├── approvals/
├── evidence/
├── audit_integration/
├── security_integration/
├── privacy/
├── persistence/
├── concurrency/
├── offline/
├── synchronisation/
├── recovery/
├── interoperability/
├── migration/
├── compatibility/
├── validation/
├── diagnostics/
└── verification/
```

### 5\. Foundation infrastructure

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── scope.rs
├── context.rs
├── versioning.rs
├── effective_dates.rs
├── lifecycle.rs
├── invariants.rs
├── quantities.rs
├── precision.rs
├── provenance.rs
├── result.rs
└── extensions.rs
```

The foundation shall define pension-specific identifiers and contracts without duplicating common infrastructure.

Examples:

```rust
pub struct PensionSchemeId(/* canonical ID */);
pub struct PensionMemberId(/* canonical ID */);
pub struct PensionEntitlementId(/* canonical ID */);
pub struct ContributionId(/* canonical ID */);
pub struct BenefitAwardId(/* canonical ID */);
pub struct PensionValuationId(/* canonical ID */);
```

These are conceptual interface definitions. Their underlying identifier representation must follow Vimbai's established common identifier contracts.

Every pension record shall identify its applicable scheme, Book, organisation, effective date and revision.

### 6\. Pension scheme administration

```text
src/schemes/
├── mod.rs
├── definition.rs
├── registration.rs
├── classification.rs
├── registry.rs
├── lifecycle.rs
├── configuration.rs
├── amendment.rs
├── consolidation.rs
├── merger.rs
├── separation.rs
├── suspension.rs
├── termination.rs
├── wind_up.rs
│
├── types/
│   ├── mod.rs
│   ├── defined_benefit.rs
│   ├── defined_contribution.rs
│   ├── hybrid.rs
│   ├── cash_balance.rs
│   ├── collective.rs
│   ├── occupational.rs
│   ├── personal.rs
│   ├── public_sector.rs
│   ├── social_security.rs
│   ├── cooperative.rs
│   ├── community.rs
│   ├── micro_pension.rs
│   └── custom.rs
│
├── rules/
│   ├── mod.rs
│   ├── rule_set.rs
│   ├── rule_version.rs
│   ├── eligibility.rs
│   ├── contributions.rs
│   ├── benefits.rs
│   ├── retirement.rs
│   ├── vesting.rs
│   ├── indexation.rs
│   ├── transfers.rs
│   ├── withdrawals.rs
│   ├── exceptions.rs
│   ├── precedence.rs
│   └── evaluation.rs
│
└── history/
    ├── mod.rs
    ├── amendments.rs
    ├── historical_rules.rs
    ├── snapshots.rs
    └── reconstruction.rs
```

A scheme shall support multiple employers, membership categories, currencies, benefit structures, funding arrangements and effective-dated rule versions.

Changing a retirement age, contribution rate or benefit formula shall not overwrite historical scheme rules.

Historical entitlements must remain reproducible using the rules applicable to their original effective dates.

### 7\. Pension governance

```text
src/governance/
├── mod.rs
├── governance_structure.rs
├── governing_documents.rs
├── trustees.rs
├── administrators.rs
├── fiduciaries.rs
├── committees.rs
├── appointments.rs
├── mandates.rs
├── delegated_authority.rs
├── resolutions.rs
├── conflicts_of_interest.rs
├── governance_reviews.rs
├── policy_references.rs
└── succession.rs
```

Pensions shall manage scheme-specific governance relationships.

Identity verification, permission enforcement, cryptographic signatures and general approval mechanisms shall remain with their authoritative infrastructure.

### 8\. Employers and pension sponsors

```text
src/sponsors/
├── mod.rs
├── sponsor.rs
├── employer.rs
├── participating_employer.rs
├── sponsor_registration.rs
├── participation_agreement.rs
├── contribution_obligation.rs
├── funding_commitment.rs
├── sponsor_guarantee.rs
├── sponsor_withdrawal.rs
├── sponsor_insolvency.rs
├── multi_employer.rs
├── successor_sponsor.rs
└── history.rs
```

A pension scheme may serve multiple employers, organisations or government institutions.

Employer failure must not automatically destroy or invalidate unrelated member entitlements.

Sponsor obligations shall be linked to the Liabilities domain where appropriate.

### 9\. Membership administration

```text
src/membership/
├── mod.rs
├── member.rs
├── registration.rs
├── enrolment.rs
├── membership_number.rs
├── membership_class.rs
├── membership_status.rs
├── membership_period.rs
├── suspension.rs
├── reactivation.rs
├── termination.rs
├── duplicate_resolution.rs
├── member_merge.rs
├── member_split.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── prospective.rs
│   ├── active.rs
│   ├── deferred.rs
│   ├── retired.rs
│   ├── deceased.rs
│   ├── transferred.rs
│   └── closed.rs
│
└── records/
    ├── mod.rs
    ├── profile_reference.rs
    ├── employment_reference.rs
    ├── contact_reference.rs
    ├── contribution_history.rs
    ├── entitlement_history.rs
    └── membership_history.rs
```

Membership shall be independent of employment.

A person may simultaneously participate in several pension schemes, including schemes in different jurisdictions.

The pensions crate shall reference authoritative identity records rather than create a competing identity database.

### 10\. Beneficiaries and survivors

```text
src/beneficiaries/
├── mod.rs
├── beneficiary.rs
├── nomination.rs
├── nomination_revision.rs
├── allocation.rs
├── dependant.rs
├── spouse.rs
├── child.rs
├── survivor.rs
├── contingent_beneficiary.rs
├── estate_reference.rs
├── guardianship_reference.rs
├── eligibility.rs
├── evidence.rs
├── dispute.rs
├── revocation.rs
└── history.rs
```

The domain shall support multiple beneficiaries, conditional allocations, survivor entitlements, dependant benefits and jurisdiction-specific succession arrangements.

Beneficiary nominations shall not automatically override applicable legal rights.

Disputed or incomplete beneficiary information must result in an explicit review state rather than an automatic distribution.

### 11\. Eligibility and qualification

```text
src/eligibility/
├── mod.rs
├── eligibility_rule.rs
├── evaluation.rs
├── age_requirement.rs
├── employment_requirement.rs
├── service_requirement.rs
├── contribution_requirement.rs
├── residency_requirement.rs
├── membership_requirement.rs
├── income_requirement.rs
├── disability_requirement.rs
├── dependant_requirement.rs
├── qualifying_period.rs
├── waiting_period.rs
├── exceptions.rs
├── evidence.rs
└── decision.rs
```

Eligibility shall be evaluated against versioned rules.

A decision shall include its effective date, rule version, supporting evidence, unresolved conditions and explanation.

No universal retirement age, qualifying period or minimum contribution amount shall be hardcoded.

### 12\. Employment and pensionable earnings

```text
src/employment/
├── mod.rs
├── employment_reference.rs
├── employment_period.rs
├── employment_status.rs
├── pensionable_employment.rs
├── pensionable_earnings.rs
├── qualifying_earnings.rs
├── salary_history.rs
├── final_salary.rs
├── average_salary.rs
├── career_average.rs
├── salary_adjustment.rs
├── employment_break.rs
├── multiple_employment.rs
├── secondment.rs
├── cross_border_employment.rs
└── reconciliation.rs
```

Payroll shall provide authoritative employment earnings and deductions.

Pensions shall determine which earnings qualify under a particular pension scheme.

For example, different schemes may include or exclude bonuses, allowances, overtime and commissions.

### 13\. Contributions

```text
src/contributions/
├── mod.rs
├── contribution.rs
├── contribution_period.rs
├── contribution_schedule.rs
├── contribution_assessment.rs
├── contribution_receipt.rs
├── contribution_status.rs
├── contribution_history.rs
│
├── types/
│   ├── mod.rs
│   ├── employee.rs
│   ├── employer.rs
│   ├── voluntary.rs
│   ├── additional_voluntary.rs
│   ├── government.rs
│   ├── third_party.rs
│   ├── matching.rs
│   ├── salary_sacrifice.rs
│   ├── irregular.rs
│   └── catch_up.rs
│
├── assessment/
│   ├── mod.rs
│   ├── percentage_based.rs
│   ├── fixed_amount.rs
│   ├── tiered.rs
│   ├── earnings_based.rs
│   ├── contribution_ceiling.rs
│   ├── contribution_floor.rs
│   ├── exemptions.rs
│   ├── adjustments.rs
│   └── proration.rs
│
├── allocation/
│   ├── mod.rs
│   ├── member_allocation.rs
│   ├── employer_allocation.rs
│   ├── fund_allocation.rs
│   ├── reserve_allocation.rs
│   ├── expense_allocation.rs
│   ├── unallocated.rs
│   └── correction.rs
│
├── arrears/
│   ├── mod.rs
│   ├── outstanding.rs
│   ├── overdue.rs
│   ├── missed_contribution.rs
│   ├── late_interest.rs
│   ├── penalties.rs
│   ├── recovery_plan.rs
│   └── write_off_request.rs
│
└── reconciliation/
    ├── mod.rs
    ├── payroll.rs
    ├── employer_schedule.rs
    ├── receipts.rs
    ├── member_allocations.rs
    ├── unmatched.rs
    └── discrepancies.rs
```

The contribution lifecycle shall distinguish assessed, deducted, due, received, reconciled, allocated, corrected and refunded contributions.

A payroll deduction does not prove that the pension fund received the money.

This distinction is particularly important for protecting employees from unremitted employer contributions.

### 14\. Member pension accounts

```text
src/member_accounts/
├── mod.rs
├── account.rs
├── account_type.rs
├── account_status.rs
├── account_components.rs
├── balance_projection.rs
├── opening_position.rs
├── contribution_position.rs
├── vested_position.rs
├── unvested_position.rs
├── transferable_position.rs
├── withdrawal_position.rs
│
├── allocation/
│   ├── mod.rs
│   ├── contribution_allocation.rs
│   ├── investment_allocation.rs
│   ├── return_allocation.rs
│   ├── expense_allocation.rs
│   └── reserve_allocation.rs
│
├── unitisation/
│   ├── mod.rs
│   ├── unit_reference.rs
│   ├── unit_allocation.rs
│   ├── unit_redemption.rs
│   ├── unit_balance.rs
│   ├── unit_price_reference.rs
│   └── residual_allocation.rs
│
└── history/
    ├── mod.rs
    ├── movements.rs
    ├── snapshots.rs
    ├── statements.rs
    └── reconstruction.rs
```

Member accounts shall represent pension-specific economic positions and entitlements.

They shall not constitute a second general ledger.

All authoritative financial movements must reconcile with Accounting and Ledger Core.

For defined benefit arrangements, the member's accrued entitlement must not be incorrectly represented as an individually owned investment balance.

### 15\. Pensionable service

```text
src/service/
├── mod.rs
├── service_period.rs
├── pensionable_service.rs
├── qualifying_service.rs
├── credited_service.rs
├── purchased_service.rs
├── transferred_service.rs
├── continuous_service.rs
├── interrupted_service.rs
├── part_time_service.rs
├── military_service.rs
├── maternity_service.rs
├── disability_service.rs
├── unpaid_leave.rs
├── service_adjustment.rs
├── overlapping_periods.rs
├── aggregation.rs
└── verification.rs
```

Service calculations must consume the common Calendar and Units infrastructure.

The domain shall define which service periods qualify, not independently implement calendar arithmetic.

Overlapping employment periods must not automatically create duplicate pensionable service.

### 16\. Vesting and preservation

```text
src/vesting/
├── mod.rs
├── vesting_rule.rs
├── vesting_schedule.rs
├── immediate.rs
├── cliff.rs
├── graded.rs
├── conditional.rs
├── accelerated.rs
├── partial.rs
├── forfeiture.rs
├── preservation.rs
├── reinstatement.rs
├── protected_rights.rs
└── evaluation.rs
```

The domain shall distinguish:

| Position    | Meaning                                                      |
| ----------- | ------------------------------------------------------------ |
| Accrued     | Benefit earned under applicable rules                        |
| Vested      | Benefit no longer subject to specified forfeiture conditions |
| Unvested    | Benefit subject to remaining conditions                      |
| Preserved   | Benefit retained for future payment                          |
| Payable     | Benefit currently due                                        |
| Transferred | Benefit moved to another qualifying arrangement              |
| Settled     | Obligation discharged through an authorised settlement       |

These positions shall be independently traceable.

### 17\. Pension entitlements

```text
src/entitlements/
├── mod.rs
├── entitlement.rs
├── entitlement_component.rs
├── entitlement_status.rs
├── accrued_entitlement.rs
├── projected_entitlement.rs
├── vested_entitlement.rs
├── deferred_entitlement.rs
├── protected_entitlement.rs
├── guaranteed_entitlement.rs
├── contingent_entitlement.rs
├── entitlement_adjustment.rs
├── entitlement_dispute.rs
├── entitlement_reconstruction.rs
│
├── calculation/
│   ├── mod.rs
│   ├── formula_definition.rs
│   ├── formula_inputs.rs
│   ├── rule_evaluation.rs
│   ├── service_based.rs
│   ├── salary_based.rs
│   ├── career_average.rs
│   ├── points_based.rs
│   ├── contribution_based.rs
│   ├── guaranteed_minimum.rs
│   └── calculation_evidence.rs
│
└── protection/
    ├── mod.rs
    ├── accrued_rights.rs
    ├── historical_rights.rs
    ├── transitional_rights.rs
    ├── grandfathering.rs
    └── amendment_impact.rs
```

Pensions shall evaluate contractual entitlement formulas.

Actuarial shall calculate the uncertain future value and probability-weighted consequences of those entitlements.

Accounting shall determine how resulting obligations are recognised.

### 18\. Pension benefits

```text
src/benefits/
├── mod.rs
├── benefit.rs
├── benefit_type.rs
├── benefit_award.rs
├── benefit_application.rs
├── benefit_assessment.rs
├── benefit_schedule.rs
├── benefit_status.rs
├── benefit_revision.rs
│
├── retirement/
│   ├── mod.rs
│   ├── normal_retirement.rs
│   ├── early_retirement.rs
│   ├── late_retirement.rs
│   ├── phased_retirement.rs
│   ├── partial_retirement.rs
│   └── compulsory_retirement.rs
│
├── survivor/
│   ├── mod.rs
│   ├── spouse_benefit.rs
│   ├── dependant_benefit.rs
│   ├── orphan_benefit.rs
│   ├── death_benefit.rs
│   └── guaranteed_period.rs
│
├── disability/
│   ├── mod.rs
│   ├── disability_pension.rs
│   ├── temporary_disability.rs
│   ├── permanent_disability.rs
│   ├── incapacity_retirement.rs
│   └── reassessment.rs
│
├── payment_forms/
│   ├── mod.rs
│   ├── periodic_income.rs
│   ├── lump_sum.rs
│   ├── partial_lump_sum.rs
│   ├── programmed_withdrawal.rs
│   ├── deferred_income.rs
│   └── annuity_reference.rs
│
└── adjustments/
    ├── mod.rs
    ├── indexation.rs
    ├── inflation_adjustment.rs
    ├── cost_of_living.rs
    ├── discretionary_increase.rs
    ├── guaranteed_increase.rs
    ├── reduction.rs
    ├── commutation.rs
    └── correction.rs
```

Benefit awards shall be versioned, authorised and supported by evidence.

Changes must preserve the previous award, the reason for adjustment and the resulting financial consequences.

### 19\. Retirement administration

```text
src/retirement/
├── mod.rs
├── retirement_application.rs
├── retirement_date.rs
├── retirement_options.rs
├── retirement_eligibility.rs
├── retirement_assessment.rs
├── retirement_election.rs
├── retirement_award.rs
├── retirement_transition.rs
├── retirement_income_plan.rs
├── deferred_retirement.rs
├── phased_retirement.rs
├── return_to_employment.rs
├── retirement_cancellation.rs
├── retirement_revision.rs
└── history.rs
```

The domain shall support retirement planning and actual retirement administration while distinguishing projected benefits from approved benefits.

A projection shall never automatically become a payable pension award.

### 20\. Annuities

```text
src/annuities/
├── mod.rs
├── annuity_reference.rs
├── annuity_option.rs
├── annuity_election.rs
├── annuity_purchase_request.rs
├── annuity_income_reference.rs
├── guarantee_period.rs
├── survivor_option.rs
├── escalation_option.rs
├── provider_reference.rs
├── contract_reconciliation.rs
└── termination.rs
```

Pensions shall administer retirement annuity elections and relationships.

The boundaries shall be:

| Component             | Responsibility                                            |
| --------------------- | --------------------------------------------------------- |
| Pensions              | Member election and retirement benefit coordination       |
| Insurance             | Insurer-issued annuity contract administration            |
| Actuarial             | Life-contingent annuity mathematics                       |
| Financial Instruments | Applicable instrument definitions                         |
| Contracts             | Contractual rights and obligations                        |
| Treasury              | Funding coordination                                      |
| Accounting            | Financial treatment                                       |
| Ledger Core           | Authoritative journal validation and recording guarantees |

### 21\. Transfers and portability

```text
src/transfers/
├── mod.rs
├── transfer_request.rs
├── transfer_in.rs
├── transfer_out.rs
├── internal_transfer.rs
├── external_transfer.rs
├── partial_transfer.rs
├── bulk_transfer.rs
├── transfer_value.rs
├── transfer_eligibility.rs
├── transfer_authorisation.rs
├── transfer_confirmation.rs
├── transfer_reconciliation.rs
├── failed_transfer.rs
└── transfer_history.rs

src/portability/
├── mod.rs
├── preserved_rights.rs
├── portability_agreement.rs
├── service_credit_transfer.rs
├── entitlement_transfer.rs
├── cross_scheme.rs
├── cross_employer.rs
├── cross_jurisdiction.rs
├── reciprocal_arrangement.rs
└── verification.rs
```

Transfers shall preserve the originating scheme, receiving scheme, member entitlement, transfer value, currency, authorisation and settlement evidence.

A transfer request must not be treated as completed until appropriate confirmation exists.

Vimbai shall support recording and coordinating pension transfers without requiring Vimbai itself to become a money-transfer service.

### 22\. Withdrawals and refunds

```text
src/withdrawals/
├── mod.rs
├── withdrawal_request.rs
├── withdrawal_eligibility.rs
├── partial_withdrawal.rs
├── full_withdrawal.rs
├── hardship_withdrawal.rs
├── early_withdrawal.rs
├── retirement_withdrawal.rs
├── contribution_refund.rs
├── excess_contribution_refund.rs
├── employer_refund.rs
├── withdrawal_restrictions.rs
├── withholding_reference.rs
├── approval.rs
├── cancellation.rs
└── reconciliation.rs
```

Withdrawals shall be governed by applicable scheme rules, contractual restrictions, legislation and authorisation requirements.

The domain must not assume that every pension balance is freely withdrawable.

### 23\. Pension funding

```text
src/funding/
├── mod.rs
├── funding_arrangement.rs
├── funding_policy.rs
├── funding_position.rs
├── funding_ratio.rs
├── funding_target.rs
├── funding_requirement.rs
├── funding_deficit.rs
├── funding_surplus.rs
├── funding_schedule.rs
│
├── models/
│   ├── mod.rs
│   ├── fully_funded.rs
│   ├── partially_funded.rs
│   ├── unfunded.rs
│   ├── pay_as_you_go.rs
│   ├── collective_funding.rs
│   └── hybrid_funding.rs
│
├── recovery/
│   ├── mod.rs
│   ├── deficit_recovery_plan.rs
│   ├── additional_contributions.rs
│   ├── sponsor_commitment.rs
│   ├── recovery_schedule.rs
│   └── progress_monitoring.rs
│
└── assessment/
    ├── mod.rs
    ├── funding_valuation.rs
    ├── regulatory_basis.rs
    ├── solvency_basis.rs
    ├── ongoing_basis.rs
    ├── wind_up_basis.rs
    └── comparison.rs
```

A funding assessment must identify its measurement basis.

An accounting valuation, regulatory funding valuation and wind-up valuation may produce different valid results.

They must never be silently substituted for one another.

### Illustrative pension funding assessment

Eligible plan assets

### $850 million

Measured obligations

### $1 billion

85% funded

15% shortfall

Funding deficit

### $150 million

Illustrative values, not actual Vimbai pension fund data.

The pensions domain shall interpret the funding position using the applicable scheme and regulatory rules. Risk and Actuarial shall supply appropriate assessments and mathematical evidence.

### 24\. Pension plan assets

```text
src/pension_assets/
├── mod.rs
├── plan_asset_reference.rs
├── eligible_plan_assets.rs
├── restricted_assets.rs
├── segregated_assets.rs
├── pooled_assets.rs
├── custody_reference.rs
├── asset_allocation_reference.rs
├── asset_position.rs
├── asset_movements.rs
├── investment_return_reference.rs
├── asset_expenses.rs
├── asset_reconciliation.rs
├── sponsor_asset_separation.rs
└── historical_position.rs
```

Pensions shall identify which assets support particular pension obligations.

It shall not independently implement asset registers, investment portfolios, market pricing or ownership registries.

Those remain with Assets, Investment, Market Data and Ownership.

### 25\. Pension obligations

```text
src/pension_obligations/
├── mod.rs
├── obligation_reference.rs
├── accrued_benefit_obligation.rs
├── projected_benefit_obligation.rs
├── defined_benefit_obligation.rs
├── contribution_obligation.rs
├── survivor_obligation.rs
├── disability_obligation.rs
├── guaranteed_obligation.rs
├── deferred_obligation.rs
├── contingent_obligation.rs
├── obligation_movements.rs
├── obligation_settlement.rs
├── obligation_reconciliation.rs
└── obligation_history.rs
```

Pensions shall own pension-specific obligation semantics.

Liabilities shall own the general liability lifecycle and applicable obligation records.

Accounting shall determine recognition, measurement and presentation.

The same obligation must not become multiple independently recognised liabilities simply because several domains reference it.

### 26\. Actuarial integration

This is one of the most important architectural boundaries.

The actual repository now contains `common/actuarial/ACTUARIAL-DESIGN.md`, which explicitly assigns actuarial mathematical models to Actuarial rather than pension administration.

The pensions crate shall consume those mathematical capabilities.

```text
src/actuarial_integration/
├── mod.rs
├── actuarial_request.rs
├── actuarial_result.rs
├── actuarial_provider.rs
├── valuation_basis.rs
├── model_reference.rs
├── assumption_reference.rs
├── assumption_set.rs
├── calculation_context.rs
│
├── population/
│   ├── mod.rs
│   ├── member_population.rs
│   ├── active_population.rs
│   ├── deferred_population.rs
│   ├── retired_population.rs
│   ├── survivor_population.rs
│   ├── cohort_preparation.rs
│   └── data_quality.rs
│
├── assumptions/
│   ├── mod.rs
│   ├── mortality_reference.rs
│   ├── longevity_reference.rs
│   ├── disability_reference.rs
│   ├── withdrawal_reference.rs
│   ├── retirement_reference.rs
│   ├── salary_growth_reference.rs
│   ├── inflation_reference.rs
│   ├── discount_rate_reference.rs
│   └── expense_reference.rs
│
├── valuations/
│   ├── mod.rs
│   ├── defined_benefit_request.rs
│   ├── projected_unit_credit_request.rs
│   ├── funding_request.rs
│   ├── transfer_value_request.rs
│   ├── commutation_request.rs
│   ├── annuity_request.rs
│   └── demographic_request.rs
│
└── results/
    ├── mod.rs
    ├── obligation_result.rs
    ├── service_cost_result.rs
    ├── demographic_result.rs
    ├── sensitivity_result.rs
    ├── experience_result.rs
    ├── uncertainty_result.rs
    ├── reconciliation.rs
    └── evidence.rs
```

### 26.1 What Actuarial owns

| Capability                        | Authoritative crate                           |
| --------------------------------- | --------------------------------------------- |
| Mortality tables                  | Actuarial                                     |
| Survival probabilities            | Actuarial                                     |
| Life expectancy                   | Actuarial                                     |
| Longevity models                  | Actuarial                                     |
| Disability probabilities          | Actuarial                                     |
| Multiple decrement models         | Actuarial                                     |
| Life-contingent cash flows        | Actuarial                                     |
| Projected unit credit mathematics | Actuarial                                     |
| Pension actuarial cost methods    | Actuarial                                     |
| Actuarial commutation factors     | Actuarial                                     |
| Demographic projections           | Actuarial                                     |
| Probability distributions         | Statistics                                    |
| Numerical optimisation            | Statistics or designated numerical foundation |
| Discount factors                  | Financial Mathematics                         |
| Pension membership administration | Pensions                                      |
| Benefit awards                    | Pensions                                      |
| Pension scheme rules              | Pensions                                      |
| Accounting recognition            | Accounting                                    |

### 26.2 Defined benefit calculation example

An illustrative pension scheme promises an annual pension based on:

B=S\\times Y\\times a

Where:

| Symbol | Meaning                        |
| ------ | ------------------------------ |
|        | Annual contractual pension     |
|        | Applicable pensionable salary  |
|        | Qualifying pensionable service |
|        | Scheme-specific accrual rate   |

Pensions shall evaluate the contractual formula.

Actuarial shall evaluate the probability-weighted future cash flows associated with the entitlement.

Financial Mathematics shall provide applicable discounting operations.

A simplified expected present value may be represented as:

PV=\\sum_t B_t p_t d_t

Where is the applicable probability of payment and is the discount factor.

Actual defined benefit valuations may require substantially more complex demographic, contractual and financial modelling.

The pensions crate shall not independently implement the actuarial calculation.

### 26.3 Actuarial governance

Every actuarial result shall retain:

* Model identity and version.

* Assumption set identity.

* Valuation date.

* Applicable member population.

* Input data quality.

* Numerical precision.

* Uncertainty information.

* Calculation provenance.

* Applicable valuation purpose.

* Review and approval status.

* Professional certification reference, where required.

Vimbai must distinguish a computational estimate from a professionally certified actuarial valuation.

### 27\. Valuation integration

```text
src/valuation_integration/
├── mod.rs
├── valuation_request.rs
├── valuation_reference.rs
├── measurement_basis.rs
├── asset_valuation.rs
├── obligation_valuation.rs
├── transfer_valuation.rs
├── settlement_valuation.rs
├── valuation_date.rs
├── valuation_comparison.rs
├── stale_valuation.rs
├── valuation_reconciliation.rs
└── evidence.rs
```

Valuation shall supply reusable economic measurement models.

Pensions shall coordinate their application to pension-specific positions.

Accounting shall determine the measurement basis required for financial statements.

### 28\. Investment integration

```text
src/investment_integration/
├── mod.rs
├── portfolio_reference.rs
├── investment_option.rs
├── member_investment_election.rs
├── default_investment_option.rs
├── lifecycle_strategy.rs
├── allocation_instruction.rs
├── switching_instruction.rs
├── investment_restrictions.rs
├── investment_return_reference.rs
├── unit_price_reference.rs
├── performance_reference.rs
├── investment_expenses.rs
└── reconciliation.rs
```

Pensions shall administer members' investment elections and pension-specific investment restrictions.

Investment shall manage actual portfolios, holdings, performance, asset allocation and investment operations.

Pensions must not introduce another portfolio engine.

### 29\. Treasury integration

```text
src/treasury_integration/
├── mod.rs
├── cash_requirement.rs
├── contribution_cash_flow.rs
├── benefit_cash_flow.rs
├── liquidity_requirement.rs
├── funding_instruction.rs
├── settlement_instruction.rs
├── currency_requirement.rs
├── liquidity_forecast_reference.rs
├── funding_confirmation.rs
└── reconciliation.rs
```

Treasury shall manage liquidity, funding and cash operations.

Pensions shall communicate pension-related requirements, schedules and settlement obligations.

### 30\. Insurance integration

```text
src/insurance_integration/
├── mod.rs
├── policy_reference.rs
├── annuity_policy_reference.rs
├── group_life_reference.rs
├── disability_cover_reference.rs
├── pension_guarantee_reference.rs
├── buy_in.rs
├── buy_out.rs
├── longevity_transfer.rs
├── insurance_claim_reference.rs
├── insured_benefit.rs
└── reconciliation.rs
```

Insurance shall own insurance contracts, underwriting and insurance claims.

Pensions shall manage their relationship to retirement benefits and pension scheme obligations.

### 31\. Risk integration

```text
src/risk_integration/
├── mod.rs
├── pension_risk_profile.rs
├── risk_exposure.rs
├── longevity_exposure.rs
├── mortality_exposure.rs
├── funding_exposure.rs
├── investment_exposure.rs
├── inflation_exposure.rs
├── interest_rate_exposure.rs
├── liquidity_exposure.rs
├── sponsor_exposure.rs
├── demographic_exposure.rs
├── operational_exposure.rs
├── concentration_exposure.rs
├── stress_test_request.rs
├── scenario_reference.rs
├── risk_limit_reference.rs
└── risk_assessment_reference.rs
```

Risk shall own general risk measurement, aggregation, stress testing and risk governance.

Pensions shall provide pension-specific exposures and consume the resulting assessments.

### 32\. Payroll integration

```text
src/payroll_integration/
├── mod.rs
├── employee_reference.rs
├── employment_event.rs
├── earnings_event.rs
├── payroll_period.rs
├── pension_deduction.rs
├── employer_contribution.rs
├── payroll_schedule.rs
├── contribution_submission.rs
├── payroll_adjustment.rs
├── payroll_reversal.rs
├── termination_event.rs
├── retirement_event.rs
├── reconciliation.rs
└── compatibility.rs
```

The existing `payroll/src/benefits.rs` must be reconciled with this boundary.

Payroll shall retain general employee benefit administration and payroll deductions.

Pensions shall become authoritative for pension scheme membership and pension-specific entitlements.

Application orchestration shall coordinate the two domains without requiring circular dependencies.

### 33\. Liabilities and ownership integration

```text
src/liabilities_integration/
├── mod.rs
├── liability_reference.rs
├── sponsor_obligation.rs
├── unpaid_contribution.rs
├── payable_benefit.rs
├── funding_commitment.rs
├── contingent_obligation.rs
├── settlement_reference.rs
└── reconciliation.rs

src/ownership_integration/
├── mod.rs
├── beneficial_interest.rs
├── legal_ownership_reference.rs
├── trust_asset_reference.rs
├── member_interest.rs
├── collective_interest.rs
├── nominee_reference.rs
├── custody_relationship.rs
└── ownership_reconciliation.rs
```

A pension member's entitlement, legal ownership of fund assets and beneficial interest must remain distinguishable.

These concepts are not universally equivalent.

### 34\. Government pensions and social security

```text
src/social_security/
├── mod.rs
├── programme.rs
├── programme_rules.rs
├── contributor.rs
├── beneficiary.rs
├── coverage.rs
├── contribution_record.rs
├── social_insurance_reference.rs
│
├── programmes/
│   ├── mod.rs
│   ├── old_age.rs
│   ├── survivor.rs
│   ├── disability.rs
│   ├── universal_pension.rs
│   ├── contributory_pension.rs
│   ├── non_contributory_pension.rs
│   ├── means_tested_pension.rs
│   └── public_service_pension.rs
│
├── financing/
│   ├── mod.rs
│   ├── payroll_contributions.rs
│   ├── government_financing.rs
│   ├── reserve_fund.rs
│   ├── pay_as_you_go.rs
│   ├── funding_gap.rs
│   └── intergenerational_financing.rs
│
├── population/
│   ├── mod.rs
│   ├── population_reference.rs
│   ├── contributor_population.rs
│   ├── beneficiary_population.rs
│   ├── dependency_ratio.rs
│   └── demographic_projection_reference.rs
│
└── administration/
    ├── mod.rs
    ├── qualification.rs
    ├── benefit_award.rs
    ├── periodic_review.rs
    ├── proof_of_life.rs
    ├── suspension.rs
    ├── reinstatement.rs
    └── appeals.rs
```

This infrastructure shall support national pension systems without being tied to one government's legislation.

It shall support countries with formal employment systems, informal economies, rural communities and irregular income arrangements.

A national pension system may operate across many institutions without requiring all institutions to share one unrestricted database.

### 35\. International pension arrangements

```text
src/international/
├── mod.rs
├── jurisdiction_profile.rs
├── cross_border_membership.rs
├── cross_border_contributions.rs
├── international_employment.rs
├── expatriate_pension.rs
├── migrant_worker_pension.rs
├── international_organisation_pension.rs
├── bilateral_agreement.rs
├── multilateral_agreement.rs
├── totalisation_agreement.rs
├── qualifying_period_coordination.rs
├── benefit_exportability.rs
├── currency_conversion_reference.rs
├── cross_border_tax_reference.rs
├── residency_reference.rs
└── international_reconciliation.rs
```

International pension rules shall be versioned and jurisdiction-aware.

Vimbai must not assume that pension rights automatically transfer between countries or that all countries recognise the same qualifying service periods.

### 36\. Benefit settlements

```text
src/settlements/
├── mod.rs
├── settlement.rs
├── settlement_request.rs
├── settlement_schedule.rs
├── settlement_instruction.rs
├── settlement_status.rs
├── settlement_confirmation.rs
├── periodic_benefit.rs
├── lump_sum_benefit.rs
├── survivor_benefit.rs
├── disability_benefit.rs
├── transfer_settlement.rs
├── refund_settlement.rs
├── deductions.rs
├── withholding_reference.rs
├── failed_settlement.rs
├── returned_settlement.rs
├── overpayment.rs
├── underpayment.rs
├── recovery_plan.rs
└── reconciliation.rs
```

The domain shall distinguish a benefit becoming payable from a benefit actually being paid.

External payment confirmation must be verified through authorised evidence.

Vimbai shall not fabricate settlement success when an external payment service is unavailable.

### 37\. Pension reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_request.rs
├── reconciliation_result.rs
├── contribution_reconciliation.rs
├── payroll_reconciliation.rs
├── member_reconciliation.rs
├── benefit_reconciliation.rs
├── asset_reconciliation.rs
├── obligation_reconciliation.rs
├── settlement_reconciliation.rs
├── investment_reconciliation.rs
├── custody_reconciliation.rs
├── accounting_reconciliation.rs
├── unmatched_items.rs
├── discrepancies.rs
├── exception_resolution.rs
└── reconciliation_evidence.rs
```

Pensions shall reconcile pension-specific records against authoritative external and internal evidence.

It must not implement another general bank reconciliation engine.

### 38\. Accounting integration

```text
src/accounting_integration/
├── mod.rs
├── accounting_context.rs
├── accounting_fact.rs
├── accounting_request.rs
├── accounting_result_reference.rs
├── recognition_evidence.rs
├── measurement_evidence.rs
├── accounting_basis_reference.rs
│
├── facts/
│   ├── mod.rs
│   ├── contribution_due.rs
│   ├── contribution_received.rs
│   ├── contribution_allocated.rs
│   ├── benefit_awarded.rs
│   ├── benefit_payable.rs
│   ├── benefit_settled.rs
│   ├── investment_return.rs
│   ├── administrative_expense.rs
│   ├── obligation_measurement.rs
│   ├── plan_amendment.rs
│   ├── curtailment.rs
│   ├── settlement.rs
│   └── remeasurement.rs
│
├── reporting/
│   ├── mod.rs
│   ├── employer_reporting.rs
│   ├── pension_plan_reporting.rs
│   ├── government_reporting.rs
│   ├── disclosure_inputs.rs
│   └── historical_reporting.rs
│
└── reconciliation/
    ├── mod.rs
    ├── accounting_position.rs
    ├── journal_reference.rs
    ├── obligation_position.rs
    ├── asset_position.rs
    └── discrepancies.rs
```

### 38.1 Applicable accounting frameworks

| Framework        | Relevant application                                          |
| ---------------- | ------------------------------------------------------------- |
| IAS 19           | Employer accounting for employee benefits                     |
| IAS 26           | Accounting and reporting by retirement benefit plans          |
| IFRIC 14         | Defined benefit asset limits and minimum funding requirements |
| IFRS 9           | Applicable financial instruments                              |
| IFRS 7           | Financial instrument disclosures                              |
| IFRS 13          | Applicable fair value measurement                             |
| IFRS 17          | Applicable insurance contracts                                |
| IPSAS 39         | Public-sector employee benefits                               |
| IPSAS 42         | Applicable social benefit programmes                          |
| IPSAS 49         | Retirement benefit plans                                      |
| National GAAP    | Jurisdiction-specific accounting                              |
| AAOIFI standards | Applicable Islamic financial arrangements                     |

Applicability must be determined by the authoritative accounting and standards infrastructure.

The pensions crate must not claim compliance simply because a standard is registered or referenced.

### 38.2 Employer and pension fund accounting

Employer accounting and pension fund accounting are separate perspectives.

A contribution may be an employer expense or settlement of an obligation while representing a contribution received by the pension fund.

The member may also have a corresponding entitlement.

These perspectives must be linked without duplicating financial recognition within the same accounting entity.

### 39\. Economic events

```text
src/economic_events/
├── mod.rs
├── pension_event_context.rs
├── event_mapping.rs
├── membership_event.rs
├── contribution_event.rs
├── entitlement_event.rs
├── vesting_event.rs
├── retirement_event.rs
├── benefit_event.rs
├── transfer_event.rs
├── withdrawal_event.rs
├── funding_event.rs
├── valuation_event.rs
├── settlement_event.rs
├── amendment_event.rs
├── correction_event.rs
└── event_evidence.rs
```

This module shall adapt pension-specific events to `common/economic_events/`.

It must not implement a second universal event registry or event transport system.

Not every pension event creates an accounting entry.

For example, changing a member's contact information does not necessarily have a financial consequence.

### 40\. Continuous pension reporting

```text
src/reporting/
├── mod.rs
├── report_request.rs
├── reporting_context.rs
├── reporting_date.rs
├── report_snapshot.rs
├── report_freshness.rs
│
├── members/
│   ├── mod.rs
│   ├── member_statement.rs
│   ├── contribution_statement.rs
│   ├── entitlement_statement.rs
│   ├── benefit_statement.rs
│   ├── transfer_statement.rs
│   ├── retirement_projection.rs
│   └── annual_summary.rs
│
├── employers/
│   ├── mod.rs
│   ├── contribution_schedule.rs
│   ├── contribution_arrears.rs
│   ├── membership_summary.rs
│   ├── funding_commitments.rs
│   └── employer_obligation_inputs.rs
│
├── schemes/
│   ├── mod.rs
│   ├── membership_statistics.rs
│   ├── contribution_summary.rs
│   ├── benefit_summary.rs
│   ├── funding_report.rs
│   ├── asset_summary.rs
│   ├── obligation_summary.rs
│   ├── liquidity_summary.rs
│   ├── administrative_expenses.rs
│   └── operational_performance.rs
│
├── actuarial/
│   ├── mod.rs
│   ├── valuation_summary.rs
│   ├── assumptions_summary.rs
│   ├── demographic_summary.rs
│   ├── sensitivity_summary.rs
│   └── experience_summary.rs
│
└── regulatory/
    ├── mod.rs
    ├── regulatory_data.rs
    ├── statutory_return_inputs.rs
    ├── solvency_inputs.rs
    ├── funding_inputs.rs
    └── submission_reference.rs
```

### 40.1 Reporting at any moment

Consistent with Vimbai's continuous accounting architecture, authorised users shall be able to request pension reports:

| Reporting interval        | Support  |
| ------------------------- | -------- |
| Any supported instant     | Required |
| Any minute                | Required |
| Any hour                  | Required |
| Any day                   | Required |
| Any week                  | Required |
| Any month                 | Required |
| Any quarter               | Required |
| Any financial year        | Required |
| Custom date range         | Required |
| Historical effective date | Required |

A member should not have to wait until the end of a financial year to see contributions received, vested entitlements or pension benefit movements.

However, a historical actuarial valuation must not be represented as a newly completed actuarial valuation.

Every report shall identify data freshness, valuation dates, estimates and unresolved reconciliation differences.

### 41\. Retirement projections

```text
src/projections/
├── mod.rs
├── projection_request.rs
├── projection_result.rs
├── projection_horizon.rs
├── projection_assumptions.rs
├── scenario.rs
├── contribution_projection.rs
├── earnings_projection.rs
├── retirement_income_projection.rs
├── benefit_projection.rs
├── funding_projection.rs
├── inflation_adjusted_projection.rs
├── replacement_ratio.rs
├── adequacy_assessment.rs
├── shortfall_assessment.rs
├── sensitivity_reference.rs
├── uncertainty_reference.rs
└── comparison.rs
```

Pensions shall coordinate projections using common Financial Mathematics, Statistics, Actuarial and Valuation capabilities.

The following illustrates a member-facing projection capability.

### Illustrative retirement projection

Current savings ($)

Monthly contribution ($)

Years until retirement

30 years

Assumed annual return

5%

Annual inflation

2%

Projected retirement savings

Starting savings + contributions

Projected growth

Inflation-adjusted purchasing powerIllustrative deterministic projection with monthly end-of-month contributions. Excludes fees, taxes and market volatility. Not a guaranteed pension benefit or an actuarial valuation.

Actual Vimbai projections must support multiple currencies, irregular contributions, fees, taxes, changing earnings, variable returns, mortality assumptions and stochastic scenarios where applicable.

### 42\. Regulatory compliance

```text
src/compliance/
├── mod.rs
├── compliance_profile.rs
├── jurisdiction_requirements.rs
├── scheme_registration.rs
├── regulatory_authorisation.rs
├── contribution_requirements.rs
├── benefit_requirements.rs
├── funding_requirements.rs
├── investment_restrictions.rs
├── disclosure_requirements.rs
├── reporting_requirements.rs
├── member_protection.rs
├── fiduciary_requirements.rs
├── regulatory_deadlines.rs
├── exemptions.rs
├── transitional_rules.rs
├── compliance_evidence.rs
└── compliance_assessment_reference.rs
```

The pensions crate shall supply pension-specific compliance facts and rule evaluations.

General regulatory compliance infrastructure shall remain with Compliance, Standards and Jurisdiction.

Applicable pension legislation shall be versioned and traceable to authoritative sources.

No country's pension regulations shall become universal Vimbai defaults.

### 43\. Taxation integration

```text
src/taxation_integration/
├── mod.rs
├── contribution_tax_context.rs
├── contribution_relief_reference.rs
├── employer_tax_reference.rs
├── benefit_tax_context.rs
├── withholding_reference.rs
├── lump_sum_tax_reference.rs
├── transfer_tax_reference.rs
├── cross_border_tax_reference.rs
├── tax_reporting_inputs.rs
└── reconciliation.rs
```

Taxation shall determine applicable tax calculations and obligations.

Pensions shall provide pension-specific taxable events and relevant supporting facts.

Tax rates, thresholds and exemptions must not be hardcoded into the pensions crate.

### 44\. Operational administration

```text
src/operations/
├── mod.rs
├── administration_case.rs
├── service_request.rs
├── member_enquiry.rs
├── employer_enquiry.rs
├── document_request.rs
├── verification_request.rs
├── proof_of_life.rs
├── complaint.rs
├── appeal.rs
├── dispute.rs
├── investigation_reference.rs
├── correction_request.rs
├── administrative_fee.rs
├── service_level.rs
├── backlog.rs
└── operational_history.rs
```

Pension administrators shall be able to resolve incomplete contributions, disputed entitlements, beneficiary disputes, incorrect service histories and payment discrepancies.

All material decisions must be explainable and auditable.

### 45\. Workflow and approvals

```text
src/workflows/
├── mod.rs
├── workflow_reference.rs
├── enrolment_workflow.rs
├── contribution_workflow.rs
├── retirement_workflow.rs
├── benefit_workflow.rs
├── transfer_workflow.rs
├── withdrawal_workflow.rs
├── valuation_workflow.rs
├── funding_workflow.rs
├── wind_up_workflow.rs
└── exception_workflow.rs

src/approvals/
├── mod.rs
├── approval_requirement.rs
├── approval_context.rs
├── approval_reference.rs
├── benefit_approval.rs
├── transfer_approval.rs
├── withdrawal_approval.rs
├── amendment_approval.rs
├── valuation_approval.rs
├── correction_approval.rs
└── segregation_of_duties.rs
```

These modules shall define pension-specific workflow requirements.

The existing Workflow and Security infrastructure shall execute general workflow and approval mechanisms.

No duplicate workflow engine shall be introduced.

### 46\. Evidence and audit integration

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── membership_evidence.rs
├── employment_evidence.rs
├── contribution_evidence.rs
├── beneficiary_evidence.rs
├── eligibility_evidence.rs
├── benefit_evidence.rs
├── valuation_evidence.rs
├── settlement_evidence.rs
├── document_reference.rs
├── provenance.rs
└── evidence_completeness.rs

src/audit_integration/
├── mod.rs
├── audit_context.rs
├── audit_reference.rs
├── membership_history.rs
├── contribution_history.rs
├── entitlement_history.rs
├── benefit_history.rs
├── amendment_history.rs
├── decision_history.rs
├── audit_export.rs
└── verification_reference.rs
```

Every material pension decision must retain its supporting evidence and historical context.

The Audit domain shall remain responsible for general audit engagements and audit procedures.

Cryptographic hashing, signing and financial hash chains shall not be independently implemented by Pensions.

### 47\. Security and privacy

```text
src/security_integration/
├── mod.rs
├── security_context.rs
├── resource_descriptor.rs
├── permission_requirements.rs
├── member_access.rs
├── administrator_access.rs
├── employer_access.rs
├── trustee_access.rs
├── auditor_access.rs
├── regulatory_access.rs
├── sensitive_operation.rs
├── authorisation_reference.rs
└── enforcement_result.rs

src/privacy/
├── mod.rs
├── data_classification.rs
├── data_minimisation.rs
├── consent_reference.rs
├── purpose_limitation.rs
├── sensitive_attributes.rs
├── beneficiary_privacy.rs
├── actuarial_anonymisation.rs
├── retention_requirements.rs
├── restricted_disclosure.rs
├── member_export.rs
└── deletion_constraints.rs
```

Pension data may contain sensitive financial, medical, family and employment information.

The pensions crate shall integrate with Vimbai's zero-trust security infrastructure.

Required protections include Book isolation, least privilege, authoritative RBAC and ABAC decisions, segregation of duties, protection against beneficiary substitution, protection against unauthorised withdrawals, secure audit evidence and appropriate privacy controls.

An employer shall not automatically receive unrestricted access to every personal financial record belonging to an employee.

### 48\. Persistence and storage

```text
src/persistence/
├── mod.rs
├── repository_contract.rs
├── scheme_repository.rs
├── membership_repository.rs
├── contribution_repository.rs
├── entitlement_repository.rs
├── benefit_repository.rs
├── valuation_repository.rs
├── settlement_repository.rs
├── history_repository.rs
├── snapshot_repository.rs
├── query_contract.rs
├── pagination.rs
├── streaming.rs
├── transaction_context.rs
└── persistence_error.rs
```

Pensions shall define pension-specific persistence requirements.

Vimbai's storage infrastructure shall provide database implementations, transactions, isolation, durability and recovery.

The pensions crate must not implement its own SQLite or PostgreSQL database engine.

No arbitrary fixed record count shall truncate pension membership, contribution or benefit histories.

### 49\. Concurrency

```text
src/concurrency/
├── mod.rs
├── concurrency_context.rs
├── expected_revision.rs
├── conflict_detection.rs
├── duplicate_contribution.rs
├── duplicate_benefit.rs
├── concurrent_enrolment.rs
├── concurrent_transfer.rs
├── concurrent_withdrawal.rs
├── concurrent_amendment.rs
├── idempotency_contract.rs
├── operation_ordering.rs
└── retry_classification.rs
```

The domain shall prevent concurrent business operations from creating invalid pension states.

Examples include two simultaneous withdrawals against the same available entitlement, duplicate contribution imports, repeated benefit settlement requests and conflicting beneficiary amendments.

Actual transactional locking and database isolation shall remain with the authoritative storage infrastructure.

### 50\. Offline-first operation

```text
src/offline/
├── mod.rs
├── offline_capabilities.rs
├── offline_context.rs
├── local_scheme_snapshot.rs
├── local_member_snapshot.rs
├── local_rule_snapshot.rs
├── offline_enrolment.rs
├── offline_contribution_capture.rs
├── offline_entitlement_projection.rs
├── offline_benefit_request.rs
├── provisional_operation.rs
├── deferred_authorisation.rs
├── deferred_verification.rs
└── offline_reconciliation.rs
```

An offline user shall be able to view available pension records, capture contributions, prepare retirement requests and calculate projections using locally available data.

Operations requiring authoritative cross-device verification must remain provisional until verified.

Offline operation must not allow the same pension entitlement to be withdrawn independently on several devices.

### 51\. Synchronisation and federation

```text
src/synchronisation/
├── mod.rs
├── synchronisation_contract.rs
├── pension_change.rs
├── revision_reference.rs
├── change_dependencies.rs
├── conflict_classification.rs
├── membership_conflict.rs
├── contribution_conflict.rs
├── beneficiary_conflict.rs
├── entitlement_conflict.rs
├── settlement_conflict.rs
├── rule_version_conflict.rs
├── merge_policy.rs
├── reconciliation_request.rs
└── federation_reference.rs
```

Pensions shall define pension-specific conflict semantics.

The general synchronisation infrastructure shall manage transport, replication and delivery.

Financial entitlements and settlements must never be merged using an unrestricted last-write-wins strategy.

### 52\. Recovery and resilience

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_operation.rs
├── incomplete_contribution.rs
├── incomplete_transfer.rs
├── incomplete_settlement.rs
├── interrupted_valuation.rs
├── reconciliation_recovery.rs
├── snapshot_recovery.rs
├── projection_rebuild.rs
├── integrity_verification.rs
├── quarantine.rs
└── recovery_report.rs
```

The domain must support recovery after power failures, device loss, interrupted synchronisation, incomplete external settlements and corrupted projections.

One pension scheme's operational failure must not bring down unrelated schemes or the entire Vimbai system.

Financial records shall remain recoverable through the established ledger, storage and backup infrastructure.

### 53\. Interoperability

```text
src/interoperability/
├── mod.rs
├── import_contract.rs
├── export_contract.rs
├── schema_reference.rs
├── field_mapping.rs
├── identifier_mapping.rs
├── currency_mapping.rs
├── jurisdiction_mapping.rs
│
├── imports/
│   ├── mod.rs
│   ├── member_import.rs
│   ├── employer_import.rs
│   ├── contribution_import.rs
│   ├── service_history_import.rs
│   ├── beneficiary_import.rs
│   ├── entitlement_import.rs
│   ├── benefit_import.rs
│   └── valuation_import.rs
│
└── exports/
    ├── mod.rs
    ├── member_export.rs
    ├── contribution_export.rs
    ├── benefit_export.rs
    ├── scheme_export.rs
    ├── actuarial_data_export.rs
    ├── regulatory_data_export.rs
    └── historical_export.rs
```

The domain shall support migration from existing pension administration systems, payroll systems, spreadsheets and historical paper-based pension records.

Vimbai's Multimodal and OCR+ infrastructure may extract information from pension documents.

Extracted information must remain unverified until appropriate validation and authorisation have occurred.

### 54\. Migration and backward compatibility

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── source_inventory.rs
├── legacy_pension.rs
├── legacy_payroll_benefits.rs
├── legacy_member_records.rs
├── legacy_contributions.rs
├── legacy_entitlements.rs
├── legacy_valuations.rs
├── monetary_conversion.rs
├── identifier_mapping.rs
├── duplicate_resolution.rs
├── opening_positions.rs
├── reconciliation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs

src/compatibility/
├── mod.rs
├── legacy_request.rs
├── legacy_response.rs
├── legacy_calculation_adapter.rs
├── legacy_benefit_adapter.rs
├── schema_compatibility.rs
├── version_negotiation.rs
├── deprecation.rs
└── compatibility_report.rs
```

### 54.1 Existing source migration

| Existing file                                | Required treatment                                                         |
| -------------------------------------------- | -------------------------------------------------------------------------- |
| calculations/equity_payroll/src/pension.rs   | Preserve compatibility while consolidating accounting calculations         |
| calculations/group_accounting/src/pension.rs | Reconcile duplicated accounting semantics                                  |
| domains/payroll/src/benefits.rs              | Delegate pension-specific administration through application orchestration |
| common/actuarial/ACTUARIAL-DESIGN.md         | Implement and consume authoritative actuarial capabilities                 |
| kernel/ledger-core/                          | Preserve existing ledger ownership and guarantees                          |

Legacy monetary values must not be silently reinterpreted.

Migration shall include discrepancy reports, opening-position reconciliation and historical evidence preservation.

### 55\. Validation

```text
src/validation/
├── mod.rs
├── scheme_validation.rs
├── rule_validation.rs
├── membership_validation.rs
├── beneficiary_validation.rs
├── contribution_validation.rs
├── service_validation.rs
├── vesting_validation.rs
├── entitlement_validation.rs
├── benefit_validation.rs
├── transfer_validation.rs
├── withdrawal_validation.rs
├── funding_validation.rs
├── valuation_validation.rs
├── settlement_validation.rs
├── currency_validation.rs
├── temporal_validation.rs
├── jurisdiction_validation.rs
├── reference_validation.rs
├── consistency_validation.rs
└── validation_report.rs
```

Validation must distinguish invalid, incomplete, unavailable, disputed, unauthorised and unsupported information.

Missing information must not silently become zero.

An unknown pension scheme must not silently become a default scheme.

### 56\. Diagnostics and verification

```text
src/diagnostics/
├── mod.rs
├── diagnostic.rs
├── diagnostic_code.rs
├── calculation_trace.rs
├── rule_trace.rs
├── data_quality.rs
├── performance.rs
├── reconciliation_status.rs
├── operational_health.rs
└── redaction.rs

src/verification/
├── mod.rs
├── invariant_verification.rs
├── membership_verification.rs
├── contribution_verification.rs
├── entitlement_verification.rs
├── benefit_verification.rs
├── funding_verification.rs
├── settlement_verification.rs
├── historical_verification.rs
├── reproducibility.rs
└── conformance_report.rs
```

Diagnostics must not expose sensitive member information to unauthorised users or operational logs.

Verification shall support independent examination of pension decisions and financial relationships.

### 57\. Machine-readable schemas

```text
schemas/
├── scheme.schema.json
├── scheme-rule.schema.json
├── membership.schema.json
├── beneficiary.schema.json
├── sponsor.schema.json
├── contribution.schema.json
├── contribution-schedule.schema.json
├── member-account.schema.json
├── service-period.schema.json
├── vesting.schema.json
├── entitlement.schema.json
├── benefit.schema.json
├── retirement-application.schema.json
├── transfer.schema.json
├── withdrawal.schema.json
├── funding-position.schema.json
├── actuarial-request.schema.json
├── actuarial-result-reference.schema.json
├── valuation-reference.schema.json
├── settlement.schema.json
├── economic-event.schema.json
├── accounting-fact.schema.json
├── reconciliation.schema.json
├── report.schema.json
└── migration-evidence.schema.json
```

Schemas shall be versioned and aligned with canonical Vimbai serialization contracts.

Money must not be serialized through lossy floating-point conversions.

### 58\. Pension reference data

```text
data/
├── classifications/
│   ├── scheme-types.json
│   ├── membership-statuses.json
│   ├── contribution-types.json
│   ├── benefit-types.json
│   ├── funding-types.json
│   └── retirement-types.json
│
├── templates/
│   ├── defined-benefit/
│   ├── defined-contribution/
│   ├── hybrid/
│   ├── occupational/
│   ├── personal/
│   ├── community/
│   ├── government/
│   └── social-security/
│
├── jurisdictions/
│   ├── africa/
│   ├── asia/
│   ├── europe/
│   ├── north-america/
│   ├── south-america/
│   └── oceania/
│
├── international/
│   ├── agreements/
│   └── portability/
│
├── provenance/
├── licences/
├── snapshots/
└── manifests/
```

The data directory shall contain pension-specific reference information.

It must not duplicate the global currency registry, mortality tables, country registry, financial instrument registry or accounting standards registry.

Jurisdictional templates shall be sourced, versioned and reviewed. Their presence shall not imply that every jurisdiction's pension legislation has already been implemented.

### 59\. Dependency and component contracts

```text
contracts/
├── crate-contract.toml
├── capabilities.toml
├── dependencies.toml
├── invariants.toml
├── persistence.toml
├── security.toml
├── privacy.toml
├── economic-events.toml
├── accounting-integration.toml
├── actuarial-integration.toml
├── payroll-integration.toml
├── investment-integration.toml
├── treasury-integration.toml
├── synchronisation.toml
├── compatibility.toml
└── resource-budgets.toml
```

These are proposed machine-readable contracts. Their final formats must follow Vimbai's established repository-wide contract conventions.

### 59.1 Architectural ownership

| Component             | Authoritative responsibility            |
| --------------------- | --------------------------------------- |
| Currency              | Currency definitions                    |
| Common Money          | Exact monetary arithmetic               |
| Calendar              | Dates, calendars and schedules          |
| Financial Mathematics | Interest and discounting                |
| Statistics            | Statistical mathematics                 |
| Actuarial             | Pension and life-contingent mathematics |
| Financial Instruments | Instrument definitions                  |
| Contracts             | General contractual semantics           |
| Market Data           | Market observations                     |
| Valuation             | Reusable measurement models             |
| Economic Events       | Shared economic event semantics         |
| Jurisdiction          | Legal jurisdiction identities           |
| Standards             | Standards metadata and versioning       |
| Pensions              | Pension administration                  |
| Payroll               | Employment and payroll operations       |
| Investment            | Investment portfolios                   |
| Assets                | General asset management                |
| Liabilities           | General obligation management           |
| Ownership             | Ownership interests                     |
| Treasury              | Cash and funding management             |
| Insurance             | Insurance contract administration       |
| Risk                  | General risk management                 |
| Taxation              | Tax calculations                        |
| Accounting            | Accounting treatment                    |
| Ledger Core           | Trusted financial recording invariants  |
| Storage               | Persistence and database transactions   |
| Security              | Authorisation and security policy       |
| Synchronisation       | Replication and synchronisation         |

Domain-to-domain coordination shall occur through application orchestration and approved shared contracts rather than uncontrolled direct dependencies.

### 60\. End-to-end pension processing

### Pension lifecycle

Scheme registration

Rules, governance and funding arrangement

Member enrolment

Eligibility and employment verification

Contribution assessment

Employee, employer and voluntary contributions

Receipt and reconciliation

Verify actual contributions received

Member allocation

Update pension-specific economic positions

Investment and funding

Coordinate Investment and Treasury

Entitlement assessment

Service, vesting and scheme rules

Actuarial valuation

Obligations, projections and uncertainty

Retirement or benefit award

Eligibility, election and authorisation

Settlement coordination

Confirm actual benefit payment

Accounting and Ledger Core

Recognise and record financial consequences

Continuous reporting

Member statements, funding and historical evidence

Accounting integration shall occur whenever a financially relevant event happens, not only at the end of this illustrative lifecycle.

### 61\. Fundamental pension invariants

| Invariant               | Requirement                                                          |
| ----------------------- | -------------------------------------------------------------------- |
| Identity                | Every scheme, member and entitlement is uniquely identifiable        |
| Scope                   | Records cannot cross organisational boundaries without authorisation |
| Contribution integrity  | Contributions cannot be allocated more than once                     |
| Allocation conservation | Allocations reconcile with received amounts and explicit adjustments |
| Entitlement integrity   | Entitlements follow applicable scheme rules                          |
| Historical integrity    | Previous rules and decisions remain reproducible                     |
| Monetary integrity      | Monetary amounts use authoritative exact representations             |
| Currency integrity      | Amounts retain their currency identities                             |
| Settlement integrity    | Payment cannot be confirmed without appropriate evidence             |
| Idempotency             | Repeated requests cannot create duplicate financial effects          |
| Beneficiary integrity   | Unauthorised beneficiary substitutions are prevented                 |
| Funding integrity       | Funding assessments identify their valuation basis                   |
| Valuation integrity     | Valuations retain assumptions and effective dates                    |
| Accounting integrity    | Financial consequences reconcile with Accounting and Ledger Core     |
| Privacy                 | Sensitive member information is protected                            |
| Recovery                | Interrupted operations remain recoverable                            |
| Explainability          | Material decisions can be independently examined                     |

### 62\. Scalability and resource management

The pensions crate shall support different deployment scales.

| Deployment            | Example                                         |
| --------------------- | ----------------------------------------------- |
| Individual            | One retirement savings arrangement              |
| Household             | Several family retirement plans                 |
| Community             | Community retirement savings scheme             |
| Sole trader           | Self-employed retirement contributions          |
| Small employer        | Occupational pension administration             |
| Enterprise            | Multiple employee pension schemes               |
| Pension administrator | Millions of members across schemes              |
| Government            | National pension and social security programmes |
| International         | Cross-border pension arrangements               |

Required scalability mechanisms include streaming member imports, incremental projections, paginated queries, partitioned workloads, configurable execution budgets, resumable processing, deterministic aggregation, isolated scheme workloads and efficient historical reconstruction.

No maximum number of pension schemes, members, contributions, beneficiaries or historical periods shall be arbitrarily embedded into business logic.

### 63\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── SECURITY-MODEL.md
├── PRIVACY-MODEL.md
├── CONCURRENCY-MODEL.md
├── OFFLINE-MODEL.md
├── SYNCHRONISATION-MODEL.md
├── RECOVERY-MODEL.md
├── PRECISION-MODEL.md
├── TEMPORAL-MODEL.md
├── ACTUARIAL-INTEGRATION.md
├── ACCOUNTING-INTEGRATION.md
├── PAYROLL-INTEGRATION.md
├── INVESTMENT-INTEGRATION.md
├── TREASURY-INTEGRATION.md
├── SOCIAL-SECURITY.md
├── INTERNATIONAL-PENSIONS.md
├── REGULATORY-COMPLIANCE.md
├── PERFORMANCE.md
├── MIGRATION.md
├── TESTING.md
├── VERIFICATION.md
└── FREEZE-CRITERIA.md
```

Every directory, subdirectory and source file shall eventually receive an implementation contract covering purpose, ownership, inputs, outputs, invariants, dependencies, failure semantics, security, privacy, concurrency, resource behaviour, tests and freeze criteria.

### 64\. Testing architecture

```text
tests/
├── unit/
│   ├── schemes.rs
│   ├── membership.rs
│   ├── contributions.rs
│   ├── service.rs
│   ├── vesting.rs
│   ├── entitlements.rs
│   ├── benefits.rs
│   ├── transfers.rs
│   └── funding.rs
│
├── integration/
│   ├── actuarial.rs
│   ├── accounting.rs
│   ├── ledger.rs
│   ├── payroll.rs
│   ├── investment.rs
│   ├── treasury.rs
│   ├── insurance.rs
│   ├── risk.rs
│   └── storage.rs
│
├── conformance/
│   ├── monetary_precision.rs
│   ├── defined_benefit.rs
│   ├── defined_contribution.rs
│   ├── hybrid.rs
│   ├── social_security.rs
│   ├── historical_rules.rs
│   └── jurisdiction_profiles.rs
│
├── property/
│   ├── contribution_conservation.rs
│   ├── allocation_conservation.rs
│   ├── entitlement_consistency.rs
│   ├── transfer_consistency.rs
│   ├── settlement_consistency.rs
│   ├── historical_reproducibility.rs
│   └── idempotency.rs
│
├── concurrency/
│   ├── duplicate_enrolment.rs
│   ├── concurrent_contributions.rs
│   ├── concurrent_withdrawals.rs
│   ├── concurrent_transfers.rs
│   └── concurrent_benefit_awards.rs
│
├── security/
│   ├── cross_book_access.rs
│   ├── unauthorised_withdrawal.rs
│   ├── beneficiary_substitution.rs
│   ├── privilege_escalation.rs
│   └── sensitive_data_exposure.rs
│
├── offline/
│   ├── contribution_capture.rs
│   ├── local_projection.rs
│   ├── deferred_authorisation.rs
│   └── offline_conflicts.rs
│
├── recovery/
│   ├── interrupted_import.rs
│   ├── interrupted_transfer.rs
│   ├── interrupted_settlement.rs
│   ├── projection_rebuild.rs
│   └── crash_recovery.rs
│
├── migration/
│   ├── legacy_pension.rs
│   ├── legacy_payroll.rs
│   ├── zero_return.rs
│   ├── monetary_precision.rs
│   └── historical_reconciliation.rs
│
├── end_to_end/
│   ├── personal_pension.rs
│   ├── defined_benefit_scheme.rs
│   ├── defined_contribution_scheme.rs
│   ├── multi_employer_scheme.rs
│   ├── government_pension.rs
│   ├── international_pension.rs
│   ├── retirement_lifecycle.rs
│   ├── survivor_benefit.rs
│   └── scheme_wind_up.rs
│
└── fixtures/
    ├── synthetic_members/
    ├── synthetic_schemes/
    ├── contributions/
    ├── valuations/
    ├── historical_rules/
    └── migration/
```

Testing shall include real zero returns, missing observations, negative investment returns, multiple currencies, leap years, overlapping service periods, historical amendments, partial transfers, unpaid contributions and duplicated external settlement confirmations.

Synthetic member data shall be preferred for tests.

### 65\. Performance benchmarks

```text
benches/
├── member_registration.rs
├── membership_queries.rs
├── contribution_import.rs
├── contribution_allocation.rs
├── entitlement_evaluation.rs
├── benefit_processing.rs
├── transfer_processing.rs
├── funding_aggregation.rs
├── actuarial_data_preparation.rs
├── historical_reconstruction.rs
├── reporting.rs
├── synchronisation.rs
└── large_scheme.rs
```

Performance targets shall be established through measured workloads and deployment profiles.

The crate must not claim national-scale readiness merely because its interfaces theoretically support large populations.

### 66\. Implementation sequence

| Phase | Implementation scope                                       |
| ----- | ---------------------------------------------------------- |
| 1     | Repository-wide dependency and source reconciliation       |
| 2     | Foundation contracts and pension identifiers               |
| 3     | Scheme definitions and versioned rules                     |
| 4     | Membership, sponsors and beneficiaries                     |
| 5     | Contributions and payroll integration                      |
| 6     | Member accounts and pensionable service                    |
| 7     | Vesting and entitlement administration                     |
| 8     | Retirement and benefit administration                      |
| 9     | Transfers, portability and withdrawals                     |
| 10    | Funding and pension obligations                            |
| 11    | Actuarial and valuation integration                        |
| 12    | Investment, Treasury and Insurance integration             |
| 13    | Accounting and economic event integration                  |
| 14    | Social security and international pensions                 |
| 15    | Continuous reporting and projections                       |
| 16    | Security, privacy and concurrency                          |
| 17    | Offline operation, synchronisation and recovery            |
| 18    | Legacy migration and compatibility                         |
| 19    | Comprehensive conformance testing                          |
| 20    | Performance validation and production readiness assessment |

Each phase shall implement complete working behaviour, not empty modules or placeholder functions.

### 67\. D4 design readiness criteria

The pensions crate shall not be classified as D4-ready until the following have been completed and independently reviewed.

### D4 acceptance checklist

0/18 reviewed

Complete existing pension source and consumer audit

Reconcile duplicated pension accounting implementations

Verify all applicable AGENTS.md and architecture requirements

Freeze pension domain ownership boundaries

Approve complete dependency graph

Specify every directory and source file contract

Define exact monetary and temporal contracts

Approve Actuarial integration contracts

Approve Accounting and Ledger Core boundaries

Define versioned pension scheme rule semantics

Specify persistence and transaction contracts

Complete security and privacy threat models

Specify concurrency and idempotency invariants

Specify offline and synchronisation conflict behaviour

Define migration and compatibility procedures

Establish test fixtures and acceptance criteria

Establish performance and resource budgets

Resolve outstanding architectural decisions

Interactive review checklist. Checking an item does not independently certify repository readiness.

### 68\. What must never be implemented inside Pensions

| Prohibited duplication              | Authoritative component                     |
| ----------------------------------- | ------------------------------------------- |
| General ledger engine               | Ledger Core and Accounting                  |
| Double-entry validation engine      | Ledger Core                                 |
| Financial hash-chain implementation | Ledger Core                                 |
| Journal reversal engine             | Ledger Core                                 |
| Monetary arithmetic engine          | Common Money                                |
| Currency registry                   | Currency                                    |
| Mortality and survival mathematics  | Actuarial                                   |
| General probability distributions   | Statistics                                  |
| General interest mathematics        | Financial Mathematics                       |
| General valuation engine            | Valuation                                   |
| Investment portfolio engine         | Investment                                  |
| Asset register                      | Assets                                      |
| General liability register          | Liabilities                                 |
| General ownership registry          | Ownership                                   |
| Cash management engine              | Treasury                                    |
| Insurance underwriting engine       | Insurance                                   |
| General risk engine                 | Risk                                        |
| Payroll processing engine           | Payroll                                     |
| General taxation engine             | Taxation                                    |
| Accounting standards engine         | Accounting and Standards                    |
| General workflow engine             | Workflow                                    |
| Authentication engine               | Identity and security infrastructure        |
| RBAC and ABAC engines               | Authoritative access-control infrastructure |
| Database engine                     | Storage infrastructure                      |
| General synchronisation engine      | Synchronisation infrastructure              |
| General OCR engine                  | Multimodal and OCR+                         |

The pensions crate may integrate with these capabilities but shall not independently reproduce them.

### 69\. Final architectural objective

Vimbai Pensions shall become a universal pension administration infrastructure capable of managing retirement arrangements throughout a person's lifetime and across generations.

It shall support a person making small, irregular retirement contributions on an offline mobile device, as well as an international pension institution managing millions of members, complex actuarial obligations and multinational investment portfolios.

Its responsibilities shall remain distinct:

Pensions manages retirement rights and obligations.

Actuarial calculates uncertain future financial consequences.

Investment manages invested resources.

Treasury manages funding and liquidity.

Accounting determines financial recognition.

Ledger Core protects the integrity of authoritative financial records.

Together, these components shall enable Vimbai to support comprehensive pension administration without becoming a pension fund custodian, insurance provider, investment broker or money-transfer institution.

### 70\. Current verification and readiness status

| Assessment                               | Status                     |
| ---------------------------------------- | -------------------------- |
| Current domain directory inventory       | Verified                   |
| Existing standalone pensions crate       | Absent at inspected commit |
| Existing pension calculation functions   | Verified                   |
| Existing payroll benefit administration  | Verified                   |
| Actuarial design document                | Verified present           |
| Ledger Core public module boundaries     | Verified                   |
| Proposed pension architecture            | Specified                  |
| Complete source and consumer audit       | Outstanding                |
| Complete dependency reconciliation       | Outstanding                |
| Individual file implementation contracts | Outstanding                |
| D4 design certification                  | Not yet achieved           |
| Rust implementation                      | Not performed              |
| Repository modifications                 | None                       |

Design decision: Create `rust/crates/domains/pensions/` as an independent specialist domain, reconcile existing pension functionality and consume the previously designed common foundations, particularly `common/actuarial/`.

The repository inspection covered the complete domain directory inventory, the principal existing pension calculation functions, portions of payroll benefit administration, portions of the Actuarial and Insurance design documents, and the Ledger Core public module definitions. It was not a complete line-by-line audit of every related source file or design document.

The proposed directory names, module decomposition and implementation sequence therefore remain architectural recommendations requiring reconciliation before D4 freeze. No existing pension functionality should be removed until its replacement is implemented, tested and verified.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/domains/pensions/PENSIONS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L163). The pinned owner separates employment and payroll from pension-specific membership and allocation. The archived file-level scope claims remain proposed, not complete runtime coverage.

Reconciliation rule: A pension service descriptor retains the original source interval and the distinct qualified credited interval; overlap remains unresolved pending the owner record rather than counted twice. See [P01](PENSIONS-ACCEPTANCE-164.md#p01) (NotRun).

File-specific proposed acceptance (NotRun): Two fictional sourced service intervals overlap for member M; one earlier interval is independently credited, the second remains a correction proposal. Retain both source records without adding their overlap twice or recording an award.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns scheme membership and contribution administration target design.

## Does not own

This file does not own external disbursement or neighboring authority.

## Invariants

Revision 68 source evidence: Pinned source rust/crates/domains/pensions/PENSIONS-DESIGN.md (blob 5f4adb84c24a38dbf6be545db8445ed11b61952e): The master distinguishes pension contribution deduction, receipt, reconciliation and allocation. The pinned owner tree has no Pensions Cargo package.

Required behavior: Integrate Payroll, Payments and ledger evidence without creating a second ledger or claiming deductions were remitted.

Revision 59 source observation at 2187ba166dcc (blob 5f4adb84c24a38dbf6be545db8445ed11b61952e): The directory has a design and no implemented crate manifest.

Proposed qualified behavior: Version scheme and contribution rights by effective policy; segregate deduction obligation, funding and credited member account, with no custody or transfer.

Revision 36 source observation at 2187ba166dcc (blob 5f4adb84c24a38dbf6be545db8445ed11b61952e): This directory has no Cargo manifest or Rust implementation at the pin. Defined-benefit arithmetic is in two Calculations crates.
Proposed protected behavior: Separate enrollment, vested entitlement, obligation, remittance observation, application and journal; no result is a payment order.

## Integration

```text
authorized policy, plan and financial evidence
   ↓
scoped insurance or pension authority
   ↓
authorized readers and financial consumers
```

## Scalability

No semantic limit is imposed on eligible participants, effects or exact amount precision. Set per-scope resource budgets.

## Determinism

Freeze approved revisions and deterministic ordering at the entitled cut.

## Resource safety

Use Safe Rust with native bounded work. Never delete committed evidence to recover capacity.

## Errors

Distinguish missing, refused, conflict and unknown effect.

## Serialization

Encode versioned worker and employment identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Bind exact movements to plan, scheme revision, currency, period and provenance.

## Testing

Proposed acceptance IDs WFX10, WFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IP07, IP08, IP09, IP10, IP11, IP12, IP13, IP14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IPX09 (NotRun): Payroll deducts USD100; fund verifies only USD80 remitted. Expected: Preserve USD100 deducted, USD80 received, USD20 unmatched. Member allocation cannot total USD100 absent other verified funds. IPX12 (NotRun): Defined-benefit member has earned a contractual pension while no individual units are owned. Expected: Expose earned entitlement, payable state and actuarial liability separately; do not present balance as individually withdrawable cash. IPX14 (NotRun): Benefit award exists, payment instruction sent, then payment is returned. Expected: Receipt is not final settlement; reopen outstanding balance via distinct returned evidence, and never resend on a new operation blindly.


---




---

### Revision 36: pension membership, exact movements and remittance

This is a protected target; it does not make the design directory an implemented crate or attest any plan terms or accounting standard. Legacy callers retain zero-as-expected behavior, rounding, and shape on both calculator seams. Only qualified outputs may enter Accounting deliberation; Accounting owns recognition and Ledger Services verifies durable posting.

**Identity and time.** Enrollment requires verified employer, person, Book, scheme and immutable plan revision, an effective interval [start, end), evidence for pensionable service, and expected membership version. Use stable scoped IDs, not name, for deduplication. Transactionally enforce no conflicting interval for a plan member, allowing adjacent intervals; return the prior receipt for exact replay. Keep beneficiary and personnel sources restricted. An administrative enrollment is not an entitlement; eligibility and vesting are assessed under versioned plan rules with their own effective dates. Retroactive changes create a new decision revision and explicit adjustment, never rewrite a closed payroll or pension cut.

**Exact projection.** From a sealed opening snapshot, use independently sourced movement IDs for service, signed valuation changes, assessed interest, cash contributions, verified net returns, benefit-related obligation releases and asset outflows. For IP07, assets close as USD450,000 + USD45,000 + USD0 - USD20,000 = USD475,000; assets less obligation equals -USD95,000. Positive movement increases its stated balance; decreases are explicitly signed by operation kind, never inferred by an absolute amount. A reported zero must carry evidence and remain zero. Missing or withheld data permits only a distinct scenario projection with assumptions, not a qualified close. Use one shared exact calculation path in Calculations; never use group accounting or payroll compatibility DTOs as authoritative inputs. Calculate per currency and membership cut; mixed-currency projection requires separately approved FX evidence or remains disaggregated. Round only at stated recognition or presentation boundary and retain full precision evidence. A positive funded position is not by itself a recognized asset or proof of a ceiling.

**Contribution.** Freeze pensionable earnings and scheme rates at the approved pay cut, with distinct employer and withheld employee portions. Store assessment, recognized amount, remittance observed and allocation as separate owner records. Application consumes a verified, same-currency external observation only up to its unallocated balance and the open obligation. Missing mapping or currency mismatch leaves the amount unapplied. Lock or version-check both balances in one transaction; on failure neither advances. Persist application, receipt and durable outbound event atomically where the qualified store permits. Use separate ledger/application identity and link the original obligation, so settlement cannot repeat original payroll expense. A reversed provider observation creates an authorized linked reversal rather than editing history. Vimbai records events and does not execute transfers.

**Transfer and recovery.** Treat requested, source authorized, source confirmed, destination accepted and owner reconciliation as separate states; timeout after authorization is Unknown, not cancelled. Destination credits only on qualified confirmation and a unique transfer identity; retry uses original input digest. No inference from matching totals across plans. Supplemental corrections retain both versions and independent evidence of reversed or applied effects. Segregate plan/member evidence from general company reporting. Legacy amount, zero and absence with ambiguous provenance carry an explicit migration status. Bind stable aliases to authoritative IDs, compare complete scoped histories, and block protected activation on unresolved collisions or missing owner receipts; never seed protected remittances or entitlements from legacy active status.

**Delivery sequence.** Add versioned contracts alongside legacy interfaces, implement deterministic pure exact math, qualify storage and policy ports, verify enrollment/cut and remittance replay under concurrency and restart, and compare two independent scoped reader paths before protected activation. Previously committed effects remain authoritative during read-only fallback. IP07–IP15 are proposed acceptance fixtures, not release evidence.


#### Revision 68: Recovery evidence

Pinned source rust/crates/domains/pensions/PENSIONS-DESIGN.md (blob 5f4adb84c24a38dbf6be545db8445ed11b61952e): The master distinguishes pension contribution deduction, receipt, reconciliation and allocation. The pinned owner tree has no Pensions Cargo package.

Proposed: Integrate Payroll, Payments and ledger evidence without creating a second ledger or claiming deductions were remitted.

Acceptance: IPX09 (NotRun): Payroll deducts USD100; fund verifies only USD80 remitted. Expected: Preserve USD100 deducted, USD80 received, USD20 unmatched. Member allocation cannot total USD100 absent other verified funds. IPX12 (NotRun): Defined-benefit member has earned a contractual pension while no individual units are owned. Expected: Expose earned entitlement, payable state and actuarial liability separately; do not present balance as individually withdrawable cash. IPX14 (NotRun): Benefit award exists, payment instruction sent, then payment is returned. Expected: Receipt is not final settlement; reopen outstanding balance via distinct returned evidence, and never resend on a new operation blindly.

#### Revision 68: Pension contribution, entitlement and settlement protocol

**Canonical source identity.** A contribution record binds `(tenant, book, scheme_id, member_id, contribution_period, payer_id, payroll_run_revision, payroll_line_id, operation_id, source_digest)`. An assessment links qualified scheme rules and exact Money. Deducted means supported Payroll evidence; received means verified remittance evidence; allocated means a separate qualified application to a member position. With USD100 deducted and USD80 verified received, the USD20 gap stays open with provenance. If the final result is unknown, use original operation lookup and do not allocate twice.

**Positions and corrections.** Keep accrued, vested, payable, projected, individually held assets and settled facts independently typed. Pensions evaluates contractual rights; actuarial tools calculate uncertain valuations; Accounting and Ledger Services own financial recognition and posting evidence. Legacy calculations that substitute expected for zero actual return stay compatible but cannot be reused as proof of actual return. For qualified records treat observed zero, absent observation and model expectation as distinct. Append corrections to a closed payroll period rather than mutating prior receipts or postings.

**Transfers and recoverability.** Freeze amount, currency, originating and receiving schemes, preserved rights, authorisation and basis cut before submission. Confirm actual outcomes through both relevant owners. Keep original operation identity across reconnect and resolve unknown outcomes before reissue. Pre-activation checks compare member IDs, rights, exact cash and receipt relations, not merely row totals; block migrations with mismatched joins. Recheck disclosure scope for each recovered member or beneficiary. These are design specifications, not a claim the Insurance or Pensions crates are implemented.

### Rev164: Pensions file-level implementation readiness

The pinned map contains 1,196 Rust paths. This overlay adds the remaining 1,084 colocated contracts and preserves original source and design content. [Acceptance and compatibility](PENSIONS-ACCEPTANCE-164.md) documents the qualified boundary; new acceptance is NotRun. This area is design-only at the pin. No source or workflow changed.

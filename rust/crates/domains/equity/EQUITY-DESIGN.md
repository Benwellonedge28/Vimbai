**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI EQUITY

### Comprehensive equity, ownership and capital management design specification

The Vimbai Equity crate shall become a comprehensive, scalable, secure and jurisdiction-independent equity management domain, supporting ownership, capital contributions, share capital, reserves, retained earnings, distributions, ownership changes and capital restructuring.

It shall expand the existing equity implementation rather than replace it with a separate V2 crate.

It must remain independent of financial posting authority, investment management, treasury, accounting calculations and other responsibilities already assigned to existing Vimbai components.

| Property                    | Specification                                                 |
| --------------------------- | ------------------------------------------------------------- |
| Repository                  | Benwellonedge28/Vimbai                                        |
| Crate location              | rust/crates/domains/equity/                                   |
| Classification              | Financial business domain                                     |
| Language                    | Safe Rust                                                     |
| Architecture                | Modular, configurable, extensible                             |
| Deployment                  | Offline, embedded, self-hosted, distributed and federated     |
| Design readiness target     | D4                                                            |
| Financial posting authority | Existing ledger kernel                                        |
| Monetary representation     | Authoritative common monetary types                           |
| Scalability                 | Individual ownership through multinational capital structures |

### 1\. Verified repository structure

I have inspected the actual equity directory through the Repository Manager.

Verified commit: `ad3f10b38638e5dfcd974e83862babc5d85f0b5b`

The equity crate already exists and contains 14 Rust source files.

```text
rust/crates/domains/equity/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── capital_reconstruction.rs
    ├── debentures.rs
    ├── equity_changes.rs
    ├── initial_investment.rs
    ├── issued_share_capital.rs
    ├── redemption_reserve.rs
    ├── reserves.rs
    ├── retained_profits.rs
    ├── share_classes.rs
    ├── share_events.rs
    ├── share_premium.rs
    ├── share_redemption.rs
    └── shares.rs
```

[View the verified equity crate in the repository](https://github.com/Benwellonedge28/Vimbai/tree/ad3f10b38638e5dfcd974e83862babc5d85f0b5b/rust/crates/domains/equity).

The proposed architecture must preserve and expand these existing capabilities, with explicit migration paths for every existing source file.

### 2\. Existing crate dependencies

The actual `Cargo.toml` identifies the package as:

```toml
[package]
name = "vimbai_service_equity"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
vimbai_ledger_services = { path = "../../kernel/ledger-services" }
serde_json = { workspace = true }
```

The existing package name should be preserved.

The crate already prohibits unsafe Rust and uses `vimbai_common::Money` for monetary calculations.

### 3\. Verified existing capabilities and weaknesses

I have read the complete crate manifest and `lib.rs`, together with the opening source sections of every existing equity module.

The source documentation explicitly identifies several inherited behaviours that must be addressed before production readiness.

| Existing module           | Existing functionality                                  | Required improvement                                                   |
| ------------------------- | ------------------------------------------------------- | ---------------------------------------------------------------------- |
| capital_reconstruction.rs | Capital reductions, adjustments and reserve conversions | Prevent repeated approval effects; reconcile all approved adjustments  |
| debentures.rs             | Debt issues, interest and redemption                    | Remove fixed 20% withholding and caller-supplied outstanding balances  |
| equity_changes.rs         | Equity transactions and statements                      | Strengthen exact input parsing and authoritative reconciliation        |
| initial_investment.rs     | Project outlay and capital allowance calculations       | Separate project investment from owner capital contributions           |
| issued_share_capital.rs   | Issues and shareholder register                         | Remove hardcoded one-unit nominal value for new operations             |
| redemption_reserve.rs     | Capital redemption reserve                              | Replace universal reserve formula with applicable rules                |
| reserves.rs               | Reserve allocations and utilisation                     | Remove ambiguous account fallbacks; enforce applicable restrictions    |
| retained_profits.rs       | Appropriations, dividends and adjustments               | Introduce authoritative approval and distribution eligibility          |
| share_classes.rs          | Authorised capital, issues and buybacks                 | Strengthen issuer scoping, class rights and concurrent capacity checks |
| share_events.rs           | Bonus shares and rights issues                          | Correct entitlement reconciliation and unknown reserve handling        |
| share_premium.rs          | Premium recognition and utilisation                     | Enforce applicable issue and utilisation restrictions                  |
| share_redemption.rs       | Redemption lifecycle and fresh-issue funding            | Reconcile funding with reserve requirements                            |
| shares.rs                 | Ordinary and preference shares and dividends            | Unify ownership records and ensure authoritative posting coordination  |

### 3.1 Critical existing issues

The following are not speculative architectural concerns. They are behaviours explicitly described in the inspected source files.

* Issued share capital assumes a nominal value of one currency unit per share.

* Debenture interest uses a fixed withholding rate of 20%.

* Debenture accrual accepts the outstanding quantity from the caller.

* Capital reconstruction approval can be repeated.

* Rights renunciation counts one unit rather than the actual number of shares renounced.

* Unrecognised reserve names and transaction purposes can fall back to unrelated accounts.

* Some reserve minimum balances are recorded but not enforced.

* Some appropriations are automatically marked approved.

* Share redemption funding does not update the associated reserve requirement.

* Ordinary and preference share services build journal entries and return them without posting them.

These behaviours must not be silently changed in historical records. New operations should use corrected, versioned contracts, with explicit migration and compatibility handling.

The existing equity crate is a substantial foundation, but the verified behaviours prevent it from being certified as production-ready global equity infrastructure.

### PART I — EQUITY DOMAIN ARCHITECTURE

### 4\. Purpose

Vimbai Equity shall manage the economic ownership and capital structure of an entity throughout its lifecycle.

It must support entities from their formation, initial capitalisation and subsequent growth through ownership transfers, distributions, restructuring, succession and dissolution.

The crate shall support both entities that issue shares and entities whose ownership is represented through other legally recognised capital arrangements.

### 5\. Supported ownership models

| Entity or Book type        | Equity capabilities                                           |
| -------------------------- | ------------------------------------------------------------- |
| Personal                   | Owner capital and accumulated net assets                      |
| Household                  | Contributions, ownership interests and accumulated capital    |
| Sole trader                | Owner capital, drawings and retained profits                  |
| Partnership                | Capital and ownership integration with the partnership domain |
| Community                  | Member contributions and applicable ownership interests       |
| Cooperative                | Member capital, shares and surplus distributions              |
| Private company            | Share capital, shareholders, reserves and distributions       |
| Public company             | Complex share classes and corporate actions                   |
| Non-profit                 | Applicable accumulated funds and net-asset classifications    |
| Trust                      | Beneficial interests where legally applicable                 |
| Government                 | Applicable public-sector net assets and contributed capital   |
| Multinational group        | Entity-level capital and group-accounting integration         |
| International organisation | Configurable contributed capital and fund interests           |

The equity crate must not assume that every organisation has shareholders, authorised share capital or distributable profits.

Entity-specific capabilities shall be resolved from authoritative organisation and Book configuration.

### 6\. Architectural principles

| Principle               | Requirement                                                               |
| ----------------------- | ------------------------------------------------------------------------- |
| Universal applicability | Support different legal and economic ownership structures                 |
| Exactness               | No floating-point monetary arithmetic                                     |
| Configurability         | No fixed nominal values, tax rates or legal thresholds                    |
| Historical integrity    | Preserve historical ownership and capital movements                       |
| Security                | Authoritative access control and approval enforcement                     |
| Concurrency             | Prevent oversubscription and duplicate corporate actions                  |
| Resilience              | Recover interrupted capital operations safely                             |
| Scalability             | Support large ownership registers and corporate actions                   |
| Offline-first           | Permit eligible local operations                                          |
| Interoperability        | Integrate external ownership records through approved adapters            |
| Auditability            | Every material change must be traceable                                   |
| Temporal correctness    | Support effective-date and historical ownership queries                   |
| Modularity              | Independent, clearly owned subsystems                                     |
| Extensibility           | New instruments and ownership arrangements without architectural redesign |

### 7\. Architectural boundaries

Vimbai Books and user interfaces

Application orchestration

Cross-domain workflows and authoritative security context

### Vimbai Equity

Ownership and shareholder registers

Capital and financial instruments

Corporate actions and restructuring

Distributions and reserves

Equity policies and lifecycle

Historical ownership and equity views

Ledger services

Common monetary types

Database adapters

Authoritative calculation contracts

Authoritative financial posting

Existing ledger kernel and persistence contracts

### 8\. Non-duplication matrix

| Component                      | Responsibility retained outside equity                                            |
| ------------------------------ | --------------------------------------------------------------------------------- |
| ledger-core                    | Double-entry invariants, financial posting authority, immutable financial history |
| ledger-services                | Ledger-facing services and account-purpose resolution                             |
| common                         | Money, shared identifiers and common financial primitives                         |
| accounting                     | Recognition, measurement, accounting principles and account classification        |
| calculations/equity_payroll    | Applicable reusable equity calculation algorithms                                 |
| calculations/capital_valuation | Financial and capital valuation                                                   |
| calculations/group_accounting  | Consolidation calculations                                                        |
| finance                        | Financing analysis and financial management                                       |
| investment                     | Investor-side holdings and investment management, where established               |
| treasury                       | Liquidity, cash management and financing execution                                |
| partnerships                   | Partner-specific capital agreements and profit-sharing rules                      |
| taxation                       | Tax determination and withholding calculations                                    |
| compliance                     | Regulatory obligations and compliance evaluation                                  |
| reporting                      | General financial report presentation and distribution                            |
| audit                          | Independent audit and assurance                                                   |
| security                       | Zero-trust policies                                                               |
| RBAC and ABAC                  | Authorisation decisions                                                           |
| Identity                       | Authoritative identity records                                                    |
| Tenancy                        | Organisation and Book ownership                                                   |
| Database adapter               | Transactions, storage, locking and persistence                                    |
| Offline-sync                   | Replication and conflict resolution                                               |
| Events                         | Event delivery infrastructure                                                     |
| Runtime                        | Scheduling, concurrency and operational resilience                                |
| Application                    | Cross-domain orchestration                                                        |

The equity crate owns the issuer's equity lifecycle and economic ownership records. It does not become another general financial engine.

### PART II — COMPREHENSIVE DIRECTORY STRUCTURE

### 9\. Crate root

```text
rust/crates/domains/equity/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

All expanded directories below are proposed target architecture. Existing files shall be migrated incrementally, preserving public interfaces where appropriate.

### 10\. Foundation and domain model

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── context.rs
│   ├── invariants.rs
│   ├── effective_date.rs
│   ├── quantity.rs
│   ├── ownership_fraction.rs
│   ├── version.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── equity_entity.rs
│   ├── equity_interest.rs
│   ├── capital_structure.rs
│   ├── ownership_position.rs
│   ├── equity_movement.rs
│   ├── equity_event.rs
│   ├── instrument.rs
│   ├── rights.rs
│   ├── restrictions.rs
│   └── status.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── policy_provider.rs
    ├── calculation_provider.rs
    ├── posting_intent.rs
    ├── operation_outcome.rs
    └── external_evidence.rs
```

### Responsibilities

The foundation shall establish equity-specific quantities, ownership fractions, identifiers and invariants.

Share quantities must not be represented as monetary amounts. Whole and fractional ownership units must be supported where legally permitted.

Ownership percentages shall use exact decimal or rational representations.

### 11\. Equity policy infrastructure

```text
src/policies/
├── mod.rs
├── registry.rs
├── resolution.rs
├── applicability.rs
├── versioning.rs
├── validation.rs
│
├── entity/
│   ├── mod.rs
│   ├── legal_form.rs
│   ├── ownership_model.rs
│   ├── permitted_instruments.rs
│   └── capital_requirements.rs
│
├── jurisdiction/
│   ├── mod.rs
│   ├── applicability.rs
│   ├── legal_capital.rs
│   ├── distribution_restrictions.rs
│   ├── ownership_restrictions.rs
│   └── statutory_requirements.rs
│
├── accounting/
│   ├── mod.rs
│   ├── classification_binding.rs
│   ├── recognition_binding.rs
│   ├── measurement_binding.rs
│   └── disclosure_binding.rs
│
└── corporate/
    ├── mod.rs
    ├── constitutional_terms.rs
    ├── class_rights.rs
    ├── approval_requirements.rs
    ├── transfer_restrictions.rs
    └── distribution_policy.rs
```

The equity domain shall interpret equity-specific terms and consume authoritative accounting, compliance and legal-policy decisions.

It shall not maintain an independent universal accounting standards engine.

### 12\. Ownership management

```text
src/ownership/
├── mod.rs
├── owner.rs
├── interest.rs
├── ownership_type.rs
├── ownership_scope.rs
│
├── register/
│   ├── mod.rs
│   ├── shareholder_register.rs
│   ├── member_register.rs
│   ├── holder_position.rs
│   ├── register_entry.rs
│   ├── registration.rs
│   ├── correction.rs
│   └── reconciliation.rs
│
├── beneficial/
│   ├── mod.rs
│   ├── beneficial_interest.rs
│   ├── direct_ownership.rs
│   ├── indirect_ownership.rs
│   ├── nominee_interest.rs
│   ├── trust_interest.rs
│   ├── ownership_chain.rs
│   └── disclosure_binding.rs
│
├── control/
│   ├── mod.rs
│   ├── voting_interest.rs
│   ├── economic_interest.rs
│   ├── control_relationship.rs
│   ├── joint_control_binding.rs
│   └── significant_influence_binding.rs
│
├── history/
│   ├── mod.rs
│   ├── effective_history.rs
│   ├── ownership_snapshot.rs
│   ├── historical_position.rs
│   ├── correction_history.rs
│   └── ownership_timeline.rs
│
└── succession/
    ├── mod.rs
    ├── transmission.rs
    ├── inheritance.rs
    ├── estate_interest.rs
    ├── successor_registration.rs
    └── evidence_binding.rs
```

The equity crate shall reference authoritative identities rather than maintain another identity database.

Legal ownership, beneficial ownership, voting power and economic interest must be separately representable.

### 13\. Capital structure

```text
src/capital/
├── mod.rs
├── structure.rs
├── capital_component.rs
├── capital_status.rs
│
├── authorised/
│   ├── mod.rs
│   ├── authorisation.rs
│   ├── capacity.rs
│   ├── increase.rs
│   ├── reduction.rs
│   └── validation.rs
│
├── issued/
│   ├── mod.rs
│   ├── issued_capital.rs
│   ├── issue_record.rs
│   ├── capital_summary.rs
│   └── reconciliation.rs
│
├── subscribed/
│   ├── mod.rs
│   ├── subscription.rs
│   ├── commitment.rs
│   ├── allocation.rs
│   └── cancellation.rs
│
├── paid_up/
│   ├── mod.rs
│   ├── paid_capital.rs
│   ├── unpaid_capital.rs
│   ├── capital_calls.rs
│   ├── instalments.rs
│   └── settlement_binding.rs
│
├── contributed/
│   ├── mod.rs
│   ├── owner_contribution.rs
│   ├── cash_contribution.rs
│   ├── non_cash_contribution.rs
│   ├── additional_contribution.rs
│   └── contribution_reversal.rs
│
├── premium/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── utilisation.rs
│   ├── adjustment.rs
│   ├── restrictions.rs
│   └── summary.rs
│
└── maintenance/
    ├── mod.rs
    ├── legal_capital.rs
    ├── capital_preservation.rs
    ├── capital_deficiency.rs
    ├── capital_adequacy_binding.rs
    └── reconciliation.rs
```

Authorised capital shall be optional where the applicable legal structure does not use it.

The runtime model must not impose one universal capital structure on every jurisdiction.

### 14\. Equity instruments and share classes

```text
src/instruments/
├── mod.rs
├── instrument_definition.rs
├── classification.rs
├── terms.rs
│
├── classes/
│   ├── mod.rs
│   ├── class_definition.rs
│   ├── class_registry.rs
│   ├── class_amendment.rs
│   ├── nominal_value.rs
│   ├── no_par_value.rs
│   ├── issuance_capacity.rs
│   └── class_conversion.rs
│
├── ordinary/
│   ├── mod.rs
│   ├── definition.rs
│   ├── rights.rs
│   └── participation.rs
│
├── preference/
│   ├── mod.rs
│   ├── definition.rs
│   ├── cumulative.rs
│   ├── non_cumulative.rs
│   ├── participating.rs
│   ├── convertible.rs
│   ├── redeemable.rs
│   └── priority.rs
│
├── member_units/
│   ├── mod.rs
│   ├── cooperative_units.rs
│   ├── membership_interests.rs
│   └── contribution_units.rs
│
├── rights/
│   ├── mod.rs
│   ├── voting.rs
│   ├── dividend.rs
│   ├── liquidation.rs
│   ├── conversion.rs
│   ├── redemption.rs
│   ├── participation.rs
│   ├── preemption.rs
│   └── protective_rights.rs
│
└── classification_boundary/
    ├── mod.rs
    ├── equity_binding.rs
    ├── liability_binding.rs
    ├── compound_instrument.rs
    └── reclassification.rs
```

An instrument described legally as a share must not automatically be classified as accounting equity.

Redeemable preference shares and other instruments containing contractual payment obligations require authoritative classification.

### 15\. Share issuance

```text
src/issuance/
├── mod.rs
├── issuance_request.rs
├── issuance_plan.rs
├── eligibility.rs
├── authorisation.rs
├── pricing.rs
├── allotment.rs
├── subscription_binding.rs
├── consideration.rs
├── non_cash_consideration.rs
├── issuance_costs.rs
├── capital_allocation.rs
├── register_update.rs
├── settlement_binding.rs
├── posting_intent.rs
├── completion.rs
├── cancellation.rs
└── reconciliation.rs
```

All issuance routes shall use one authoritative issuance lifecycle.

Ordinary shares, preference shares, rights issues, bonus issues and conversions must not maintain conflicting issued-share totals.

### 16\. Ownership transfers

```text
src/transfers/
├── mod.rs
├── transfer_request.rs
├── transfer_terms.rs
├── eligibility.rs
├── holder_validation.rs
├── quantity_validation.rs
├── transfer_restrictions.rs
├── preemption_binding.rs
├── approval_binding.rs
├── consideration.rs
├── settlement_binding.rs
├── register_update.rs
├── completion.rs
├── cancellation.rs
└── reconciliation.rs
```

The transfer of existing shares between shareholders must be distinguished from the issuance of new shares.

A shareholder-to-shareholder transfer does not ordinarily create additional issuer share capital.

### 17\. Corporate actions

```text
src/corporate_actions/
├── mod.rs
├── action.rs
├── announcement.rs
├── eligibility_snapshot.rs
├── record_date.rs
├── effective_date.rs
├── entitlement.rs
├── approval_binding.rs
├── execution.rs
├── reconciliation.rs
│
├── bonus/
│   ├── mod.rs
│   ├── bonus_issue.rs
│   ├── entitlement_ratio.rs
│   ├── reserve_capitalisation.rs
│   ├── allocation.rs
│   └── completion.rs
│
├── rights/
│   ├── mod.rs
│   ├── offer.rs
│   ├── entitlement.rs
│   ├── acceptance.rs
│   ├── renunciation.rs
│   ├── transfer.rs
│   ├── oversubscription.rs
│   ├── allocation.rs
│   ├── expiry.rs
│   └── completion.rs
│
├── splits/
│   ├── mod.rs
│   ├── share_split.rs
│   ├── reverse_split.rs
│   ├── fractional_entitlement.rs
│   └── capital_preservation.rs
│
├── conversions/
│   ├── mod.rs
│   ├── class_conversion.rs
│   ├── conversion_ratio.rs
│   ├── entitlement_adjustment.rs
│   └── completion.rs
│
├── reorganisations/
│   ├── mod.rs
│   ├── exchange_of_interests.rs
│   ├── merger_binding.rs
│   ├── demerger_binding.rs
│   ├── spin_off_binding.rs
│   └── ownership_reallocation.rs
│
└── fractions/
    ├── mod.rs
    ├── fractional_policy.rs
    ├── residual_allocation.rs
    └── cash_in_lieu_binding.rs
```

Corporate actions shall use immutable eligibility snapshots and versioned entitlement rules.

Large actions affecting millions of shareholders shall support incremental processing without duplicating financial effects.

### 18\. Buybacks, treasury shares and redemptions

```text
src/
├── buybacks/
│   ├── mod.rs
│   ├── buyback_plan.rs
│   ├── eligibility.rs
│   ├── authorisation.rs
│   ├── funding_binding.rs
│   ├── acquisition.rs
│   ├── cancellation.rs
│   └── reconciliation.rs
│
├── treasury_shares/
│   ├── mod.rs
│   ├── position.rs
│   ├── acquisition.rs
│   ├── reissue.rs
│   ├── cancellation.rs
│   ├── rights_suspension.rs
│   └── reconciliation.rs
│
└── redemption/
    ├── mod.rs
    ├── redemption_request.rs
    ├── terms.rs
    ├── eligibility.rs
    ├── funding.rs
    ├── fresh_issue_binding.rs
    ├── reserve_requirement.rs
    ├── statutory_evidence.rs
    ├── settlement_binding.rs
    ├── completion.rs
    ├── cancellation.rs
    └── reconciliation.rs
```

Treasury shares shall be distinguished from treasury cash-management activities.

The equity crate owns the issuer's reacquired ownership instruments. Treasury owns liquidity and funding coordination.

### 19\. Reserves

```text
src/reserves/
├── mod.rs
├── reserve_definition.rs
├── registry.rs
├── reserve_classification.rs
├── reserve_position.rs
├── restrictions.rs
│
├── general/
│   ├── mod.rs
│   ├── creation.rs
│   ├── allocation.rs
│   ├── utilisation.rs
│   └── release.rs
│
├── statutory/
│   ├── mod.rs
│   ├── legal_reserve.rs
│   ├── mandatory_allocation.rs
│   ├── restriction_binding.rs
│   └── release_eligibility.rs
│
├── redemption/
│   ├── mod.rs
│   ├── requirement.rs
│   ├── creation.rs
│   ├── funding_adjustment.rs
│   ├── utilisation.rs
│   └── reconciliation.rs
│
├── restricted/
│   ├── mod.rs
│   ├── distributability.rs
│   ├── minimum_balance.rs
│   ├── purpose_restriction.rs
│   └── release_authorisation.rs
│
├── other_equity_components/
│   ├── mod.rs
│   ├── revaluation_binding.rs
│   ├── translation_binding.rs
│   ├── hedging_binding.rs
│   └── oci_binding.rs
│
└── movements/
    ├── mod.rs
    ├── allocation.rs
    ├── utilisation.rs
    ├── transfer.rs
    ├── reclassification.rs
    └── reconciliation.rs
```

Reserve classifications must be configurable and accounting-standard aware.

The equity domain shall not independently calculate asset revaluations, currency translation differences, hedge effectiveness or other comprehensive income.

It shall consume recognised amounts from authoritative components.

### 20\. Retained earnings and accumulated capital

```text
src/retained_earnings/
├── mod.rs
├── opening_position.rs
├── accumulated_profit.rs
├── accumulated_loss.rs
├── current_period_result_binding.rs
├── carry_forward.rs
│
├── appropriations/
│   ├── mod.rs
│   ├── proposal.rs
│   ├── allocation.rs
│   ├── approval_binding.rs
│   ├── completion.rs
│   └── reconciliation.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── prior_period_binding.rs
│   ├── accounting_policy_change.rs
│   ├── error_correction.rs
│   └── restatement_binding.rs
│
└── distributability/
    ├── mod.rs
    ├── available_earnings.rs
    ├── restricted_earnings.rs
    ├── accumulated_losses.rs
    ├── legal_constraints.rs
    └── eligibility.rs
```

Profit recognition shall remain authoritative in accounting.

The equity crate shall coordinate appropriations and ownership-related distributions using recognised results.

### 21\. Dividends and distributions

```text
src/distributions/
├── mod.rs
├── distribution_definition.rs
├── distribution_policy.rs
├── eligibility.rs
├── distributable_amount.rs
├── record_date.rs
├── entitlement_snapshot.rs
│
├── dividends/
│   ├── mod.rs
│   ├── declaration.rs
│   ├── ordinary.rs
│   ├── preference.rs
│   ├── interim.rs
│   ├── final_dividend.rs
│   ├── special.rs
│   ├── arrears.rs
│   └── dividend_priority.rs
│
├── allocation/
│   ├── mod.rs
│   ├── per_share.rs
│   ├── proportional.rs
│   ├── class_priority.rs
│   ├── participation.rs
│   ├── fractional_residual.rs
│   └── reconciliation.rs
│
├── forms/
│   ├── mod.rs
│   ├── cash.rs
│   ├── non_cash.rs
│   ├── scrip.rs
│   ├── reinvestment.rs
│   └── return_of_capital.rs
│
├── settlement/
│   ├── mod.rs
│   ├── payable_binding.rs
│   ├── withholding_binding.rs
│   ├── payment_binding.rs
│   ├── partial_payment.rs
│   ├── unpaid_distribution.rs
│   └── reconciliation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── proposal.rs
    ├── approval_binding.rs
    ├── declaration.rs
    ├── entitlement_finalisation.rs
    ├── completion.rs
    └── cancellation.rs
```

Dividend withholding rates must be supplied by authoritative taxation policies.

The equity crate shall not initiate external money transfers independently of approved application and settlement mechanisms.

### 22\. Owner capital and drawings

```text
src/owner_capital/
├── mod.rs
├── capital_account_binding.rs
├── opening_capital.rs
├── additional_capital.rs
├── capital_withdrawal.rs
├── drawings.rs
├── non_cash_drawings.rs
├── profit_allocation_binding.rs
├── ownership_adjustment.rs
├── closing_capital.rs
└── reconciliation.rs
```

This subsystem supports non-share-based ownership structures without forcing sole traders or households to create artificial share classes.

Partner-specific profit-sharing and capital agreements remain with the partnership domain.

### 23\. Capital reconstruction

```text
src/reconstruction/
├── mod.rs
├── scheme.rs
├── proposal.rs
├── eligibility.rs
├── capital_structure_before.rs
├── capital_structure_after.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── capital_reduction.rs
│   ├── capital_increase.rs
│   ├── loss_write_off.rs
│   ├── reserve_conversion.rs
│   └── interest_reallocation.rs
│
├── execution/
│   ├── mod.rs
│   ├── approval_binding.rs
│   ├── execution_plan.rs
│   ├── posting_intents.rs
│   ├── ownership_update.rs
│   ├── completion.rs
│   └── recovery.rs
│
└── verification/
    ├── mod.rs
    ├── scheme_validation.rs
    ├── capital_reconciliation.rs
    ├── ownership_reconciliation.rs
    └── completion_evidence.rs
```

A reconstruction shall not be marked completed merely because an approval record was created.

All mandatory financial and ownership effects must be confirmed.

### 24\. Equity-linked financing

```text
src/equity_linked/
├── mod.rs
├── instrument_reference.rs
├── classification_binding.rs
│
├── convertibles/
│   ├── mod.rs
│   ├── conversion_terms.rs
│   ├── equity_component.rs
│   ├── conversion_eligibility.rs
│   ├── conversion_execution.rs
│   └── liability_extinguishment_binding.rs
│
├── warrants/
│   ├── mod.rs
│   ├── warrant_terms.rs
│   ├── entitlement.rs
│   ├── exercise.rs
│   └── expiry.rs
│
└── options/
    ├── mod.rs
    ├── option_terms.rs
    ├── exercise_eligibility.rs
    ├── exercise.rs
    ├── settlement_binding.rs
    └── expiry.rs
```

### Treatment of the existing debentures service

The inspected `debentures.rs` manages borrowed money, coupons, withholding and redemption.

Ordinary debt instruments are not equity.

Therefore:

* Existing debenture API contracts shall be preserved during migration.

* Debt issuance, coupon accrual and debt redemption should ultimately reside with the verified financing or debt-management owner.

* Equity shall retain only the ownership-related effects of convertible and compound instruments.

* Existing debt records shall not be silently reclassified.

The final destination of the legacy debenture implementation requires inspection of the finance, treasury and related crates.

### 25\. Employee and ownership incentive instruments

```text
src/incentives/
├── mod.rs
├── plan_reference.rs
├── grant.rs
├── entitlement.rs
├── vesting_terms.rs
├── vested_interest.rs
├── exercise.rs
├── forfeiture.rs
├── expiry.rs
├── settlement_binding.rs
├── dilution_effect.rs
└── accounting_binding.rs
```

The equity crate shall manage ownership instruments resulting from approved incentive plans.

Payroll compensation, employment benefits, valuation and share-based payment expense recognition remain with their respective authoritative components.

### 26\. Capitalisation tables and dilution

```text
src/capitalisation/
├── mod.rs
├── cap_table.rs
├── issued_basis.rs
├── outstanding_basis.rs
├── fully_diluted_basis.rs
├── ownership_percentage.rs
├── voting_percentage.rs
├── economic_percentage.rs
├── dilution.rs
├── potential_instruments.rs
├── scenario.rs
├── historical_snapshot.rs
└── reconciliation.rs
```

Capitalisation tables shall support both current and hypothetical ownership structures.

Hypothetical scenarios must never alter actual ownership or financial records.

### 27\. Equity agreements and restrictions

```text
src/agreements/
├── mod.rs
├── agreement_reference.rs
├── shareholder_terms.rs
├── subscription_terms.rs
├── voting_terms.rs
├── transfer_terms.rs
├── lockup.rs
├── preemption.rs
├── right_of_first_refusal.rs
├── tag_along.rs
├── drag_along.rs
├── anti_dilution.rs
├── protective_provisions.rs
├── effective_version.rs
└── enforcement_binding.rs
```

The equity crate shall maintain structured economic terms and references to authoritative agreements.

Document storage, signatures and general contract management must remain with the existing document and relevant legal or compliance components.

### 28\. Governance-related equity rights

```text
src/governance/
├── mod.rs
├── voting_entitlement.rs
├── voting_snapshot.rs
├── class_consent.rs
├── ownership_threshold.rs
├── quorum_evidence_binding.rs
├── resolution_reference.rs
├── approval_evidence.rs
└── governance_restrictions.rs
```

Equity governance shall establish ownership-based entitlements and restrictions.

It must not become a general board-management, election or corporate-administration system.

### 29\. Dissolution and liquidation

```text
src/liquidation/
├── mod.rs
├── liquidation_context.rs
├── recognised_net_assets_binding.rs
├── ownership_entitlement.rs
├── class_priority.rs
├── liquidation_preference.rs
├── residual_distribution.rs
├── capital_return.rs
├── interest_extinguishment.rs
├── register_closure.rs
└── reconciliation.rs
```

The equity domain shall determine eligible residual ownership distributions using authoritative liability, solvency and accounting information.

Creditor claims and insolvency administration remain outside its ownership.

### 30\. Group ownership integration

```text
src/group_ownership/
├── mod.rs
├── ownership_relationship.rs
├── direct_interest.rs
├── indirect_interest.rs
├── ownership_change.rs
├── acquisition_binding.rs
├── disposal_binding.rs
├── non_controlling_interest_binding.rs
├── consolidation_evidence.rs
└── historical_relationship.rs
```

The equity crate shall provide ownership evidence to consolidation and group-accounting components.

It shall not independently calculate goodwill, consolidation eliminations or acquisition accounting.

### PART III — INTEGRATION, CORRECTNESS AND SECURITY

### 31\. Financial posting integration

```text
src/posting/
├── mod.rs
├── intent.rs
├── operation_identity.rs
├── account_purpose_binding.rs
├── recognition_binding.rs
├── consideration_binding.rs
├── submission_contract.rs
├── commit_receipt.rs
├── completion_gate.rs
├── reversal_binding.rs
└── reconciliation.rs
```

The equity crate shall produce typed financial operation intents.

It shall not directly maintain an independent journal, ledger chain or account-balance engine.

Equity operation requested

Issuance, redemption, contribution or distribution

Equity validation

Ownership, terms, quantities and eligibility

Authoritative approvals

Security, governance and compliance

Accounting recognition

Applicable accounting treatment

Authoritative posting

Existing ledger and storage contracts

Equity state finalisation

Confirmed financial outcome

Current ownership and equity views

Reconciled domain state

Where equity records and financial posting must change atomically, the application and storage transaction boundary must support that guarantee.

If atomic cross-component execution is unavailable, the operation must use a recoverable lifecycle with explicit pending and uncertain states. It must not falsely report completion.

### 32\. Accounting integration

```text
src/accounting_integration/
├── mod.rs
├── classification_binding.rs
├── recognition_binding.rs
├── measurement_binding.rs
├── account_mapping.rs
├── transaction_cost_binding.rs
├── distribution_recognition.rs
├── reclassification_binding.rs
├── disclosure_evidence.rs
└── reconciliation.rs
```

The crate shall support applicable accounting frameworks, including IFRS, IPSAS and national accounting requirements, through authoritative accounting contracts.

Relevant accounting considerations include IAS 32 financial instrument classification, IAS 1 equity presentation or applicable successor requirements, IAS 8 corrections and policy changes, IAS 10 subsequent events, IFRS 2 share-based payments and IFRS 10 ownership-related consolidation requirements.

These are integration requirements, not permission to duplicate accounting standards inside equity.

### 33\. Taxation integration

```text
src/tax_integration/
├── mod.rs
├── withholding_request.rs
├── withholding_result.rs
├── owner_tax_context.rs
├── distribution_tax_binding.rs
├── capital_transaction_binding.rs
├── treaty_evidence.rs
└── reporting_evidence.rs
```

No fixed dividend or debenture withholding percentage shall be embedded in the equity implementation.

Tax exemptions, residency, treaties and jurisdictional rules shall be resolved by the authoritative taxation and compliance components.

### 34\. Security and privacy

```text
src/security/
├── mod.rs
├── context_binding.rs
├── issuer_scope.rs
├── ownership_scope.rs
├── permission_binding.rs
├── approval_binding.rs
├── segregation_of_duties.rs
├── sensitive_register_access.rs
├── beneficial_ownership_privacy.rs
├── export_authorisation.rs
└── evidence.rs
```

The equity crate shall enforce authoritative security decisions for ownership changes, capital issues, distributions, reserve transfers and restructuring.

Shareholder and beneficial ownership information must not be unnecessarily exposed across organisations or Books.

### 35\. Concurrency and consistency

```text
src/concurrency/
├── mod.rs
├── operation_version.rs
├── expected_state.rs
├── capacity_guard.rs
├── ownership_guard.rs
├── entitlement_guard.rs
├── reserve_guard.rs
├── approval_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

These modules shall define equity-specific concurrency requirements, not implement another executor or database-locking engine.

### Concurrent operation example

Authorised share capital example

### 1,000 shares

Already issued

800

Remaining issuance capacity: 200 shares

Request A

### 150

New shares

Request B

### 100

New shares

Combined demand exceeds capacity by 50 shares.

Only an authorised combination within the available capacity may commit. Both requests must not independently succeed against the same stale balance.

The same guarantees apply to ownership transfers, dividend entitlements, reserve utilisation, redemptions and repeated reconstruction approvals.

### 36\. Distributed and offline equity

```text
src/synchronisation/
├── mod.rs
├── operation_identity.rs
├── ownership_authority.rs
├── offline_eligibility.rs
├── provisional_state.rs
├── conflict_contract.rs
├── authoritative_confirmation.rs
├── reconciliation.rs
└── recovery_binding.rs
```

Equity operations must support distributed execution without permitting conflicting ownership claims.

| Operation                       | Offline behaviour                  |
| ------------------------------- | ---------------------------------- |
| Read locally available register | Permitted under security policy    |
| Prepare issuance proposal       | Permitted                          |
| Model ownership dilution        | Permitted                          |
| Prepare distribution            | Permitted                          |
| Finalise exclusive issuance     | Requires authoritative capacity    |
| Transfer ownership              | Requires valid ownership authority |
| Redeem ownership interests      | Requires authoritative eligibility |
| Reconcile disconnected changes  | Existing synchronisation contracts |

A disconnected device must not independently create final ownership rights that conflict with another authoritative ownership record.

### 37\. Resilience and recovery

```text
src/recovery/
├── mod.rs
├── incomplete_operation.rs
├── uncertain_posting.rs
├── interrupted_issuance.rs
├── interrupted_transfer.rs
├── interrupted_distribution.rs
├── interrupted_reconstruction.rs
├── checkpoint_binding.rs
├── recovery_plan.rs
├── reconciliation.rs
└── verification.rs
```

The equity crate owns domain-specific recovery semantics. The runtime owns operational recovery and workload supervision.

Recovery shall never silently recreate shares, repeat dividend payments or rewrite committed financial history.

### 38\. Domain events

```text
src/events/
├── mod.rs
├── equity_event.rs
├── capital_contributed.rs
├── shares_issued.rs
├── ownership_transferred.rs
├── shares_redeemed.rs
├── reserve_changed.rs
├── dividend_declared.rs
├── distribution_completed.rs
├── capital_reconstructed.rs
├── ownership_corrected.rs
└── publication_binding.rs
```

Events shall describe committed or explicitly identified provisional domain facts.

Delivery, broker integration, retries and subscriptions shall remain with the existing event infrastructure.

### PART IV — REAL-TIME EQUITY INFORMATION

### 39\. Statements and projections

```text
src/views/
├── mod.rs
├── equity_position.rs
├── capital_position.rs
├── ownership_position.rs
├── reserve_position.rs
├── retained_earnings_position.rs
├── distribution_position.rs
│
├── statements/
│   ├── mod.rs
│   ├── changes_in_equity.rs
│   ├── capital_movements.rs
│   ├── reserve_movements.rs
│   ├── retained_earnings_movements.rs
│   └── owner_capital_statement.rs
│
├── historical/
│   ├── mod.rs
│   ├── as_of.rs
│   ├── date_range.rs
│   ├── effective_snapshot.rs
│   └── comparative.rs
│
└── freshness/
    ├── mod.rs
    ├── committed_version.rs
    ├── projection_progress.rs
    ├── consistency_status.rs
    └── reconciliation.rs
```

Users must be able to inspect their equity position at any supported point in time without waiting for a monthly or annual accounting close.

Financial amounts must reconcile to authoritative ledger state. Equity-specific quantities and rights must reconcile to authoritative ownership records.

### 40\. Ownership and equity analytics

```text
src/analytics/
├── mod.rs
├── ownership_concentration.rs
├── ownership_distribution.rs
├── capital_structure.rs
├── dilution_analysis.rs
├── voting_distribution.rs
├── reserve_composition.rs
├── distribution_history.rs
├── capital_movement_analysis.rs
└── calculation_binding.rs
```

These modules shall provide equity-specific analytical views and invoke authoritative calculation engines where necessary.

They shall not duplicate enterprise-wide financial analytics.

### 41\. Interactive capitalisation example

The following demonstrates how an equity issuance changes ownership percentages.

### Share issuance and dilution simulator

Existing shares

Founder's shares

New investor shares

Issue price (USD)

Capital raised

### $2,500.00

Total shares after issue

### 1,250

Before issuance

80.0%

20.0%

After issuance

64.0%

16.0%

20.0%

Founder

Other existing owners

New investor

Founder ownership after issuance

### 64.00%

Dilution: 16.00 percentage points.Illustrative simulator assuming equal economic rights per share. Production calculations must use exact arithmetic and applicable instrument terms.

### PART V — FUNDAMENTAL EQUITY GUARANTEES

### 42\. Ownership invariants

| Invariant                | Mandatory behaviour                                                        |
| ------------------------ | -------------------------------------------------------------------------- |
| Ownership conservation   | Transfers preserve total outstanding interests                             |
| Valid issuance           | New interests require valid authorisation                                  |
| Capacity protection      | Authorised capacity cannot be exceeded where applicable                    |
| Holder protection        | A holder cannot transfer more than available eligible interests            |
| Class integrity          | Rights remain consistent with effective class terms                        |
| Entitlement integrity    | Distributions use the correct ownership snapshot                           |
| Historical integrity     | Previous ownership states remain reconstructable                           |
| Issuer isolation         | Capital records cannot cross unauthorised issuer boundaries                |
| Treasury share treatment | Reacquired interests receive applicable rights treatment                   |
| Fractional precision     | No silent loss of ownership units                                          |
| Reconciliation           | Register totals agree with authoritative issued and outstanding quantities |

### 43\. Capital invariants

The equity domain shall distinguish:

* Authorised capital.

* Issued capital.

* Subscribed capital.

* Called-up capital.

* Paid-up capital.

* Unpaid capital.

* Outstanding shares.

* Treasury shares.

* Cancelled shares.

* Share premium.

* Contributed capital.

* Restricted and unrestricted reserves.

* Retained earnings.

* Other recognised equity components.

These are not interchangeable quantities.

For example, a treasury share acquisition may reduce outstanding shares without immediately cancelling issued shares.

### 44\. Distribution invariants

A distribution must satisfy applicable ownership rights, authorisation, distributability, capital-maintenance restrictions and solvency requirements.

The sum of allocated entitlements must reconcile to the authorised distribution, subject to explicitly defined rounding and residual treatment.

Declaration, recognition of a payable and payment must remain distinguishable events.

### 45\. Financial invariants

| Guarantee      | Equity obligation                                                  |
| -------------- | ------------------------------------------------------------------ |
| Atomicity      | Preserve the required financial and ownership transaction boundary |
| Consistency    | Prevent invalid ownership and capital states                       |
| Isolation      | Protect concurrent and cross-organisation operations               |
| Durability     | Require authoritative commit confirmation                          |
| Immutability   | Preserve committed financial and ownership history                 |
| Determinism    | Produce consistent results from identical authoritative inputs     |
| Idempotency    | Prevent duplicate economic effects                                 |
| Traceability   | Link domain operations, approvals and posting receipts             |
| Recoverability | Reconcile interrupted and uncertain operations                     |

These complement rather than replace the ledger guarantees.

### 46\. Exact monetary and quantity arithmetic

Vimbai shall reuse `vimbai_common::Money`.

The equity domain shall distinguish monetary values, instrument quantities, percentages, exchange rates, ownership ratios and nominal values.

The existing six-decimal monetary wire policy must be respected where applicable, without unnecessarily restricting internal calculation precision or fractional ownership precision.

Conversion through floating-point numbers must not be used as the authoritative representation of financial inputs.

### PART VI — SCALABILITY AND PERFORMANCE

### 47\. Large-scale equity operations

The equity crate must support organisations with complex ownership structures and very large shareholder registers.

| Workload                        | Design requirement                        |
| ------------------------------- | ----------------------------------------- |
| Millions of shareholder records | Indexed and paginated access              |
| Large dividend distributions    | Incremental entitlement processing        |
| Complex corporate actions       | Durable execution and reconciliation      |
| Historical ownership queries    | Effective-date indexing                   |
| Multiple share classes          | Configurable rights and classification    |
| Concurrent transfers            | Transactional ownership validation        |
| Global ownership chains         | Scoped graph traversal and cycle handling |
| Large imports                   | Streaming validation                      |
| Historical reports              | Consistent snapshots                      |
| Distributed organisations       | Authoritative execution boundaries        |

There must be no arbitrary hardcoded architectural limit on shareholders, share classes, ownership events, organisations or corporate actions.

Actual deployments must enforce configurable resource limits.

### 48\. Performance integration

```text
src/performance/
├── mod.rs
├── query_requirements.rs
├── batch_contract.rs
├── streaming_contract.rs
├── projection_requirements.rs
├── incremental_processing.rs
└── workload_descriptor.rs
```

This subsystem shall specify equity workload requirements for the runtime and database adapters.

It shall not implement its own thread pools, distributed scheduler, caching infrastructure or database engine.

### PART VII — DATA MIGRATION AND COMPATIBILITY

### 49\. Import and migration

```text
src/migration/
├── mod.rs
├── legacy_schema.rs
├── legacy_identifiers.rs
├── legacy_nominal_value.rs
├── legacy_share_classes.rs
├── legacy_register.rs
├── legacy_reserves.rs
├── legacy_dividends.rs
├── legacy_debentures.rs
├── legacy_reconstruction.rs
├── legacy_posting_reconciliation.rs
├── validation.rs
└── migration_evidence.rs
```

Migration must preserve historical values, ownership rights, operation identifiers and financial posting references.

Generic file parsing, OCR, external-system connectors and database migration machinery remain with their authoritative components.

### 50\. Existing source migration matrix

| Existing source file      | Proposed destination                                                                |
| ------------------------- | ----------------------------------------------------------------------------------- |
| capital_reconstruction.rs | reconstruction/                                                                     |
| debentures.rs             | Compatibility layer pending financing-domain reconciliation                         |
| equity_changes.rs         | model/, views/statements/, posting/                                                 |
| initial_investment.rs     | Legacy compatibility; project appraisal moved to verified finance/calculation owner |
| issued_share_capital.rs   | capital/issued/, issuance/, ownership/register/                                     |
| redemption_reserve.rs     | reserves/redemption/                                                                |
| reserves.rs               | reserves/                                                                           |
| retained_profits.rs       | retained_earnings/, distributions/                                                  |
| share_classes.rs          | instruments/classes/, capital/authorised/, issuance/                                |
| share_events.rs           | corporate_actions/bonus/, corporate_actions/rights/                                 |
| share_premium.rs          | capital/premium/                                                                    |
| share_redemption.rs       | redemption/                                                                         |
| shares.rs                 | instruments/, issuance/, distributions/                                             |
| lib.rs                    | Public module registry and compatibility exports                                    |

Existing source files should not be deleted before their callers, tests, routes and persisted records have been reconciled.

### 51\. Compatibility layer

```text
src/compatibility/
├── mod.rs
├── legacy_exports.rs
├── legacy_commands.rs
├── legacy_responses.rs
├── legacy_service_routes.rs
├── contract_versions.rs
├── deprecation.rs
└── compatibility_validation.rs
```

Legacy interfaces shall delegate to the consolidated implementation wherever possible.

They must not become permanent competing business engines.

### PART VIII — MACHINE-READABLE CONTRACTS

### 52\. Contract structure

```text
equity/contracts/
├── equity-entity.schema.json
├── ownership-interest.schema.json
├── ownership-position.schema.json
├── shareholder-register.schema.json
├── capital-structure.schema.json
├── share-class.schema.json
├── instrument-terms.schema.json
├── issuance.schema.json
├── transfer.schema.json
├── corporate-action.schema.json
├── rights-entitlement.schema.json
├── buyback.schema.json
├── redemption.schema.json
├── reserve.schema.json
├── distribution.schema.json
├── reconstruction.schema.json
├── capitalisation-table.schema.json
├── posting-intent.schema.json
├── operation-outcome.schema.json
├── equity-event.schema.json
└── statement-of-equity.schema.json
```

Contracts shall specify identifiers, versions, effective dates, quantities, monetary representations, ownership scope, validation, state transitions and failure semantics.

Existing repository-level API contracts shall remain authoritative for external routes.

### 53\. Configurable equity policies

```text
equity/policies/
├── schema/
│   ├── equity-policy.schema.json
│   ├── instrument-policy.schema.json
│   └── distribution-policy.schema.json
├── entity_models/
├── instrument_templates/
├── ownership_models/
├── capital_rules/
├── reserve_rules/
├── distribution_rules/
├── corporate_action_rules/
└── compatibility/
```

Policy files must be versioned and validated.

Jurisdiction-specific legal rules require verified legal and regulatory evidence before being activated.

No country-specific example shall be treated as a universally applicable production policy.

### PART IX — VERIFICATION AND PRODUCTION ASSURANCE

### 54\. Comprehensive test structure

```text
equity/tests/
├── conformance/
├── integration/
├── ownership/
│   ├── register.rs
│   ├── beneficial_ownership.rs
│   ├── historical_ownership.rs
│   └── ownership_conservation.rs
├── capital/
│   ├── authorised_capacity.rs
│   ├── paid_up_capital.rs
│   └── capital_reconciliation.rs
├── instruments/
├── issuance/
├── transfers/
├── corporate_actions/
│   ├── rights_entitlements.rs
│   ├── bonus_issues.rs
│   ├── share_splits.rs
│   └── fractional_allocation.rs
├── buybacks/
├── treasury_shares/
├── redemption/
├── reserves/
├── retained_earnings/
├── distributions/
├── reconstruction/
├── equity_linked/
├── capitalisation/
├── posting/
├── accounting_integration/
├── taxation_integration/
├── security/
├── concurrency/
│   ├── simultaneous_issuance.rs
│   ├── simultaneous_transfer.rs
│   ├── simultaneous_redemption.rs
│   ├── reserve_contention.rs
│   └── duplicate_approval.rs
├── offline/
├── distributed/
├── recovery/
├── fault_injection/
├── property/
├── historical/
├── migration/
├── compatibility/
└── scale/
```

### 55\. Benchmark structure

```text
equity/benches/
├── shareholder_register.rs
├── ownership_queries.rs
├── issuance.rs
├── transfer.rs
├── corporate_actions.rs
├── distribution_allocation.rs
├── capitalisation.rs
├── historical_snapshots.rs
└── reconciliation.rs
```

### 56\. Mandatory acceptance criteria

| Test                                 | Required result                                  |
| ------------------------------------ | ------------------------------------------------ |
| Concurrent issuance                  | No unauthorised oversubscription                 |
| Duplicate issuance request           | No duplicate shares                              |
| Duplicate reconstruction approval    | No duplicate financial effects                   |
| Ownership transfer                   | Ownership quantities conserved                   |
| Share split                          | Correct quantity and rights adjustment           |
| Rights renunciation                  | Actual entitlement quantity reconciled           |
| Reserve utilisation                  | Applicable restrictions enforced                 |
| Dividend allocation                  | Entitlements reconcile exactly                   |
| Dividend withholding                 | Authoritative tax rules used                     |
| Preference instrument classification | Correct authoritative classification             |
| Unknown share class                  | Explicit rejection or supported extension        |
| Unknown reserve purpose              | No arbitrary account fallback                    |
| Interrupted posting                  | Uncertain outcome reconciled                     |
| Power loss                           | Safe recovery                                    |
| Cross-organisation access            | Rejected                                         |
| Historical query                     | Correct effective ownership state                |
| Ledger reconciliation                | Equity amounts agree with authoritative postings |
| Large ownership register             | Bounded memory and measured performance          |
| Offline conflict                     | No conflicting final ownership                   |
| Migration                            | Historical financial records preserved           |
| Safe Rust                            | No unsafe code                                   |

### PART X — DOCUMENTATION AND IMPLEMENTATION

### 57\. Documentation architecture

```text
equity/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── ownership-model.md
│   ├── capital-model.md
│   ├── posting-integration.md
│   ├── concurrency-model.md
│   └── security-model.md
├── subsystems/
├── contracts/
├── files/
├── policies/
├── migration/
├── operations/
└── verification/
```

Every implementation file must have a corresponding design contract.

The contract shall include:

```text
PURPOSE
STATUS
SCOPE
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
PUBLIC_CONTRACT
INPUTS
OUTPUTS
STATE_MODEL
DOMAIN_INVARIANTS
FINANCIAL_INVARIANTS
CONCURRENCY
SECURITY
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

Final documentation conventions must follow the applicable repository governance requirements.

### 58\. Implementation sequence

* Repository reconciliation — Inspect complete existing implementations, callers, dependencies, contracts and tests.

* Foundation — Establish exact equity quantities, typed contracts and invariants.

* Ownership consolidation — Unify shareholder registers, share classes and ownership positions.

* Capital management — Consolidate authorised, issued, subscribed and paid-up capital.

* Issuance and transfers — Establish authoritative lifecycle and concurrency controls.

* Financial integration — Connect operations to authoritative accounting and ledger contracts.

* Reserves and retained earnings — Correct restrictions, allocation and reconciliation.

* Distributions — Unify dividends, entitlements, withholding and settlement coordination.

* Corporate actions — Implement rights issues, bonus issues, splits and conversions.

* Restructuring and advanced instruments — Capital reconstruction, equity-linked instruments and ownership incentives.

* Historical and real-time views — Reconciled ownership and equity information.

* Distributed resilience — Safe offline operation, concurrency, recovery and large-scale processing.

* Migration and production assurance — Compatibility, verification, benchmarks and release gates.

Implementation must proceed through working, tested capabilities rather than creating empty modules.

### 59\. D4 design freeze requirements

Before declaring the equity crate ready for implementation at D4, the following must be established:

* Complete source inspection and dependency reconciliation.

* Verified ownership of every proposed subsystem.

* Complete per-file design contracts.

* Explicit migration paths for every existing service.

* Authoritative posting and transaction contracts.

* Verified accounting and calculation boundaries.

* Complete equity state machines.

* Exact monetary and ownership arithmetic requirements.

* Explicit concurrency and recovery guarantees.

* Security and organisational isolation contracts.

* Measurable acceptance criteria.

* Resolution of all known legacy behavioural defects.

### PART XI — CONSOLIDATED TARGET ARCHITECTURE

### 60\. Complete equity subsystem overview

```text
rust/crates/domains/equity/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── docs/
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── policies/
│   ├── ownership/
│   ├── capital/
│   ├── instruments/
│   ├── issuance/
│   ├── transfers/
│   ├── corporate_actions/
│   ├── buybacks/
│   ├── treasury_shares/
│   ├── redemption/
│   ├── reserves/
│   ├── retained_earnings/
│   ├── distributions/
│   ├── owner_capital/
│   ├── reconstruction/
│   ├── equity_linked/
│   ├── incentives/
│   ├── capitalisation/
│   ├── agreements/
│   ├── governance/
│   ├── liquidation/
│   ├── group_ownership/
│   ├── posting/
│   ├── accounting_integration/
│   ├── tax_integration/
│   ├── security/
│   ├── concurrency/
│   ├── synchronisation/
│   ├── recovery/
│   ├── events/
│   ├── views/
│   ├── analytics/
│   ├── performance/
│   ├── migration/
│   └── compatibility/
├── tests/
├── benches/
└── examples/
```

### 61\. Ultimate characteristics

Globally applicable

Jurisdiction-aware

Ownership-aware

Accounting-integrated

Exactly calculated

Historically traceable

Real-time

Concurrent

Distributed-ready

Offline-capable

Resilient

Recoverable

Secure

Privacy-preserving

Configurable

Scalable

Auditable

Extensible

Ledger-integrated

Database-neutral

Interoperable

Independently verifiable

Backward-compatible

Long-term maintainable

### 62\. Final repository assessment

| Item                                 | Status                               |
| ------------------------------------ | ------------------------------------ |
| Existing equity crate                | Verified present                     |
| Existing package and dependencies    | Verified                             |
| Existing source inventory            | Verified                             |
| Existing public exports              | Inspected                            |
| Legacy behavioural weaknesses        | Identified from source documentation |
| Expanded ownership architecture      | Specified                            |
| Expanded capital architecture        | Specified                            |
| Corporate actions                    | Specified                            |
| Concurrency and resilience           | Specified                            |
| Distributed and offline requirements | Specified                            |
| Non-duplication boundaries           | Proposed and partially reconciled    |
| Complete per-file contracts          | Still required                       |
| Full dependency inspection           | Still required                       |
| Implementation                       | Not performed                        |
| Compilation and testing              | Not performed                        |
| D4 readiness                         | Not yet certified                    |

Final architectural direction: Vimbai Equity shall become the authoritative domain for issuer-side ownership, capital structure, ownership instruments, equity movements and corporate actions, while relying on the existing ledger, accounting, calculation, taxation, security, runtime and storage components for their respective responsibilities.



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 091 implementation handoff reconciliation.** Owner contribution and owner draw require explicitly qualified entity, owner and policy; no default mapping. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 042 reconciliation.** Added 7 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Equity holdings and capital lifecycle evidence are not posted accounting. Preserve share rules, exact units, effective/recorded dates and history. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.


# Ownership

This file owns company equity event, reserve and distribution evidence.

# Does not own

This file does not own independent authority for funding, stock, payment, or publishing.

# Invariants

Revision 53 source observation at 2187ba166dcc (blob 1bc0471525db9731606fab1e7fc1ff05176fa33b): Equity contains compiled share, reserve and distribution services.

Proposed protected behavior: An approved share movement is not funds receipt, ledger posting or Book access; keep separate effect proof.

Revision 34 source observation at 2187ba166dcc (blob 1bc0471525db9731606fab1e7fc1ff05176fa33b): The pinned Equity crate stores issue, dividend and redemption records, sometimes with embedded journal proposals; these records are not independent ledger commitments.
Proposed protected behavior: Define immutable share/class events and scoped approvals. Separate legal title (Ownership), numerical register state (Equity), cash observation (Payments), treatment (Accounting), and durable posting (Ledger Services). No securities order or fund movement is performed. Qualified distribution composes frozen rights, a valid approval and exact payable basis; settlement needs independent evidence.

Observed pinned source `rust/crates/domains/equity/src/share_classes.rs:75` (`pub fn list_classes<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {`): The Equity module exposes a scoped list of share-class records separately from its other operations.

Reconciliation rule: Preserve class identity and edition alongside display name in administrative share register snapshots; a listed class is not evidence of issuance or settlement.

# Integration

```text
approved governance and register evidence
   ↓
scoped equity and ownership authority
   ↓
authorized governance and financial consumers
```

# Scalability

No semantic limit is imposed on eligible obligations, work packages or exact amounts. Bound work using explicit scope budgets.

# Determinism

Freeze source versions and deterministic evidence ordering before any effect.

# Resource safety

Use Safe Rust and bounded native concurrency. Restore projections without deleting durable owner evidence.

# Errors

Distinguish invalid, stale, incomplete, conflicting and unknown outcomes.

# Serialization

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Persist charter/class version, exact counts and currency amounts, legal and cutoff evidence references, and independent committed outcome IDs.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic classes C1 and C2 with equal display labels and different IDs; preserve both class records and no issuance or settlement receipt in the read-only result.

Proposed acceptance IDs GCX01, GCX02, GCX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs EQ01, EQ02, EQ03, EQ04, EQ05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

## Revision 34: qualify an equity event without inventing money movement

1. Resolve the legal entity, Book, approved class version, exact permitted
   quantity, holder scope and governing decision. Authentication and Book
   membership do not establish shareholder rights; a holder locator does not
   grant Book access. Freeze actionable authority and the register revision.
2. For issuance, acceptance or redemption, check available class/entitlement
   capacity and current register revision in the same durable owner commit.
   Store the immutable outcome with original identity and compare payload on
   replay. A partial compatibility row or missing aggregate must be
   corroborated before rebuilding projections. Never generate another
   issuance merely to repair a summary.
3. For a distribution, freeze the approved record-date holder cut and
   eligibility without looking at later transfers. Calculate exact
   per-holder liability using approved class terms, currency and allocation
   rules; reconcile detail and total under declared deterministic rounding.
   Approval, recognized payable and independent cash observation remain
   separate. Explicitly block unresolved entitlement; never presume
   availability from retained earnings alone.
4. Record external settlement against scoped holder liability only after
   observing eligible certified evidence. Compare exact remaining liability
   and unapplied cash capacity atomically. No money movement is requested.
   A draft or embedded journal never proves posting. Ledger Services
   verifies the Accounting receipt; if cash was already recorded,
   application does not record it twice.
5. Preserve original editions and close-period fences. A correction needs
   a distinct specifically authorized effect and cannot rewrite ownership,
   issue history or an approved financial statement. Protect participant
   information in projections and recheck audience before publishing.
   Sole Trader contributions and drawings are not Company share events.


### Revision 82: Instrument boundaries and independent conversion evidence

**Status:** planned addition to the legacy Equity implementation; CE82 cases NotRun.

- Preserve legacy debenture and share class routes and evidence. A generated journal or row labeled paid is not independently verified settlement or posted financial evidence. Classification follows applicable authoritative terms and Accounting; ordinary debenture debt does not become equity by directory placement. Qualified fair/contractual amounts require exact scope and basis.
- Compound instruments require a uniquely linked liability component, equity component and stated classification/measurement version. On conversion pin approved terms, exact original units and currency, original operation and scope. Wait for specifically linked authorized extinguishment, Equity issue, Ownership movement and ledger evidence. Pending or unknown outcomes cannot increase outstanding units or report discharge; preserve reconciliation and resolve by original IDs.
- Warrant offers are modeled or entitled positions, distinct from exercise and issued units. Separate voting and economic denominators and label fully diluted views as scenarios. Prior record-date views don't change with a new estimate or ownership movement. Introduce typed readers and evidence classification first; require qualified owner and retry tests for activation.

## Rev171: Equity file-level implementation readiness

The pinned map contains 676 Rust paths. This overlay adds 616 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](EQUITY-ACCEPTANCE-171.md) documents the qualified boundary; new acceptance is NotRun. No mapped paths remain uncovered in this area. No source or workflow changed.

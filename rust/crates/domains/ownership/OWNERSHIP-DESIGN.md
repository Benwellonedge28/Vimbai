**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Ownership Infrastructure

### OWNERSHIP-DESIGN.md

Comprehensive architectural and engineering specification for `rust/crates/domains/ownership/`

The proposed `vimbai_ownership` crate shall become Vimbai's authoritative domain for representing, managing, verifying and historically reconstructing ownership interests, ownership relationships, beneficial ownership, economic rights, ownership transfers, joint ownership and ownership structures.

It shall support individuals, households, communities, partnerships, companies, cooperatives, trusts, foundations, financial institutions, governments and international organisations.

It must operate independently of any particular jurisdiction, organisational structure, currency, accounting framework or deployment environment.

The crate shall remain offline-first, sovereign, secure, deterministic, extensible, independently verifiable, resource-aware and implemented using Safe Rust.

Ownership determines who owns what, in what capacity, to what extent, under which rights and restrictions, and from which effective date.

It must not become another Assets, Equity, Contracts, Actuarial, Accounting, Identity, Security or Ledger Core implementation.

### 1\. Repository verification

I inspected the actual Vimbai repository through the Mukandara Repository Manager, including a complete directory enumeration of `rust/crates/`.

| Property                | Verified information                     |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Pinned commit           | 9f270a062f5cb3bed5502d3f562698b96004068e |
| Proposed directory      | rust/crates/domains/ownership/           |
| Proposed package        | vimbai_ownership                         |
| Architecture layer      | Domain                                   |
| Target design readiness | D4                                       |
| Language                | Safe Rust                                |
| Design document         | OWNERSHIP-DESIGN.md                      |

Not currently present

`domains/ownership/`

The complete crate inventory did not contain a dedicated Ownership crate. However, Vimbai already contains substantial ownership-related functionality, particularly within Equity and the equity/payroll calculation modules.

Consequently, this design must establish a new ownership boundary while preserving and consolidating appropriate existing functionality rather than duplicating it.

[View the inspected repository snapshot](https://github.com/Benwellonedge28/Vimbai/tree/9f270a062f5cb3bed5502d3f562698b96004068e/rust/crates)

### 1.1 Existing ownership-related implementations

The following files were identified in the actual repository.

| Existing path relative to rust/crates/                   | Responsibility                                |
| -------------------------------------------------------- | --------------------------------------------- |
| domains/equity/src/shares.rs                             | Ordinary and preference shares                |
| domains/equity/src/share_classes.rs                      | Authorised share classes and issuance         |
| domains/equity/src/share_events.rs                       | Bonus issues and rights issues                |
| domains/equity/src/issued_share_capital.rs               | Issued capital and shareholder register       |
| domains/equity/src/share_redemption.rs                   | Share redemption                              |
| domains/equity/src/capital_reconstruction.rs             | Capital restructuring                         |
| domains/equity/src/equity_changes.rs                     | Changes in equity                             |
| domains/equity/src/initial_investment.rs                 | Initial capital investment                    |
| calculations/equity_payroll/src/share_registry.rs        | Share registry calculations                   |
| calculations/equity_payroll/src/partnership.rs           | Partnership interests and buyouts             |
| calculations/equity_payroll/src/partnership_changes.rs   | Admission, retirement and death of partners   |
| calculations/equity_payroll/src/partnership_closure.rs   | Partnership dissolution                       |
| calculations/group_accounting/src/consolidation.rs       | Group consolidation and ownership percentages |
| calculations/group_accounting/src/consolidation_views.rs | Consolidation views                           |
| calculations/capital_valuation/src/merger.rs             | Merger calculations                           |
| calculations/capital_valuation/src/corporate_events.rs   | Corporate events                              |
| calculations/tax/src/capital_gains.rs                    | Capital gains taxation                        |

The repository also contains the following relevant foundation designs:

```text
common/
├── actuarial/
│   └── ACTUARIAL-DESIGN.md
├── contracts/
│   └── CONTRACTS-DESIGN.md
└── financial_instruments/
    └── FINANCIAL-INSTRUMENTS.md
```

These foundation directories contain design documents rather than implemented Rust packages in the inspected snapshot.

### 1.2 Verified architectural weaknesses

Selected source inspection identified the following issues.

| Verified finding                                                                            | Required improvement                               |
| ------------------------------------------------------------------------------------------- | -------------------------------------------------- |
| Share classes do not carry company identity                                                 | Explicit issuer and organisation scoping           |
| Voting rights use a fixed vocabulary                                                        | Extensible rights definitions                      |
| Share registry calculations use f64 monetary values                                         | Exact monetary arithmetic                          |
| Partnership calculations use f64 ownership percentages                                      | Exact rational or decimal ownership interests      |
| Issued capital documentation identifies a hardcoded one-unit nominal value                  | Configurable nominal value and no-par-value shares |
| Ordinary and preference share implementation documents excessive redemption being permitted | Enforce available ownership quantities             |
| Rights issues document excessive acceptance being permitted                                 | Enforce entitlement conservation                   |
| Rights issue renunciation counts one unit instead of shares renounced                       | Correct quantity-based entitlement accounting      |
| Unrecognised reserve names fall back to retained earnings                                   | Explicit policy resolution and validation          |
| Partnership changes contain hardcoded account codes                                         | Delegate account mapping to Accounting             |
| Consolidation receives ownership percentages as caller inputs                               | Supply verified ownership and control evidence     |

These are findings from inspected source portions and their documented behaviour. A complete source and consumer audit remains necessary.

### 2\. Purpose of Ownership

Ownership must answer the following fundamental questions:

* Who legally owns a resource?

* Who beneficially owns it?

* Who ultimately controls an organisation?

* What percentage or quantity does each owner possess?

* What voting, economic, distribution and liquidation rights exist?

* Is ownership direct, indirect, joint, conditional or restricted?

* Who previously owned the resource?

* How was ownership acquired?

* Can ownership legally be transferred?

* What happens when an owner dies, retires or becomes incapacitated?

* Which ownership interests are pledged, disputed or encumbered?

* What ownership structure existed at any historical moment?

Ownership shall maintain authoritative ownership-domain records while leaving authoritative financial recording to Ledger Core.

### 3\. Fundamental architectural distinction

Ownership and Equity are related but fundamentally different.

| Ownership              | Equity                                       |
| ---------------------- | -------------------------------------------- |
| Who owns the company   | Financial residual interest in the company   |
| Number of shares held  | Recognised share capital                     |
| Ownership percentage   | Carrying amount of equity                    |
| Beneficial ownership   | Retained earnings and reserves               |
| Voting rights          | Statement of changes in equity               |
| Share transfers        | Financial effects of applicable transactions |
| Ownership restrictions | Capital maintenance accounting               |
| Ownership history      | Historical equity movements                  |

A company may have equity of $10 million while its ownership is divided between three shareholders. Ownership manages those shareholders' interests. Equity manages the company's financial equity.

### 4\. Domain ownership boundaries

| Component             | Authoritative responsibility                                      |
| --------------------- | ----------------------------------------------------------------- |
| Ownership             | Ownership interests, holdings, rights and ownership relationships |
| Equity                | Share capital, reserves, retained earnings and equity movements   |
| Assets                | Asset lifecycle and measurement                                   |
| Liabilities           | Obligations and liability measurement                             |
| Contracts             | Agreements and contractual terms                                  |
| Financial Instruments | Instrument definitions and characteristics                        |
| Actuarial             | Mortality, longevity and actuarial mathematics                    |
| Statistics            | General statistical methods                                       |
| Valuation             | Valuation methodologies and calculations                          |
| Identity              | Identification of persons and entities                            |
| Organisation          | Organisational identity and structure                             |
| Security              | Authentication and authorisation                                  |
| RBAC and ABAC         | Roles, permissions and access policies                            |
| Accounting            | Financial recognition and accounting principles                   |
| Ledger Core           | Authoritative financial recording                                 |
| Tax                   | Taxation and capital gains calculations                           |
| Economic Events       | Canonical economic event definitions                              |
| Database              | Durable persistence and transactions                              |
| Synchronisation       | Replication and distributed coordination                          |

### 4.1 Ownership must not duplicate

Ownership must not implement its own general ledger, monetary representation, asset register, accounting standards engine, actuarial engine, company registration system, identity provider, taxation engine, payment network, cryptographic library or distributed consensus mechanism.

It must also not assume that owning a company automatically grants access to its Vimbai Books. Financial ownership and system authorisation are separate concepts.

### 5\. Universal ownership coverage

| Ownership category    | Examples                                            |
| --------------------- | --------------------------------------------------- |
| Individual            | Personal property and investments                   |
| Household             | Jointly owned household resources                   |
| Community             | Community-owned property                            |
| Sole proprietorship   | Owner's business interests                          |
| Partnership           | Partner interests and profit-sharing rights         |
| Corporate             | Shares and corporate ownership                      |
| Cooperative           | Member ownership interests                          |
| Trust                 | Legal and beneficial interests                      |
| Foundation            | Endowed property and applicable governance rights   |
| Public sector         | State and municipal ownership                       |
| Institutional         | Pension funds and investment institutions           |
| Collective            | Pooled and collective ownership                     |
| Fractional            | Divided property or instrument interests            |
| Intellectual property | Copyright, patent and trademark interests           |
| Digital property      | Applicable digital ownership interests              |
| Natural resources     | Resource ownership and concession-related interests |
| Cross-border          | Ownership across multiple jurisdictions             |
| Nominee               | Registered holdings on behalf of others             |
| Custodial             | Assets held through custodians                      |
| Employee ownership    | Employee share ownership arrangements               |
| Conditional           | Interests dependent on specified conditions         |

Not every organisation has shareholders or private owners. Foundations, trusts, public institutions and non-profit organisations must be represented according to their actual legal structures rather than forced into a corporate shareholding model.

### 6\. Comprehensive proposed directory structure

```text
rust/crates/domains/ownership/
├── Cargo.toml
├── README.md
├── OWNERSHIP-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── identifiers.rs
│   │   ├── ownership_interest.rs
│   │   ├── ownership_subject.rs
│   │   ├── ownership_object.rs
│   │   ├── ownership_scope.rs
│   │   ├── ownership_quantity.rs
│   │   ├── ownership_fraction.rs
│   │   ├── ownership_capacity.rs
│   │   ├── ownership_state.rs
│   │   ├── invariants.rs
│   │   └── errors.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── taxonomy.rs
│   │   ├── legal_ownership.rs
│   │   ├── beneficial_ownership.rs
│   │   ├── economic_ownership.rs
│   │   ├── direct_ownership.rs
│   │   ├── indirect_ownership.rs
│   │   ├── joint_ownership.rs
│   │   ├── conditional_ownership.rs
│   │   ├── restricted_ownership.rs
│   │   ├── fiduciary_ownership.rs
│   │   └── custom_categories.rs
│   │
│   ├── subjects/
│   │   ├── mod.rs
│   │   ├── person_reference.rs
│   │   ├── household_reference.rs
│   │   ├── organisation_reference.rs
│   │   ├── trust_reference.rs
│   │   ├── foundation_reference.rs
│   │   ├── government_reference.rs
│   │   ├── nominee_reference.rs
│   │   ├── custodian_reference.rs
│   │   ├── estate_reference.rs
│   │   └── subject_validation.rs
│   │
│   ├── objects/
│   │   ├── mod.rs
│   │   ├── asset_reference.rs
│   │   ├── enterprise_reference.rs
│   │   ├── instrument_reference.rs
│   │   ├── property_reference.rs
│   │   ├── intellectual_property_reference.rs
│   │   ├── digital_property_reference.rs
│   │   ├── natural_resource_reference.rs
│   │   └── object_validation.rs
│   │
│   ├── register/
│   │   ├── mod.rs
│   │   ├── ownership_register.rs
│   │   ├── registration.rs
│   │   ├── registration_evidence.rs
│   │   ├── ownership_certificate.rs
│   │   ├── external_registry_reference.rs
│   │   ├── duplicate_detection.rs
│   │   ├── amendments.rs
│   │   ├── historical_register.rs
│   │   └── bulk_registration.rs
│   │
│   ├── interests/
│   │   ├── mod.rs
│   │   ├── interest_definition.rs
│   │   ├── interest_class.rs
│   │   ├── interest_quantity.rs
│   │   ├── fractional_interest.rs
│   │   ├── percentage_interest.rs
│   │   ├── undivided_interest.rs
│   │   ├── residual_interest.rs
│   │   ├── contingent_interest.rs
│   │   ├── interest_priority.rs
│   │   ├── interest_conversion.rs
│   │   └── interest_conservation.rs
│   │
│   ├── rights/
│   │   ├── mod.rs
│   │   ├── rights_definition.rs
│   │   ├── rights_bundle.rs
│   │   ├── rights_assignment.rs
│   │   ├── rights_priority.rs
│   │   ├── rights_expiry.rs
│   │   ├── rights_restriction.rs
│   │   │
│   │   ├── economic/
│   │   │   ├── mod.rs
│   │   │   ├── income_rights.rs
│   │   │   ├── dividend_rights.rs
│   │   │   ├── profit_sharing.rs
│   │   │   ├── distribution_rights.rs
│   │   │   ├── capital_return_rights.rs
│   │   │   └── liquidation_rights.rs
│   │   │
│   │   ├── governance/
│   │   │   ├── mod.rs
│   │   │   ├── voting_rights.rs
│   │   │   ├── weighted_voting.rs
│   │   │   ├── veto_rights.rs
│   │   │   ├── appointment_rights.rs
│   │   │   ├── removal_rights.rs
│   │   │   ├── reserved_matters.rs
│   │   │   └── consent_rights.rs
│   │   │
│   │   ├── property/
│   │   │   ├── mod.rs
│   │   │   ├── possession_rights.rs
│   │   │   ├── usage_rights.rs
│   │   │   ├── enjoyment_rights.rs
│   │   │   ├── disposal_rights.rs
│   │   │   └── exclusion_rights.rs
│   │   │
│   │   └── protective/
│   │       ├── mod.rs
│   │       ├── preemption_rights.rs
│   │       ├── first_refusal.rs
│   │       ├── tag_along.rs
│   │       ├── drag_along.rs
│   │       ├── anti_dilution.rs
│   │       └── minority_protection.rs
│   │
│   ├── holdings/
│   │   ├── mod.rs
│   │   ├── holding_record.rs
│   │   ├── registered_holding.rs
│   │   ├── beneficial_holding.rs
│   │   ├── available_quantity.rs
│   │   ├── restricted_quantity.rs
│   │   ├── pledged_quantity.rs
│   │   ├── holding_lots.rs
│   │   ├── holding_movements.rs
│   │   └── holding_reconciliation.rs
│   │
│   ├── corporate/
│   │   ├── mod.rs
│   │   ├── issuer_reference.rs
│   │   ├── shareholder.rs
│   │   ├── shareholder_register.rs
│   │   ├── capitalization_table.rs
│   │   ├── issued_interests.rs
│   │   ├── outstanding_interests.rs
│   │   ├── treasury_holdings.rs
│   │   │
│   │   ├── share_classes/
│   │   │   ├── mod.rs
│   │   │   ├── class_reference.rs
│   │   │   ├── ordinary.rs
│   │   │   ├── preference.rs
│   │   │   ├── non_voting.rs
│   │   │   ├── multiple_voting.rs
│   │   │   ├── redeemable.rs
│   │   │   ├── convertible.rs
│   │   │   └── custom_class.rs
│   │   │
│   │   ├── issuance/
│   │   │   ├── mod.rs
│   │   │   ├── authorization_reference.rs
│   │   │   ├── subscription.rs
│   │   │   ├── allotment.rs
│   │   │   ├── allocation.rs
│   │   │   ├── paid_up_status.rs
│   │   │   ├── unpaid_subscription.rs
│   │   │   └── issuance_confirmation.rs
│   │   │
│   │   ├── corporate_actions/
│   │   │   ├── mod.rs
│   │   │   ├── share_split.rs
│   │   │   ├── reverse_split.rs
│   │   │   ├── bonus_issue.rs
│   │   │   ├── rights_issue.rs
│   │   │   ├── entitlement.rs
│   │   │   ├── acceptance.rs
│   │   │   ├── renunciation.rs
│   │   │   ├── buyback.rs
│   │   │   ├── redemption.rs
│   │   │   ├── cancellation.rs
│   │   │   ├── conversion.rs
│   │   │   └── dilution.rs
│   │   │
│   │   └── restructuring/
│   │       ├── mod.rs
│   │       ├── merger.rs
│   │       ├── acquisition.rs
│   │       ├── demerger.rs
│   │       ├── spin_off.rs
│   │       ├── share_exchange.rs
│   │       ├── capital_reorganization.rs
│   │       └── ownership_reorganization.rs
│   │
│   ├── partnerships/
│   │   ├── mod.rs
│   │   ├── partner_interest.rs
│   │   ├── general_partner.rs
│   │   ├── limited_partner.rs
│   │   ├── capital_interest.rs
│   │   ├── profit_sharing_interest.rs
│   │   ├── loss_sharing_interest.rs
│   │   ├── partner_admission.rs
│   │   ├── partner_retirement.rs
│   │   ├── partner_death.rs
│   │   ├── interest_buyout.rs
│   │   ├── ratio_changes.rs
│   │   └── dissolution.rs
│   │
│   ├── personal/
│   │   ├── mod.rs
│   │   ├── individual_ownership.rs
│   │   ├── personal_property.rs
│   │   ├── sole_proprietor_interest.rs
│   │   └── personal_interest_history.rs
│   │
│   ├── households/
│   │   ├── mod.rs
│   │   ├── household_interest.rs
│   │   ├── joint_property.rs
│   │   ├── separate_property.rs
│   │   ├── matrimonial_interest.rs
│   │   ├── contribution_reference.rs
│   │   └── ownership_separation.rs
│   │
│   ├── collective/
│   │   ├── mod.rs
│   │   ├── community_ownership.rs
│   │   ├── cooperative_ownership.rs
│   │   ├── member_interest.rs
│   │   ├── collective_property.rs
│   │   ├── common_property.rs
│   │   ├── membership_changes.rs
│   │   └── collective_distribution.rs
│   │
│   ├── trusts/
│   │   ├── mod.rs
│   │   ├── trust_reference.rs
│   │   ├── trust_property_interest.rs
│   │   ├── settlor_reference.rs
│   │   ├── trustee_capacity.rs
│   │   ├── beneficiary_interest.rs
│   │   ├── vested_interest.rs
│   │   ├── contingent_beneficiary.rs
│   │   ├── discretionary_interest.rs
│   │   ├── life_interest.rs
│   │   ├── remainder_interest.rs
│   │   └── trust_interest_distribution.rs
│   │
│   ├── foundations/
│   │   ├── mod.rs
│   │   ├── foundation_reference.rs
│   │   ├── endowed_property.rs
│   │   ├── foundation_owned_entities.rs
│   │   ├── restricted_endowment.rs
│   │   ├── asset_lock_reference.rs
│   │   ├── founder_reserved_rights.rs
│   │   ├── beneficiary_reference.rs
│   │   └── stewardship_capacity.rs
│   │
│   ├── public_sector/
│   │   ├── mod.rs
│   │   ├── state_ownership.rs
│   │   ├── municipal_ownership.rs
│   │   ├── public_enterprise_interest.rs
│   │   ├── sovereign_fund_interest.rs
│   │   ├── public_property_interest.rs
│   │   ├── statutory_ownership.rs
│   │   ├── nationalization_event.rs
│   │   └── privatization_event.rs
│   │
│   ├── beneficial_ownership/
│   │   ├── mod.rs
│   │   ├── beneficial_owner.rs
│   │   ├── ultimate_beneficial_owner.rs
│   │   ├── direct_interest.rs
│   │   ├── indirect_interest.rs
│   │   ├── nominee_relationship.rs
│   │   ├── fiduciary_relationship.rs
│   │   ├── ownership_chain.rs
│   │   ├── ownership_aggregation.rs
│   │   ├── threshold_policy.rs
│   │   ├── unknown_owner.rs
│   │   ├── verification_status.rs
│   │   └── disclosure_inputs.rs
│   │
│   ├── ownership_graph/
│   │   ├── mod.rs
│   │   ├── graph_contract.rs
│   │   ├── ownership_node.rs
│   │   ├── ownership_edge.rs
│   │   ├── graph_validation.rs
│   │   ├── traversal.rs
│   │   ├── direct_paths.rs
│   │   ├── indirect_paths.rs
│   │   ├── multiple_paths.rs
│   │   ├── circular_ownership.rs
│   │   ├── cross_holdings.rs
│   │   ├── effective_interest.rs
│   │   ├── graph_snapshot.rs
│   │   ├── historical_graph.rs
│   │   └── incremental_projection.rs
│   │
│   ├── control/
│   │   ├── mod.rs
│   │   ├── control_evidence.rs
│   │   ├── voting_control.rs
│   │   ├── contractual_control.rs
│   │   ├── indirect_control.rs
│   │   ├── joint_control_evidence.rs
│   │   ├── substantive_rights.rs
│   │   ├── protective_rights.rs
│   │   ├── significant_influence_inputs.rs
│   │   ├── variable_returns_inputs.rs
│   │   ├── control_change.rs
│   │   └── control_history.rs
│   │
│   ├── groups/
│   │   ├── mod.rs
│   │   ├── parent_relationship.rs
│   │   ├── subsidiary_relationship.rs
│   │   ├── associate_relationship.rs
│   │   ├── joint_arrangement_reference.rs
│   │   ├── non_controlling_interest_inputs.rs
│   │   ├── group_ownership_structure.rs
│   │   ├── group_structure_changes.rs
│   │   └── consolidation_inputs.rs
│   │
│   ├── acquisition/
│   │   ├── mod.rs
│   │   ├── purchase.rs
│   │   ├── subscription.rs
│   │   ├── contribution.rs
│   │   ├── gift.rs
│   │   ├── inheritance.rs
│   │   ├── exchange.rs
│   │   ├── statutory_acquisition.rs
│   │   └── acquisition_evidence.rs
│   │
│   ├── transfers/
│   │   ├── mod.rs
│   │   ├── transfer_request.rs
│   │   ├── transfer_terms.rs
│   │   ├── transfer_validation.rs
│   │   ├── transferor.rs
│   │   ├── transferee.rs
│   │   ├── partial_transfer.rs
│   │   ├── full_transfer.rs
│   │   ├── beneficial_transfer.rs
│   │   ├── legal_title_transfer.rs
│   │   ├── transfer_restrictions.rs
│   │   ├── consent_reference.rs
│   │   ├── consideration_reference.rs
│   │   ├── transfer_confirmation.rs
│   │   ├── transfer_cancellation.rs
│   │   └── transfer_history.rs
│   │
│   ├── succession/
│   │   ├── mod.rs
│   │   ├── succession_event.rs
│   │   ├── estate_reference.rs
│   │   ├── inheritance_entitlement.rs
│   │   ├── testamentary_reference.rs
│   │   ├── intestate_reference.rs
│   │   ├── beneficiary_transition.rs
│   │   ├── life_interest_termination.rs
│   │   ├── remainder_activation.rs
│   │   ├── survivorship.rs
│   │   ├── succession_restrictions.rs
│   │   └── succession_confirmation.rs
│   │
│   ├── conditional_interests/
│   │   ├── mod.rs
│   │   ├── vesting_conditions.rs
│   │   ├── vesting_schedule.rs
│   │   ├── employee_interests.rs
│   │   ├── option_reference.rs
│   │   ├── warrant_reference.rs
│   │   ├── exercise_event.rs
│   │   ├── forfeiture.rs
│   │   ├── expiry.rs
│   │   └── condition_confirmation.rs
│   │
│   ├── restrictions/
│   │   ├── mod.rs
│   │   ├── restriction_definition.rs
│   │   ├── transfer_lock.rs
│   │   ├── holding_period.rs
│   │   ├── ownership_ceiling.rs
│   │   ├── foreign_ownership_policy.rs
│   │   ├── statutory_restriction.rs
│   │   ├── constitutional_restriction.rs
│   │   ├── asset_lock.rs
│   │   ├── approval_requirements.rs
│   │   ├── restriction_release.rs
│   │   └── restriction_history.rs
│   │
│   ├── encumbrances/
│   │   ├── mod.rs
│   │   ├── encumbrance_reference.rs
│   │   ├── pledge.rs
│   │   ├── lien.rs
│   │   ├── mortgage_reference.rs
│   │   ├── security_interest_reference.rs
│   │   ├── collateral_reference.rs
│   │   ├── priority_reference.rs
│   │   ├── enforcement_event.rs
│   │   └── release.rs
│   │
│   ├── custody/
│   │   ├── mod.rs
│   │   ├── custody_reference.rs
│   │   ├── nominee_holding.rs
│   │   ├── segregated_holding.rs
│   │   ├── pooled_holding.rs
│   │   ├── beneficial_allocation.rs
│   │   ├── custody_transfer.rs
│   │   └── custody_reconciliation.rs
│   │
│   ├── entitlements/
│   │   ├── mod.rs
│   │   ├── entitlement_definition.rs
│   │   ├── record_date.rs
│   │   ├── eligible_holders.rs
│   │   ├── dividend_entitlement.rs
│   │   ├── distribution_entitlement.rs
│   │   ├── voting_entitlement.rs
│   │   ├── liquidation_entitlement.rs
│   │   ├── rights_issue_entitlement.rs
│   │   ├── entitlement_allocation.rs
│   │   └── entitlement_reconciliation.rs
│   │
│   ├── valuation_inputs/
│   │   ├── mod.rs
│   │   ├── interest_valuation_reference.rs
│   │   ├── underlying_asset_reference.rs
│   │   ├── economic_rights_inputs.rs
│   │   ├── restriction_inputs.rs
│   │   ├── life_interest_inputs.rs
│   │   ├── actuarial_result_reference.rs
│   │   └── valuation_evidence.rs
│   │
│   ├── disputes/
│   │   ├── mod.rs
│   │   ├── competing_claim.rs
│   │   ├── disputed_title.rs
│   │   ├── disputed_quantity.rs
│   │   ├── fraudulent_transfer_claim.rs
│   │   ├── court_order_reference.rs
│   │   ├── restriction_request.rs
│   │   ├── resolution_evidence.rs
│   │   └── dispute_resolution.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── state_machine.rs
│   │   ├── creation.rs
│   │   ├── verification.rs
│   │   ├── activation.rs
│   │   ├── modification.rs
│   │   ├── suspension.rs
│   │   ├── transfer.rs
│   │   ├── cancellation.rs
│   │   ├── extinguishment.rs
│   │   └── historical_retention.rs
│   │
│   ├── policies/
│   │   ├── mod.rs
│   │   ├── policy_reference.rs
│   │   ├── policy_resolution.rs
│   │   ├── jurisdiction_profile.rs
│   │   ├── ownership_policy.rs
│   │   ├── transfer_policy.rs
│   │   ├── disclosure_policy.rs
│   │   ├── succession_policy.rs
│   │   ├── governance_policy_reference.rs
│   │   └── policy_version.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── ownership_event.rs
│   │   ├── acquisition_event.rs
│   │   ├── issuance_event.rs
│   │   ├── transfer_event.rs
│   │   ├── rights_change_event.rs
│   │   ├── control_change_event.rs
│   │   ├── succession_event.rs
│   │   ├── restriction_event.rs
│   │   └── cancellation_event.rs
│   │
│   ├── financial_effects/
│   │   ├── mod.rs
│   │   ├── effect_proposal.rs
│   │   ├── issuance_effect.rs
│   │   ├── acquisition_effect.rs
│   │   ├── disposal_effect.rs
│   │   ├── buyback_effect.rs
│   │   ├── redemption_effect.rs
│   │   ├── restructuring_effect.rs
│   │   ├── distribution_effect.rs
│   │   └── posting_reference.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_time.rs
│   │   ├── recorded_time.rs
│   │   ├── as_of_ownership.rs
│   │   ├── historical_reconstruction.rs
│   │   ├── record_date_snapshot.rs
│   │   ├── backdated_events.rs
│   │   ├── future_effective_events.rs
│   │   └── temporal_consistency.rs
│   │
│   ├── continuous_processing/
│   │   ├── mod.rs
│   │   ├── incremental_holdings.rs
│   │   ├── incremental_ownership_graph.rs
│   │   ├── entitlement_refresh.rs
│   │   ├── control_refresh.rs
│   │   ├── processing_watermark.rs
│   │   └── projection_recovery.rs
│   │
│   ├── queries/
│   │   ├── mod.rs
│   │   ├── owner_query.rs
│   │   ├── object_query.rs
│   │   ├── holdings_query.rs
│   │   ├── beneficial_owner_query.rs
│   │   ├── control_query.rs
│   │   ├── ownership_graph_query.rs
│   │   ├── historical_query.rs
│   │   ├── entitlement_query.rs
│   │   ├── restriction_query.rs
│   │   ├── filters.rs
│   │   └── pagination.rs
│   │
│   ├── disclosures/
│   │   ├── mod.rs
│   │   ├── ownership_structure.rs
│   │   ├── beneficial_ownership_inputs.rs
│   │   ├── ownership_concentration.rs
│   │   ├── related_party_inputs.rs
│   │   ├── controlling_interest_inputs.rs
│   │   ├── minority_interest_inputs.rs
│   │   ├── restricted_interest_inputs.rs
│   │   └── ownership_movements.rs
│   │
│   ├── reconciliation/
│   │   ├── mod.rs
│   │   ├── holdings_conservation.rs
│   │   ├── register_reconciliation.rs
│   │   ├── issuance_reconciliation.rs
│   │   ├── entitlement_reconciliation.rs
│   │   ├── custody_reconciliation.rs
│   │   ├── equity_reconciliation.rs
│   │   ├── ledger_reference_reconciliation.rs
│   │   ├── external_registry_reconciliation.rs
│   │   └── discrepancy_resolution.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── ownership_evidence.rs
│   │   ├── title_evidence.rs
│   │   ├── contract_evidence.rs
│   │   ├── transfer_evidence.rs
│   │   ├── beneficial_owner_evidence.rs
│   │   ├── succession_evidence.rs
│   │   ├── approval_evidence.rs
│   │   ├── document_reference.rs
│   │   └── provenance.rs
│   │
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── ownership_repository.rs
│   │   ├── identity_reference_provider.rs
│   │   ├── organisation_reference_provider.rs
│   │   ├── asset_reference_provider.rs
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
│   │   ├── quantity_reservation.rs
│   │   ├── idempotency_context.rs
│   │   ├── conflict_detection.rs
│   │   └── invariant_validation.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── provisional_registration.rs
│   │   ├── pending_transfers.rs
│   │   ├── cached_policy_validation.rs
│   │   ├── stale_evidence_detection.rs
│   │   ├── offline_entitlements.rs
│   │   └── conflict_resolution_rules.rs
│   │
│   ├── migration/
│   │   ├── mod.rs
│   │   ├── legacy_share_registry.rs
│   │   ├── legacy_share_classes.rs
│   │   ├── legacy_share_events.rs
│   │   ├── legacy_partnerships.rs
│   │   ├── legacy_group_ownership.rs
│   │   ├── external_register_import.rs
│   │   ├── historical_import.rs
│   │   ├── fraction_conversion.rs
│   │   ├── duplicate_resolution.rs
│   │   └── migration_validation.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_requests.rs
│   │   ├── legacy_responses.rs
│   │   ├── legacy_exports.rs
│   │   └── deprecation_policy.rs
│   │
│   ├── verification/
│   │   ├── mod.rs
│   │   ├── ownership_verification.rs
│   │   ├── graph_verification.rs
│   │   ├── transfer_verification.rs
│   │   ├── entitlement_verification.rs
│   │   ├── historical_verification.rs
│   │   └── reproducibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── ownership_diagnostics.rs
│       ├── graph_diagnostics.rs
│       ├── consistency_report.rs
│       └── processing_diagnostics.rs
│
├── tests/
│   ├── foundation/
│   ├── corporate/
│   ├── partnerships/
│   ├── households/
│   ├── collective/
│   ├── trusts/
│   ├── foundations/
│   ├── public_sector/
│   ├── beneficial_ownership/
│   ├── ownership_graph/
│   ├── control/
│   ├── transfers/
│   ├── succession/
│   ├── restrictions/
│   ├── encumbrances/
│   ├── custody/
│   ├── entitlements/
│   ├── actuarial_integration/
│   ├── accounting_conformance/
│   ├── ledger_integration/
│   ├── temporal/
│   ├── concurrency/
│   ├── offline/
│   ├── security/
│   ├── recovery/
│   ├── migration/
│   ├── property_tests/
│   └── regression/
│
├── benches/
│   ├── large_share_register.rs
│   ├── ownership_graph.rs
│   ├── beneficial_ownership.rs
│   ├── bulk_transfers.rs
│   ├── entitlement_allocation.rs
│   ├── historical_queries.rs
│   └── reconciliation.rs
│
└── docs/
    ├── ARCHITECTURE.md
    ├── DOMAIN_BOUNDARIES.md
    ├── OWNERSHIP_MODEL.md
    ├── OWNERSHIP_RIGHTS.md
    ├── OWNERSHIP_PRECISION.md
    ├── OWNERSHIP_GRAPH.md
    ├── CORPORATE_OWNERSHIP.md
    ├── BENEFICIAL_OWNERSHIP.md
    ├── CONTROL_AND_INFLUENCE.md
    ├── PARTNERSHIP_OWNERSHIP.md
    ├── TRUST_OWNERSHIP.md
    ├── FOUNDATION_OWNERSHIP.md
    ├── PUBLIC_OWNERSHIP.md
    ├── SUCCESSION.md
    ├── TRANSFERS.md
    ├── RESTRICTIONS.md
    ├── ENTITLEMENTS.md
    ├── ACTUARIAL_INTEGRATION.md
    ├── ACCOUNTING_INTEGRATION.md
    ├── EQUITY_INTEGRATION.md
    ├── LEDGER_INTEGRATION.md
    ├── CONTINUOUS_PROCESSING.md
    ├── CONCURRENCY.md
    ├── OFFLINE_OPERATION.md
    ├── SECURITY.md
    ├── PRIVACY.md
    ├── MIGRATION.md
    ├── CONFORMANCE.md
    ├── VERIFICATION.md
    ├── PERFORMANCE.md
    ├── IMPLEMENTATION_PLAN.md
    └── READINESS.md
```

This is the proposed target structure, not the existing repository structure. Shared algorithms and overlapping module responsibilities must be reconciled before individual file contracts are frozen.

### 7\. Canonical ownership model

Every ownership interest shall have a stable identity independent of changes to its owner, value or reporting treatment.

| Attribute           | Responsibility                                 |
| ------------------- | ---------------------------------------------- |
| Ownership ID        | Canonical interest identifier                  |
| Subject ID          | Person or entity holding the interest          |
| Object ID           | Resource or entity being owned                 |
| Capacity            | Legal, beneficial, fiduciary or other capacity |
| Interest class      | Applicable ownership classification            |
| Quantity            | Number of ownership units                      |
| Fraction            | Exact proportion where applicable              |
| Economic rights     | Applicable financial entitlements              |
| Governance rights   | Voting and control rights                      |
| Restrictions        | Transfer and ownership restrictions            |
| Encumbrances        | Pledges, liens and related interests           |
| Effective time      | When ownership becomes applicable              |
| Recorded time       | When Vimbai recorded the information           |
| Evidence            | Supporting documents and confirmations         |
| Jurisdiction        | Applicable legal context                       |
| Policy version      | Rules used for validation                      |
| Record version      | Concurrency and consistency control            |
| Verification status | Confirmed, declared, disputed or provisional   |

An ownership interest must not be confused with its current monetary value.

A person can own 100 shares regardless of whether those shares are worth $100 or $1 million.

### 8\. Exact ownership precision

Ownership percentages must not use binary floating-point arithmetic as their authoritative representation.

For example, three individuals may each own exactly one-third of a property.

### Exact fractional ownership

\\frac{1}{3}+\\frac{1}{3}+\\frac{1}{3}=1Display percentages may be rounded, but authoritative ownership interests must remain exact.

The domain must reuse appropriate shared exact numerical primitives.

Requirements include arbitrary-precision quantities where supported, rational ownership fractions, deterministic rounding, exact allocation, conservation of interests and explicit conversion between quantities and percentages.

The six-decimal monetary wire boundary must not be incorrectly imposed on ownership fractions.

### 9\. Ownership rights architecture

Ownership must support independently configurable bundles of rights.

A shareholder may possess economic rights without voting rights. Another shareholder may have enhanced voting rights without enhanced dividend entitlements.

### Economic ownership versus voting control

Shareholder A — economic interest

30%

Shareholder A — voting rights

70%

Economic ownership

30%

70%

Voting rights

70%

30%

Shareholder A

Other holders

Shareholder A holds a voting majority in this illustration. Actual control requires assessment of all relevant rights and circumstances.

Ownership must not assume that economic ownership, voting power, legal title and ultimate control are always identical.

### 10\. Corporate ownership

The corporate ownership subsystem must manage ownership quantities and holder relationships.

It must support authorised interests, issued interests, outstanding interests, treasury holdings, ordinary shares, preference shares, multiple-voting shares, non-voting shares, redeemable interests, convertible interests and jurisdiction-specific ownership classes.

### 10.1 Capitalisation table

### Illustrative company ownership

60%

25%

15%

| Shareholder | Shares    | Ownership |
| ----------- | --------- | --------- |
| Founder     | 600,000   | 60%       |
| Investor    | 250,000   | 25%       |
| Employees   | 150,000   | 15%       |
| Total       | 1,000,000 | 100%      |

Equity retains responsibility for nominal share capital, share premium, capital redemption reserves and other financial equity balances.

Ownership retains responsibility for the identity of holders, quantities held and rights attached to those holdings.

### 11\. Dilution and ownership changes

Issuing additional ownership interests must produce a deterministic dilution assessment.

### Ownership dilution illustration

New shares issued to other holders

250,000

Founder before issuance

### 60%

Founder after issuance

### 48.00%

Before issuance

60.0%

After issuance

48.0%

Total shares after issuance

1,250,000

Founder dilution

12.00 percentage points

Illustration assumes the founder does not subscribe to the new issue.

The production implementation must validate authorised quantities, pre-emption rights, subscription conditions, required approvals and ownership restrictions before confirming an issuance.

### 12\. Beneficial ownership and ownership graphs

Vimbai must support ownership through multiple levels of organisations.

For a simple acyclic ownership chain:

P_{\\text{indirect}}=P_1\\times P_2\\times\\cdots\\times P_n

The production graph must additionally support multiple ownership paths, cross-holdings, circular ownership, nominee arrangements, joint ownership, trust structures and incomplete information.

Circular ownership cannot be calculated through unlimited recursive multiplication. It requires cycle detection and an appropriate, verified mathematical model.

General graph and matrix algorithms should be reused from authoritative shared foundations where available.

### 12.1 Ultimate beneficial ownership

The domain must distinguish registered holders, beneficial owners, ultimate beneficial owners, nominees, custodians, trustees, beneficiaries and controlling persons.

Beneficial ownership thresholds must be configurable by jurisdiction and effective date.

Vimbai must not hardcode a universal 25% threshold or assume that ownership percentage alone establishes beneficial ownership or control.

Unknown ownership must remain unknown rather than being fabricated.

### 13\. Ownership and organisational control

The Ownership domain shall provide evidence for determining control, joint control, significant influence and non-controlling interests.

It must support voting agreements, substantive rights, protective rights, contractual control, appointment rights and other relevant relationships.

Accounting retains responsibility for determining the applicable financial reporting treatment under the relevant framework.

For example, holding 40% of an organisation does not necessarily mean the organisation is merely an associate. Other circumstances may establish control.

### 14\. Trusts and foundations

Trusts and foundations require a fundamentally different ownership model from ordinary companies.

The crate must support life interests, remainder interests, vested interests, discretionary beneficiaries, conditional beneficiaries, fiduciary capacities and restricted distributions.

For foundations, it must support endowed property, foundation-owned subsidiaries, founder-reserved rights, independent trustees, constitutional restrictions and applicable asset locks.

This would accommodate governance structures such as the proposed Mzilikazi Foundation, including permanent asset restrictions and founder-reserved powers, without incorrectly treating the founder or trustees as personal owners of foundation assets.

Legal enforceability must be established through the applicable governing instruments and jurisdiction, not merely through a Vimbai configuration.

### 15\. Integration with Actuarial

The inspected `ACTUARIAL-DESIGN.md` assigns mortality, survival, longevity and life-contingent financial mathematics to the common Actuarial foundation.

Ownership must consume actuarial results without implementing those mathematical models again.

| Actuarial owns                        | Ownership owns                        |
| ------------------------------------- | ------------------------------------- |
| Mortality probabilities               | Life-interest identity                |
| Survival models                       | Beneficiary relationships             |
| Longevity projections                 | Life-interest conditions              |
| Life-contingent valuation mathematics | Ownership valuation references        |
| Pension mathematics                   | Applicable beneficial interests       |
| Demographic projections               | Succession-related ownership evidence |

### 15.1 Life interests and remainder interests

A property may have a life beneficiary entitled to receive income during their lifetime, while another beneficiary receives the property after the life interest terminates.

Ownership records both interests and their conditions.

Actuarial may provide the mathematical valuation of those interests using applicable mortality assumptions and discounting.

Valuation determines the relevant monetary measurement, Accounting determines its treatment, and Ledger Core records applicable financial effects.

Ownership must never use a predicted date of death to automatically transfer legal ownership. Succession requires authoritative evidence of the triggering event and applicable approvals.

### 16\. Succession and inheritance

Ownership must support succession without destroying historical ownership records.

The subsystem shall accommodate testamentary inheritance, intestate inheritance, survivorship arrangements, trust succession, partnership succession, estate administration references and conditional transfers.

The domain must distinguish the death of an owner, the opening of an estate, confirmation of beneficiaries, approval of distribution and final ownership transfer.

An expected inheritance must not automatically become confirmed ownership.

Founder-specific governance rights must also support termination without inheritance when the governing instrument requires it.

### 17\. Ownership restrictions and asset locks

Ownership restrictions must be first-class domain concepts.

| Restriction                   | Purpose                                              |
| ----------------------------- | ---------------------------------------------------- |
| Transfer lock                 | Prevent unauthorised transfers                       |
| Holding period                | Restrict transfer before an applicable date          |
| Ownership ceiling             | Limit permitted holdings                             |
| Pre-emption                   | Give eligible holders priority                       |
| Approval requirement          | Require authorised consent                           |
| Asset lock                    | Restrict disposal of designated property             |
| Constitutional restriction    | Enforce applicable governing terms                   |
| Foreign ownership restriction | Apply jurisdiction-specific conditions               |
| Court restriction             | Preserve restrictions established by legal authority |
| Pledge restriction            | Protect applicable secured interests                 |

Restrictions must reference their authoritative source, effective date, scope, applicable policy and release conditions.

An administrator must not be able to bypass an asset lock merely by changing a database field.

### 18\. Ownership transfers

A transfer must preserve the total ownership quantity unless an independently authorised issuance, cancellation, split or similar event changes that quantity.

If Owner A transfers 200 shares to Owner B, the transaction must not create or destroy shares.

A transfer must also distinguish legal title, beneficial interest and economic entitlement changes.

### 19\. Ownership and Equity integration

| Event                  | Ownership responsibility            | Equity responsibility                   |
| ---------------------- | ----------------------------------- | --------------------------------------- |
| Share issuance         | Create holder interests             | Recognise applicable capital            |
| Share buyback          | Update holdings and treasury status | Account for buyback                     |
| Share redemption       | Extinguish applicable interests     | Recognise redemption effects            |
| Bonus issue            | Allocate new ownership quantities   | Account for capitalisation              |
| Rights issue           | Calculate and preserve entitlements | Recognise applicable proceeds           |
| Share split            | Adjust quantities proportionally    | Apply financial capital treatment       |
| Dividend               | Determine eligible holders          | Account for distributions               |
| Capital reconstruction | Update ownership structure          | Account for capital adjustments         |
| Share transfer         | Change holder relationships         | Recognise effects only where applicable |

A transfer between two existing shareholders does not automatically change the issuing company's equity or require a journal entry in its Books.

### 20\. Integration with Ledger Core

Ownership must produce financial effect proposals and ownership facts rather than independently posting journals.

For example, a company issues 1,000 shares for $5 each with an applicable nominal value of $1.

| Account       | Debit  | Credit |
| ------------- | ------ | ------ |
| Cash          | $5,000 |        |
| Share capital |        | $1,000 |
| Share premium |        | $4,000 |

Ownership records the shareholder's 1,000 shares.

Equity and Accounting determine the applicable financial treatment.

Ledger Core validates and records the authorised journal.

Ownership quantities are not themselves ledger monetary balances.

### 21\. Integration with Assets and Liabilities

Ownership must not duplicate asset records or liability records.

An asset may be jointly owned, pledged as collateral, held in trust or managed by a custodian.

Ownership records the applicable ownership interests and restrictions. Assets manages the underlying asset and its measurement. Liabilities manages the associated obligation.

Legal ownership and accounting recognition may differ. An organisation may recognise a right-of-use asset without legally owning the underlying property.

### 22\. Continuous ownership processing

Users must be able to obtain ownership information at any minute, hour, day, month or year.

| Query                | Required result                                     |
| -------------------- | --------------------------------------------------- |
| Current ownership    | Latest confirmed interests                          |
| Historical ownership | Interests at the requested effective time           |
| Voting rights        | Applicable rights at the specified time             |
| Beneficial ownership | Verified ownership chains                           |
| Dividend record date | Eligible holders at the specified date              |
| Group structure      | Applicable historical relationships                 |
| Pending transfers    | Unconfirmed changes                                 |
| Future ownership     | Clearly labelled conditional or projected interests |

When an ownership transaction is confirmed, relevant holdings, entitlements, ownership graphs and downstream financial effects must be updated without waiting for financial period closure.

Large ownership graphs should use incremental projection updates rather than reconstructing the entire graph after every transaction.

### 23\. Ownership lifecycle

Ownership states must distinguish declared, pending verification, verified, active, restricted, disputed, pending transfer, transferred, cancelled and extinguished interests.

These states must not be implemented as one simplistic enumeration where unrelated conditions exclude one another. An active ownership interest can simultaneously be pledged, restricted and disputed.

The domain should therefore separate lifecycle status, verification status, restriction status and dispute status.

### 24\. Entitlement management

Ownership must determine which holders are entitled to distributions, voting participation, bonus shares, rights issues, liquidation proceeds and other ownership-related benefits.

Entitlements must be calculated from authoritative ownership snapshots, applicable rights, record dates and governing policies.

For rights issues:

Q_{\\text{accepted}}+Q_{\\text{renounced}}+
Q_{\\text{remaining}}=Q_{\\text{entitled}}

This invariant addresses the documented renunciation and excessive acceptance weaknesses in the existing `share_events.rs`.

Ownership must not execute dividend payments or independently recognise dividend liabilities.

### 25\. Global accounting and regulatory support

Ownership provides facts and evidence relevant to the following standards.

| Framework | Relevant ownership information               |
| --------- | -------------------------------------------- |
| IFRS 10   | Control and subsidiary relationships         |
| IFRS 11   | Joint arrangement evidence                   |
| IFRS 12   | Interests in other entities                  |
| IAS 27    | Investments in separate financial statements |
| IAS 28    | Associates and significant influence         |
| IAS 32    | Instrument rights and characteristics        |
| IFRS 2    | Share-based ownership arrangements           |
| IFRS 3    | Acquisition and ownership changes            |
| IFRS 9    | Financial instrument ownership information   |
| IAS 24    | Related-party relationships                  |
| IAS 33    | Outstanding share quantities                 |
| IPSAS 34  | Separate financial statements                |
| IPSAS 35  | Consolidated financial statements            |
| IPSAS 36  | Associates and joint ventures                |
| IPSAS 37  | Joint arrangements                           |
| IPSAS 38  | Interests in other entities                  |

National company laws, property laws, trust laws, inheritance laws, cooperative legislation and beneficial ownership requirements must be accommodated through versioned jurisdiction profiles.

Ownership must not become a universal legal decision engine. Where legal validity cannot be established automatically, it must require appropriate evidence and confirmation.

### 26\. End-to-end security and privacy

Ownership information can be highly sensitive.

The crate must participate in Vimbai's zero-trust architecture, including organisation and Book isolation, RBAC, ABAC, least privilege, separation of duties, approval requirements, historical traceability and authorised disclosure.

Sensitive operations include ownership transfers, beneficial owner amendments, changes to voting rights, restrictions, share issuance, succession and asset-lock releases.

An ownership relationship must never automatically grant system permissions.

Beneficial ownership graphs must not expose information from unrelated organisations without an authorised disclosure basis.

The Security and Identity components remain authoritative for access decisions.

### 27\. Concurrency and atomicity

| Concurrent operations               | Required protection                          |
| ----------------------------------- | -------------------------------------------- |
| Two transfers of the same shares    | Prevent double transfer                      |
| Transfer and pledge                 | Prevent incompatible allocation              |
| Issuance and buyback                | Preserve valid quantities                    |
| Transfer and dividend record date   | Preserve deterministic entitlement snapshots |
| Transfer and ownership restriction  | Validate applicable restrictions             |
| Concurrent rights issue acceptances | Prevent excess subscription                  |
| Succession and ordinary transfer    | Validate authority and ownership state       |
| Concurrent graph changes            | Preserve consistent graph projections        |

Ownership defines domain invariants and conflict semantics.

Database, Ledger Core and application orchestration provide the applicable durable transaction guarantees.

Where operations span independent systems, pending states and recoverable coordination must be explicit. Distributed atomicity must not be assumed.

### 28\. Offline-first ownership

Offline devices must support local ownership queries, authorised registrations, evidence collection, historical queries and preparation of ownership transfers.

Operations requiring global uniqueness, shared ownership quantities or external legal confirmation may need to remain provisional until coordination is possible.

Vimbai must never silently resolve conflicting ownership transfers through last-write-wins behaviour.

### 29\. Ownership intelligence without AI

The Ownership domain shall provide deterministic, explainable information to Vimbai Intelligence.

| Capability                        | Purpose                                     |
| --------------------------------- | ------------------------------------------- |
| Duplicate ownership detection     | Identify repeated registrations             |
| Ownership concentration           | Identify concentrated interests             |
| Circular ownership detection      | Identify ownership cycles                   |
| Beneficial ownership traversal    | Identify indirect ownership                 |
| Dilution assessment               | Explain ownership changes                   |
| Restriction monitoring            | Detect incompatible operations              |
| Entitlement discrepancy detection | Identify allocation errors                  |
| Ownership gap detection           | Identify incomplete ownership records       |
| Unverified ownership detection    | Identify missing evidence                   |
| Control change detection          | Identify material governance changes        |
| Historical comparison             | Explain changes over time                   |
| Cross-register reconciliation     | Identify inconsistent ownership information |

General intelligence, forecasting and cross-domain reasoning must remain outside Ownership.

### 30\. User experience

Ownership should be presented according to the applicable Book and organisational context.

### Ownership

Company Book · Illustrative interface

Outstanding shares

### 1,000,000

Shareholders

### 3

Ownership register

Shareholders and holdings

Ownership structure

Direct and indirect relationships

Rights and entitlements

Voting and economic rights

Ownership transfers

Transfers and confirmations

Restrictions

Pledges, asset locks and conditions

Ownership history

Historical ownership positions

A Personal Book should expose personal property and investment interests rather than overwhelming users with corporate share registers.

Household Books should expose joint and separate ownership. Community Books should expose collective interests. Company Books should expose shareholder registers, corporate actions and ownership structures.

The underlying domain remains universal.

### 31\. Scalability and resource management

Individual

Personal property and investment interests.

Household

Joint property and family ownership.

Community

Collective ownership and member interests.

Enterprise

Shareholders, corporate actions and subsidiaries.

Government

Public enterprises and state-owned property.

Global infrastructure

Federated, cross-border ownership relationships.

The architecture must support streaming queries, incremental graph processing, partition-aware storage, cursor-based pagination, configurable batching, bounded working memory, cancellation, backpressure and resource-aware execution.

There must be no hardcoded business limits on the number of owners, shareholders, ownership classes, subsidiaries, graph levels or supported jurisdictions.

Operational resource limits remain necessary for safety and availability.

Support for billions of ownership relationships is a design objective requiring benchmark and deployment evidence.

### 32\. Resilience and recovery

| Failure                       | Required behaviour                               |
| ----------------------------- | ------------------------------------------------ |
| Application crash             | Recover interrupted ownership operations         |
| Duplicate transfer request    | Return the existing operation outcome            |
| Database failure              | Preserve durable consistency                     |
| Ledger posting failure        | Preserve explicit pending financial status       |
| Graph projection corruption   | Reconstruct from authoritative ownership records |
| Missing ownership evidence    | Return an unverified status                      |
| External registry unavailable | Preserve pending verification                    |
| Offline conflict              | Preserve competing claims                        |
| Partial corporate action      | Resume or reconcile authorised processing        |
| Organisation-specific failure | Isolate the affected organisation                |

The Ownership crate must reuse shared recovery infrastructure rather than create another transaction recovery system.

### 33\. Historical ownership reconstruction

Ownership shall support both effective time and recorded time.

For example, a transfer may legally take effect on 1 January but be recorded in Vimbai on 10 January.

The system must distinguish the reconstructed ownership position on 1 January from what Vimbai actually knew on that date.

Historical records must preserve original ownership quantities, rights, restrictions, governing policies, evidence and subsequent corrections.

Corrections must not destructively erase previous ownership history.

### 34\. Migration from existing implementations

| Existing module                           | Proposed migration                                                                                       |
| ----------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| equity/src/share_classes.rs               | Consolidate ownership-class and quantity management; retain financial capital responsibilities in Equity |
| equity/src/issued_share_capital.rs        | Consolidate shareholder holdings into Ownership                                                          |
| equity/src/shares.rs                      | Separate holder rights and quantities from financial equity calculations                                 |
| equity/src/share_events.rs                | Consolidate ownership entitlements and corporate action quantities                                       |
| equity/src/share_redemption.rs            | Coordinate interest extinguishment with Equity                                                           |
| equity/src/capital_reconstruction.rs      | Separate ownership restructuring from financial reconstruction                                           |
| equity_payroll/src/share_registry.rs      | Consolidate registry logic and replace authoritative floating-point quantities                           |
| equity_payroll/src/partnership.rs         | Consolidate partner interests; preserve appropriate financial calculations elsewhere                     |
| equity_payroll/src/partnership_changes.rs | Separate ownership lifecycle from accounting effects                                                     |
| equity_payroll/src/partnership_closure.rs | Coordinate interest termination and financial dissolution                                                |
| group_accounting/src/consolidation.rs     | Consume verified ownership and control evidence                                                          |
| capital_valuation/src/merger.rs           | Retain valuation calculations; consume ownership facts                                                   |
| tax/src/capital_gains.rs                  | Retain taxation calculations                                                                             |

Existing implementations must not be removed until their callers, storage contracts, API behaviour, tests and replacement functionality have been verified.

There must be one authoritative ownership register rather than competing registers in Equity, Accounting and Ownership.

### 35\. External system migration

Ownership must support migration from company registers, spreadsheets, handwritten shareholder records, property documents, trust instruments, cooperative registers, investment statements and external accounting systems.

Vimbai Multimodal and OCR+ may extract candidate ownership information.

Ownership validates and reconciles that information against supporting evidence.

Extracted information must not automatically establish legal ownership without appropriate verification.

### 36\. Proposed Cargo architecture

```toml
[package]
name = "vimbai_ownership"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Universal ownership interests and relationships"

[dependencies]
vimbai_common = { path = "../../common" }
serde = { workspace = true }
```

The crate shall begin with:

```rust
#![forbid(unsafe_code)]
```

This is a preliminary manifest, not a compiled or verified workspace integration.

Proposed common packages such as Actuarial, Contracts and Financial Instruments must not be added as functioning dependencies until their implementations and contracts exist.

Domain-to-domain integration should remain coordinated through application orchestration.

### 37\. Fundamental ownership invariants

| Invariant                | Requirement                                                |
| ------------------------ | ---------------------------------------------------------- |
| Identity uniqueness      | Canonical ownership identities                             |
| Quantity conservation    | Transfers cannot create or destroy interests               |
| Issuance integrity       | Issuance must respect applicable authorisation             |
| Redemption integrity     | Redemption cannot exceed eligible quantities               |
| Fraction integrity       | Exact ownership fractions                                  |
| Entitlement conservation | Allocations cannot exceed entitlements                     |
| Scope integrity          | No unauthorised cross-organisation mutation                |
| Rights integrity         | Rights must follow applicable definitions                  |
| Restriction integrity    | Transfers must respect applicable restrictions             |
| Historical integrity     | Confirmed history remains traceable                        |
| Evidence integrity       | Verification requires appropriate evidence                 |
| Graph integrity          | Cycles and incomplete relationships are handled explicitly |
| Succession integrity     | Ownership cannot transfer without a valid triggering event |
| Financial integrity      | Ownership changes cannot fabricate financial postings      |
| Authorisation integrity  | Ownership does not automatically confer system access      |
| Concurrency integrity    | The same interest cannot be transferred twice              |

### 38\. Testing and verification

### Ownership acceptance criteria

0/26

Exact ownership fractions

Ownership quantity conservation

Share issuance and redemption

Rights issue entitlement conservation

Corporate ownership dilution

Direct and indirect ownership

Multiple ownership paths

Circular ownership handling

Beneficial ownership verification

Voting and economic rights separation

Trust and foundation interests

Partnership admission and retirement

Succession and inheritance

Life-interest actuarial integration

Transfer restrictions and asset locks

Custodial ownership reconciliation

Historical ownership reconstruction

Equity integration

Ledger Core integration

Concurrent transfer safety

Offline conflict detection

Crash recovery

Cross-organisation security

Legacy migration

Large ownership graph scalability

Accounting framework conformance

Proposed acceptance checklist. No tests have been executed during this design inspection.

Verification must include unit, integration, property-based, differential, regression, concurrency, security, fault-injection, conformance and performance testing.

### 39\. Documentation standards

Every substantive file must have a detailed implementation contract covering purpose, ownership, dependencies, public interfaces, inputs, outputs, invariants, numerical precision, security, concurrency, failure handling, resource requirements, compatibility, testing and freeze criteria.

Every document must distinguish verified repository behaviour from proposed functionality.

Machine-readable contracts should accompany relevant interfaces where required by Vimbai's architecture.

The final design must be reconciled with applicable repository `AGENTS.md` instructions before implementation.

### 40\. Implementation roadmap

| Phase | Required work                                   |
| ----- | ----------------------------------------------- |
| 1     | Complete source inspection                      |
| 2     | Audit existing consumers and storage contracts  |
| 3     | Reconcile applicable repository instructions    |
| 4     | Establish canonical ownership contracts         |
| 5     | Implement exact ownership quantities            |
| 6     | Create the ownership register                   |
| 7     | Consolidate existing shareholder registers      |
| 8     | Implement rights and interest classifications   |
| 9     | Implement corporate ownership actions           |
| 10    | Implement partnership ownership                 |
| 11    | Implement household and collective ownership    |
| 12    | Implement trusts and foundations                |
| 13    | Implement ownership graphs                      |
| 14    | Implement beneficial ownership                  |
| 15    | Implement control evidence                      |
| 16    | Implement transfers and restrictions            |
| 17    | Implement succession                            |
| 18    | Integrate Actuarial and Valuation               |
| 19    | Integrate Equity and Accounting                 |
| 20    | Integrate Ledger Core                           |
| 21    | Implement continuous and historical processing  |
| 22    | Implement offline consistency                   |
| 23    | Complete migration and compatibility            |
| 24    | Verify security and resilience                  |
| 25    | Execute conformance and scalability tests       |
| 26    | Establish D4 readiness                          |
| 27    | Establish production readiness through evidence |

### 41\. Current readiness assessment

Repository crate inventory

Verified

Existing ownership-related files

Identified

Selected source inspection

Performed

Actuarial design introduction

Inspected

Contracts design introduction

Inspected

Financial Instruments design introduction

Inspected

Dedicated Ownership crate

Not present

Complete source audit

Outstanding

Target architecture

Proposed

Per-file implementation contracts

Pending

D4 readiness

Not established

Production implementation

Not performed

### 42\. Final architectural mandate

Vimbai's financial architecture should preserve these distinct responsibilities:

Conceptual domain relationships, not direct Rust dependencies or a mandatory processing sequence.

One authoritative ownership register. Exact ownership interests. Extensible rights. Complete ownership history. Verified beneficial ownership. Continuous processing. One authoritative financial ledger.

The creation of `domains/ownership/` is architecturally justified, particularly because existing ownership functionality is distributed across Equity, partnership calculations and consolidation calculations.

However, it must be established through consolidation rather than duplication.

The actual repository inventory and selected source portions were inspected, including the introductions of the Actuarial, Contracts and Financial Instruments designs. I have not yet completed the full source audit, reviewed every related design document in full, reconciled all repository instructions or verified every proposed file contract.



## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/ownership/OWNERSHIP-DESIGN.md:19](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/ownership/OWNERSHIP-DESIGN.md#L19).

Observed source: Pinned master expressly delegates adjacent owner responsibilities and describes independent Ownership representation.

Required boundary: Preserve independently supplied registered-title, beneficial-interest, custody and Book-role reference types for exact edition; a projected percentage is neither permission nor legal determination and no read operation effects a transfer.

**File-specific proposed acceptance (NotRun):** Two synthetic ownership registry rows cite the same share class/quantity but separate registered-title and beneficial-interest layer descriptors. Reader does not sum layers as additional outstanding units or grant a Book role.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns ownership interests, legal transfer scope and evidence snapshots.

## Does not own

This file does not own independent authority for funding, stock, payment, or publishing.

## Invariants

Revision 53 source observation at 2187ba166dcc (blob 2629777632ca7f8d1e1322320286073e273033fa): Dedicated Ownership directory is design-only at pin.

Proposed protected behavior: Maintain observed equity, legal ownership, control and Book role separately; no access rule from ownership percentage alone.

Revision 34 source observation at 2187ba166dcc (blob 2629777632ca7f8d1e1322320286073e273033fa): The pinned Ownership directory has this design and no Rust implementation; Equity has compatibility share records.
Proposed protected behavior: Track legal and beneficial interests separately from permissions and from accounting equity. An approved transfer binds source and destination holders, exact class and quantity, register revision and effective cut. No archived identity or financial journal grants ownership or Book membership by implication.

## Integration

```text
approved governance and register evidence
   ↓
scoped equity and ownership authority
   ↓
authorized governance and financial consumers
```

## Scalability

No semantic limit is imposed on eligible obligations, work packages or exact amounts. Bound work using explicit scope budgets.

## Determinism

Freeze source versions and deterministic evidence ordering before any effect.

## Resource safety

Use Safe Rust and bounded native concurrency. Restore projections without deleting durable owner evidence.

## Errors

Distinguish invalid, stale, incomplete, conflicting and unknown outcomes.

## Serialization

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Use typed holder/ultimate-interest IDs and immutable ownership version; disclose only approved minimum subject fields.

## Testing

Proposed acceptance IDs GCX01, GCX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs EQ02, EQ06, EQ07, EQ11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---





#### Revision 82: Layered ownership and conserved lot movements

**Status:** planned; CE82 acceptance cases NotRun. Ownership implementation-at-pin is design-only.

1. Require stable subject, object, instrument/class, Book, quantity and layer: registered title, beneficial attribution, custody and access are independent. One nominee holding of 100 with beneficial allocations of 30 and 70 is not 200 actual outstanding units. Economic interests never grant access; check disclosure at export and drill-through. Public or restricted views must preserve historical meanings without leaking private identities.
2. Bind original operation to source and destination lots, authoritative scope, current effective restriction and exact quantity. An 80-unit restriction on 100 units leaves only 20 eligible for movement. Both lot sides and effect receipt commit under expected version gate. Allocate equal exact fractions using declared rounding remainder only at an approved boundary, observing native conservation. Unknown result queries the original operation; changing terms requires different approval.
3. Attest historical date cuts using exact owner/lot relationships, not quantities alone. Stage migration until all evidence and active restrictions are mapped, retaining original aliases and read-only history. Issued, outstanding, legally attributed, economically attributed, voting and potential dilution each use explicit compatible bases. No transfer initiated from a mere proposed or displayed right.

### Rev138: Ownership register, rights and evidence

[Acceptance and implementation gates](OWNERSHIP-ACCEPTANCE-138.md): the remaining 471 mapped Rust targets have colocated contracts. These specifications preserve the existing owner implementations; runtime acceptance is NotRun.

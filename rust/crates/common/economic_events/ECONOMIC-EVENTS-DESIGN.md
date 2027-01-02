**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Economic Events Infrastructure

### ECONOMIC-EVENTS-DESIGN.md

Comprehensive architectural and engineering specification for `common/economic_events/`

The `vimbai_economic_events` crate shall become Vimbai's authoritative common foundation for representing, identifying, describing, classifying, validating and exchanging economic events across every supported economic activity, organisation, jurisdiction and Book.

It shall enable Vimbai to represent anything economically significant that happens to resources, rights, obligations, assets, liabilities, financial instruments, currencies, commodities, services and economic relationships.

Its scope shall extend from an individual's purchase of bread to multinational corporate acquisitions, government expenditure, agricultural production, international trade, pension obligations, environmental resource consumption and future economic arrangements.

The foundation shall be implemented using Safe Rust and shall remain offline-first, sovereign, extensible, deterministic, historically reproducible, independently verifiable and scalable.

Economic Events shall describe what happened economically. Accounting shall determine how it should be recognised. Ledger Core shall protect authoritative financial recording.

These responsibilities must remain separate.

### 1\. Repository verification

I have reread the actual Vimbai repository through the Repository Manager, including checking whether the previously discussed Actuarial design has been added.

| Property                | Specification                            |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Verified commit         | c46b748b2e433428bcc80b7a6454d3401802418d |
| Proposed directory      | rust/crates/common/economic_events/      |
| Proposed package        | vimbai_economic_events                   |
| Proposed document       | ECONOMIC-EVENTS-DESIGN.md                |
| Architecture layer      | Common foundation                        |
| Language                | Safe Rust                                |
| Target design readiness | D4                                       |
| Current status          | Proposed                                 |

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
├── currency/
│   └── CURRENCY-DESIGN.md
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

* Twelve of the fifteen previously discussed common foundation design documents are now present.

* `actuarial/ACTUARIAL-DESIGN.md` is present and contains 135,179 bytes.

* The `economic_events/` directory does not yet exist at the inspected commit.

* The twelve specialist common directories currently contain design documents rather than independent Rust implementations.

* Contracts and Statistics remain proposed common foundations.

* The existing `common/src/ledger.rs`, Money, identity and temporal foundations must be preserved and reconciled rather than duplicated.

[Verified common directory at the pinned repository commit](https://github.com/Benwellonedge28/Vimbai/tree/c46b748b2e433428bcc80b7a6454d3401802418d/rust/crates/common).

### 1.3 Existing implementation findings

The actual source of `common/src/ledger.rs`, `common/src/ids.rs`, `common/src/lib.rs` and the Ledger Core public interface has been inspected in full.

| Existing component            | Verified behaviour                                                               | Design implication                                                                     |
| ----------------------------- | -------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| common/src/ledger.rs          | Replays party balances from recorded entries                                     | Remains a ledger-related responsibility                                                |
| common/src/ledger.rs          | Accepts JSON transaction types and caller-defined movement directions            | Economic Events should provide typed economic descriptions, not replace balance replay |
| common/src/ledger.rs          | Invalid or missing amounts can become zero                                       | New event contracts must distinguish invalid, missing and zero amounts                 |
| common/src/ledger.rs          | Uses a linear search for previously encountered parties                          | Scalability improvement belongs to the balance replay owner                            |
| common/src/ids.rs             | Generates UUID-shaped identifiers using time and a process-local counter         | Distributed event identity requires a stronger, explicitly verified identity contract  |
| common/src/lib.rs             | Exports authoritative Money and MoneyError                                       | Economic Events must reuse these monetary primitives                                   |
| ledger-core/src/lib.rs        | Exposes double-entry validation, hash-chain verification and reversal validation | None of these responsibilities shall be duplicated                                     |
| actuarial/ACTUARIAL-DESIGN.md | Defines actuarial mathematics as a separate foundation                           | Economic Events references actuarial results without recalculating them                |

### 1.4 Repository evidence

The design is grounded in the following inspected files:

* [Common ledger helpers](https://github.com/Benwellonedge28/Vimbai/blob/c46b748b2e433428bcc80b7a6454d3401802418d/rust/crates/common/src/ledger.rs)

* [Common identity helpers](https://github.com/Benwellonedge28/Vimbai/blob/c46b748b2e433428bcc80b7a6454d3401802418d/rust/crates/common/src/ids.rs)

* [Common public interface](https://github.com/Benwellonedge28/Vimbai/blob/c46b748b2e433428bcc80b7a6454d3401802418d/rust/crates/common/src/lib.rs)

* [Ledger Core public interface](https://github.com/Benwellonedge28/Vimbai/blob/c46b748b2e433428bcc80b7a6454d3401802418d/rust/crates/kernel/ledger-core/src/lib.rs)

* [Actuarial design](https://github.com/Benwellonedge28/Vimbai/blob/c46b748b2e433428bcc80b7a6454d3401802418d/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md)

* [Repository engineering constitution](https://github.com/Benwellonedge28/Vimbai/blob/c46b748b2e433428bcc80b7a6454d3401802418d/AGENTS.md)

The repository constitution requires complete discovery before normative specification approval. Accordingly, this document is a proposed architectural specification pending the remaining governance and consumer audits.

### 2\. Institutional purpose

Economic Events shall provide a universal semantic foundation through which Vimbai understands economic occurrences independently of how those occurrences are recorded, measured, reported or administered.

An economic event may involve:

| Economic occurrence      | Example                                          |
| ------------------------ | ------------------------------------------------ |
| Acquisition              | Purchasing machinery                             |
| Disposal                 | Selling property                                 |
| Exchange                 | Exchanging currencies                            |
| Transfer                 | Transferring resources between organisations     |
| Production               | Manufacturing goods                              |
| Consumption              | Consuming electricity                            |
| Transformation           | Processing raw materials                         |
| Recognition              | Identifying a previously unrecognised obligation |
| Settlement               | Paying a supplier                                |
| Accrual                  | Interest accumulating                            |
| Revaluation              | Property value changing                          |
| Impairment               | Equipment losing recoverable value               |
| Distribution             | Declaring dividends                              |
| Contribution             | Contributing to a pension fund                   |
| Redistribution           | Government social benefit distribution           |
| Issuance                 | Issuing bonds                                    |
| Redemption               | Redeeming financial instruments                  |
| Destruction              | Inventory destroyed by fire                      |
| Discovery                | Discovering mineral resources                    |
| Expiration               | Contractual rights expiring                      |
| Conversion               | Converting debt into equity                      |
| Biological growth        | Livestock or crops growing                       |
| Environmental change     | Carbon emissions or resource depletion           |
| Restructuring            | Modifying debt obligations                       |
| Donation                 | Donating money, goods or services                |
| Barter                   | Exchanging goods without money                   |
| Future economic activity | Newly defined economic arrangements              |

The crate shall not assume that every economic event involves money, a payment, an invoice or an accounting entry.

### 3\. Fundamental architectural distinction

Vimbai must distinguish five concepts that conventional financial systems frequently combine.

Economic event

What happened?

Goods were delivered to a customer.

Measurement

What quantities and values are involved?

100 units with an agreed consideration of $5,000.

Accounting treatment

How should the event be recognised?

Revenue, receivable and applicable inventory movements.

Ledger recording

What authorised financial entries must be recorded?

Validated double-entry journal entries.

Reporting

How should the consequences be presented?

Financial statements, inventory reports and economic statistics.

An economic event may produce:

* No accounting entries.

* One accounting transaction.

* Multiple accounting transactions.

* Different accounting treatments for different reporting entities.

* Physical resource movements without monetary movements.

* Future obligations requiring subsequent evaluation.

* Statistical or operational information without financial recognition.

There must be no mandatory one-to-one relationship between economic events and journal entries.

### 4\. Fundamental engineering objectives

| Objective             | Requirement                                                     |
| --------------------- | --------------------------------------------------------------- |
| Universality          | Represent all supported economic occurrences                    |
| Extensibility         | Introduce event types without rewriting the foundation          |
| Correctness           | Preserve economic meaning                                       |
| Monetary integrity    | Reuse authoritative Money                                       |
| Measurement integrity | Reuse Units                                                     |
| Temporal integrity    | Reuse Calendar                                                  |
| Historical integrity  | Preserve original event descriptions                            |
| Traceability          | Link events to evidence and consequences                        |
| Determinism           | Identical canonical inputs produce identical validation results |
| Offline-first         | Create and validate events offline                              |
| Sovereignty           | No mandatory external provider                                  |
| Scalability           | Individual events to billions of distributed events             |
| Resilience            | Isolate invalid events and failed processing                    |
| Interoperability      | Exchange economic information across systems                    |
| Security              | Preserve trust and authorisation boundaries                     |
| Maintainability       | Explicit component responsibilities                             |
| Portability           | Mobile, desktop, server and distributed environments            |
| Safety                | Safe Rust                                                       |
| Privacy               | Minimum necessary economic information                          |

### 5\. Authoritative responsibility boundaries

### 5.1 Component ownership

| Responsibility                     | Authoritative owner                     |
| ---------------------------------- | --------------------------------------- |
| Economic event definitions         | Economic Events                         |
| Economic event relationships       | Economic Events                         |
| Economic event semantic validation | Economic Events                         |
| Event-specific participant roles   | Economic Events                         |
| Currency identity                  | Currency                                |
| Monetary arithmetic                | Existing Money foundation               |
| Physical quantities                | Units                                   |
| Commodity definitions              | Commodities                             |
| Financial instrument definitions   | Financial Instruments                   |
| Economic classifications           | Classification                          |
| Dates and temporal conventions     | Calendar                                |
| Jurisdiction identity              | Jurisdiction                            |
| Standards metadata                 | Standards                               |
| Market observations                | Market Data                             |
| Economic valuation                 | Valuation                               |
| Financial calculations             | Financial Mathematics                   |
| Actuarial projections              | Actuarial                               |
| Contractual rights and obligations | Contracts                               |
| Statistical calculations           | Statistics                              |
| Asset administration               | Assets                                  |
| Inventory administration           | Inventory                               |
| Ownership records                  | Ownership                               |
| Financial recognition              | Accounting                              |
| Journal validation                 | Ledger Core                             |
| Persistent storage                 | Storage                                 |
| Synchronisation                    | Existing synchronisation infrastructure |
| Access authorisation               | Security                                |
| Workflow execution                 | Application orchestration               |

### 5.2 Prohibited duplication

Economic Events must not implement its own:

* Monetary arithmetic engine.

* Currency registry.

* Accounting recognition engine.

* Journal entry generator.

* Inventory balance engine.

* Asset register.

* Contract enforcement system.

* Financial valuation engine.

* Actuarial engine.

* Event broker or distributed message queue.

* Database or event-sourcing storage engine.

* Cryptographic signing implementation.

* Ledger hash chain or reversal engine.

The crate describes economic meaning, not every operation that follows from that meaning.

### 6\. Dependency architecture

Money

Currency

Units

Calendar

Classification

Jurisdiction

Commodities

Financial Instruments

Shared identity

### vimbai_economic_events

Event identity

Event definitions

Participants

Resources

Economic effects

Temporal semantics

Relationships

Evidence

Validation

Historical revisions

Event schemas

Interoperability

Accounting

Inventory

Assets

Payroll

Treasury

Insurance

Pensions

Government finance

Intelligence

Reporting

Application orchestration

Authorised processing through existing financial and ledger infrastructure

Contracts, Valuation, Market Data and Actuarial results should be referenced through stable identifiers and immutable input contracts where direct dependencies would create unnecessary coupling or circular dependencies.

The final dependency graph must be verified before implementation.

### 7\. Comprehensive proposed directory structure

All directories and files below are proposed additions. They are not claims about currently implemented functionality.

```text
rust/crates/common/economic_events/
│
├── Cargo.toml
├── README.md
├── ECONOMIC-EVENTS-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── economic_event.rs
│   │   ├── event_definition.rs
│   │   ├── event_descriptor.rs
│   │   ├── event_context.rs
│   │   ├── event_envelope.rs
│   │   ├── event_payload.rs
│   │   ├── event_schema.rs
│   │   ├── event_status.rs
│   │   ├── event_capabilities.rs
│   │   └── event_constraints.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── event_id.rs
│   │   ├── event_type_id.rs
│   │   ├── event_revision_id.rs
│   │   ├── event_schema_id.rs
│   │   ├── event_namespace.rs
│   │   ├── event_reference.rs
│   │   ├── external_event_id.rs
│   │   ├── source_event_id.rs
│   │   ├── correlation_id.rs
│   │   ├── causation_id.rs
│   │   └── identity_validation.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── event_category.rs
│   │   ├── event_subcategory.rs
│   │   ├── economic_nature.rs
│   │   ├── classification_reference.rs
│   │   ├── classification_mapping.rs
│   │   ├── classification_version.rs
│   │   └── classification_validation.rs
│   │
│   ├── participants/
│   │   ├── mod.rs
│   │   ├── participant_reference.rs
│   │   ├── participant_role.rs
│   │   ├── participant_assignment.rs
│   │   ├── economic_agent.rs
│   │   ├── reporting_entity_reference.rs
│   │   ├── counterparty_reference.rs
│   │   ├── beneficiary_reference.rs
│   │   ├── intermediary_reference.rs
│   │   ├── anonymous_participant.rs
│   │   ├── unknown_participant.rs
│   │   └── participant_validation.rs
│   │
│   ├── resources/
│   │   ├── mod.rs
│   │   ├── resource_reference.rs
│   │   ├── resource_type.rs
│   │   ├── resource_role.rs
│   │   ├── resource_quantity.rs
│   │   ├── resource_condition.rs
│   │   ├── resource_location_reference.rs
│   │   ├── resource_batch_reference.rs
│   │   ├── resource_serial_reference.rs
│   │   ├── resource_relationship.rs
│   │   └── resource_validation.rs
│   │
│   ├── measurements/
│   │   ├── mod.rs
│   │   ├── measurement_reference.rs
│   │   ├── monetary_measurement.rs
│   │   ├── physical_measurement.rs
│   │   ├── service_measurement.rs
│   │   ├── time_measurement.rs
│   │   ├── environmental_measurement.rs
│   │   ├── digital_measurement.rs
│   │   ├── estimated_measurement.rs
│   │   ├── measurement_basis.rs
│   │   ├── measurement_uncertainty.rs
│   │   └── measurement_validation.rs
│   │
│   ├── consideration/
│   │   ├── mod.rs
│   │   ├── consideration_definition.rs
│   │   ├── monetary_consideration.rs
│   │   ├── nonmonetary_consideration.rs
│   │   ├── mixed_consideration.rs
│   │   ├── deferred_consideration.rs
│   │   ├── contingent_consideration.rs
│   │   ├── variable_consideration.rs
│   │   ├── no_consideration.rs
│   │   └── consideration_validation.rs
│   │
│   ├── effects/
│   │   ├── mod.rs
│   │   ├── economic_effect.rs
│   │   ├── resource_effect.rs
│   │   ├── quantity_effect.rs
│   │   ├── monetary_effect.rs
│   │   ├── rights_effect.rs
│   │   ├── obligation_effect.rs
│   │   ├── ownership_effect.rs
│   │   ├── custody_effect.rs
│   │   ├── control_effect.rs
│   │   ├── condition_effect.rs
│   │   ├── location_effect.rs
│   │   ├── value_effect.rs
│   │   ├── contingent_effect.rs
│   │   ├── informational_effect.rs
│   │   └── effect_validation.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── event_family.rs
│   │   ├── event_template.rs
│   │   ├── event_composition.rs
│   │   │
│   │   ├── acquisition/
│   │   │   ├── mod.rs
│   │   │   ├── purchase.rs
│   │   │   ├── asset_acquisition.rs
│   │   │   ├── resource_acquisition.rs
│   │   │   ├── business_acquisition.rs
│   │   │   ├── acquisition_in_kind.rs
│   │   │   └── inherited_resource.rs
│   │   │
│   │   ├── disposal/
│   │   │   ├── mod.rs
│   │   │   ├── sale.rs
│   │   │   ├── asset_disposal.rs
│   │   │   ├── resource_disposal.rs
│   │   │   ├── abandonment.rs
│   │   │   ├── retirement.rs
│   │   │   └── disposal_in_kind.rs
│   │   │
│   │   ├── exchange/
│   │   │   ├── mod.rs
│   │   │   ├── monetary_exchange.rs
│   │   │   ├── currency_exchange.rs
│   │   │   ├── barter.rs
│   │   │   ├── commodity_exchange.rs
│   │   │   ├── service_exchange.rs
│   │   │   └── mixed_exchange.rs
│   │   │
│   │   ├── transfer/
│   │   │   ├── mod.rs
│   │   │   ├── resource_transfer.rs
│   │   │   ├── ownership_transfer.rs
│   │   │   ├── custody_transfer.rs
│   │   │   ├── control_transfer.rs
│   │   │   ├── internal_transfer.rs
│   │   │   ├── interentity_transfer.rs
│   │   │   └── rights_transfer.rs
│   │   │
│   │   ├── production/
│   │   │   ├── mod.rs
│   │   │   ├── production_started.rs
│   │   │   ├── production_completed.rs
│   │   │   ├── goods_produced.rs
│   │   │   ├── services_produced.rs
│   │   │   ├── joint_production.rs
│   │   │   ├── byproduct_created.rs
│   │   │   └── production_waste.rs
│   │   │
│   │   ├── consumption/
│   │   │   ├── mod.rs
│   │   │   ├── material_consumption.rs
│   │   │   ├── energy_consumption.rs
│   │   │   ├── service_consumption.rs
│   │   │   ├── resource_utilisation.rs
│   │   │   └── household_consumption.rs
│   │   │
│   │   ├── transformation/
│   │   │   ├── mod.rs
│   │   │   ├── resource_transformation.rs
│   │   │   ├── assembly.rs
│   │   │   ├── disassembly.rs
│   │   │   ├── processing.rs
│   │   │   ├── recycling.rs
│   │   │   ├── repair.rs
│   │   │   ├── refurbishment.rs
│   │   │   └── conversion.rs
│   │   │
│   │   ├── services/
│   │   │   ├── mod.rs
│   │   │   ├── service_requested.rs
│   │   │   ├── service_commenced.rs
│   │   │   ├── service_performed.rs
│   │   │   ├── service_delivered.rs
│   │   │   ├── service_accepted.rs
│   │   │   └── service_completed.rs
│   │   │
│   │   ├── obligations/
│   │   │   ├── mod.rs
│   │   │   ├── obligation_created.rs
│   │   │   ├── obligation_modified.rs
│   │   │   ├── obligation_assigned.rs
│   │   │   ├── obligation_fulfilled.rs
│   │   │   ├── obligation_released.rs
│   │   │   ├── obligation_expired.rs
│   │   │   └── obligation_defaulted.rs
│   │   │
│   │   ├── rights/
│   │   │   ├── mod.rs
│   │   │   ├── right_created.rs
│   │   │   ├── right_acquired.rs
│   │   │   ├── right_exercised.rs
│   │   │   ├── right_modified.rs
│   │   │   ├── right_transferred.rs
│   │   │   ├── right_waived.rs
│   │   │   └── right_expired.rs
│   │   │
│   │   ├── settlement/
│   │   │   ├── mod.rs
│   │   │   ├── payment.rs
│   │   │   ├── receipt.rs
│   │   │   ├── partial_settlement.rs
│   │   │   ├── full_settlement.rs
│   │   │   ├── settlement_in_kind.rs
│   │   │   ├── offset.rs
│   │   │   ├── refund.rs
│   │   │   └── reimbursement.rs
│   │   │
│   │   ├── accrual/
│   │   │   ├── mod.rs
│   │   │   ├── interest_accrual.rs
│   │   │   ├── service_accrual.rs
│   │   │   ├── benefit_accrual.rs
│   │   │   ├── entitlement_accrual.rs
│   │   │   └── expense_incurred.rs
│   │   │
│   │   ├── financing/
│   │   │   ├── mod.rs
│   │   │   ├── borrowing.rs
│   │   │   ├── lending.rs
│   │   │   ├── drawdown.rs
│   │   │   ├── principal_repayment.rs
│   │   │   ├── interest_payment.rs
│   │   │   ├── debt_conversion.rs
│   │   │   ├── debt_restructuring.rs
│   │   │   └── debt_forgiveness.rs
│   │   │
│   │   ├── financial_instruments/
│   │   │   ├── mod.rs
│   │   │   ├── instrument_issued.rs
│   │   │   ├── instrument_acquired.rs
│   │   │   ├── instrument_transferred.rs
│   │   │   ├── coupon_paid.rs
│   │   │   ├── instrument_matured.rs
│   │   │   ├── instrument_redeemed.rs
│   │   │   ├── instrument_converted.rs
│   │   │   ├── option_exercised.rs
│   │   │   ├── instrument_defaulted.rs
│   │   │   └── corporate_action.rs
│   │   │
│   │   ├── capital/
│   │   │   ├── mod.rs
│   │   │   ├── capital_contribution.rs
│   │   │   ├── capital_withdrawal.rs
│   │   │   ├── share_issuance.rs
│   │   │   ├── share_repurchase.rs
│   │   │   ├── capital_restructuring.rs
│   │   │   ├── dividend_declared.rs
│   │   │   └── dividend_distributed.rs
│   │   │
│   │   ├── measurement_changes/
│   │   │   ├── mod.rs
│   │   │   ├── valuation_observed.rs
│   │   │   ├── revaluation_determined.rs
│   │   │   ├── impairment_identified.rs
│   │   │   ├── impairment_reassessment.rs
│   │   │   ├── depreciation_measurement.rs
│   │   │   ├── amortisation_measurement.rs
│   │   │   ├── depletion_measurement.rs
│   │   │   └── estimate_revised.rs
│   │   │
│   │   ├── employment/
│   │   │   ├── mod.rs
│   │   │   ├── labour_performed.rs
│   │   │   ├── remuneration_earned.rs
│   │   │   ├── remuneration_paid.rs
│   │   │   ├── benefit_earned.rs
│   │   │   ├── benefit_paid.rs
│   │   │   ├── contribution_made.rs
│   │   │   └── entitlement_vested.rs
│   │   │
│   │   ├── insurance/
│   │   │   ├── mod.rs
│   │   │   ├── coverage_commenced.rs
│   │   │   ├── premium_incurred.rs
│   │   │   ├── premium_paid.rs
│   │   │   ├── insured_event_occurred.rs
│   │   │   ├── claim_reported.rs
│   │   │   ├── claim_assessed.rs
│   │   │   ├── claim_settled.rs
│   │   │   └── reinsurance_recovery.rs
│   │   │
│   │   ├── pensions/
│   │   │   ├── mod.rs
│   │   │   ├── pension_contribution.rs
│   │   │   ├── pension_benefit_earned.rs
│   │   │   ├── pension_benefit_paid.rs
│   │   │   ├── retirement_occurred.rs
│   │   │   ├── obligation_remeasured.rs
│   │   │   └── actuarial_estimate_reference.rs
│   │   │
│   │   ├── public_economy/
│   │   │   ├── mod.rs
│   │   │   ├── tax_obligation_arose.rs
│   │   │   ├── tax_collected.rs
│   │   │   ├── public_expenditure.rs
│   │   │   ├── grant_awarded.rs
│   │   │   ├── grant_received.rs
│   │   │   ├── subsidy_provided.rs
│   │   │   ├── social_benefit.rs
│   │   │   ├── public_resource_transfer.rs
│   │   │   └── compulsory_transfer.rs
│   │   │
│   │   ├── redistribution/
│   │   │   ├── mod.rs
│   │   │   ├── donation.rs
│   │   │   ├── gift.rs
│   │   │   ├── inheritance.rs
│   │   │   ├── remittance.rs
│   │   │   ├── charitable_distribution.rs
│   │   │   ├── community_contribution.rs
│   │   │   └── mutual_support.rs
│   │   │
│   │   ├── biological/
│   │   │   ├── mod.rs
│   │   │   ├── biological_growth.rs
│   │   │   ├── biological_production.rs
│   │   │   ├── reproduction.rs
│   │   │   ├── harvest.rs
│   │   │   ├── biological_degradation.rs
│   │   │   └── biological_loss.rs
│   │   │
│   │   ├── natural_resources/
│   │   │   ├── mod.rs
│   │   │   ├── resource_discovery.rs
│   │   │   ├── resource_extraction.rs
│   │   │   ├── resource_depletion.rs
│   │   │   ├── resource_restoration.rs
│   │   │   └── reserve_estimate_revised.rs
│   │   │
│   │   ├── environmental/
│   │   │   ├── mod.rs
│   │   │   ├── emission_occurred.rs
│   │   │   ├── carbon_removed.rs
│   │   │   ├── water_withdrawal.rs
│   │   │   ├── water_discharge.rs
│   │   │   ├── waste_generated.rs
│   │   │   ├── waste_recovered.rs
│   │   │   ├── environmental_damage.rs
│   │   │   ├── restoration_performed.rs
│   │   │   ├── environmental_credit_issued.rs
│   │   │   └── environmental_credit_retired.rs
│   │   │
│   │   ├── digital/
│   │   │   ├── mod.rs
│   │   │   ├── digital_resource_created.rs
│   │   │   ├── digital_resource_transferred.rs
│   │   │   ├── token_issued.rs
│   │   │   ├── token_redeemed.rs
│   │   │   ├── token_destroyed.rs
│   │   │   ├── digital_service_consumed.rs
│   │   │   └── digital_right_expired.rs
│   │   │
│   │   ├── intellectual_property/
│   │   │   ├── mod.rs
│   │   │   ├── intellectual_resource_created.rs
│   │   │   ├── licence_granted.rs
│   │   │   ├── licence_transferred.rs
│   │   │   ├── licence_expired.rs
│   │   │   ├── royalty_earned.rs
│   │   │   └── royalty_paid.rs
│   │   │
│   │   ├── organisational/
│   │   │   ├── mod.rs
│   │   │   ├── entity_formed.rs
│   │   │   ├── entity_acquired.rs
│   │   │   ├── entity_merged.rs
│   │   │   ├── entity_divided.rs
│   │   │   ├── entity_restructured.rs
│   │   │   ├── control_changed.rs
│   │   │   └── entity_dissolved.rs
│   │   │
│   │   ├── losses/
│   │   │   ├── mod.rs
│   │   │   ├── resource_destroyed.rs
│   │   │   ├── resource_damaged.rs
│   │   │   ├── resource_lost.rs
│   │   │   ├── spoilage.rs
│   │   │   ├── theft_reported.rs
│   │   │   ├── shortage_identified.rs
│   │   │   └── recovery_occurred.rs
│   │   │
│   │   └── custom/
│   │       ├── mod.rs
│   │       ├── custom_event_definition.rs
│   │       ├── custom_event_schema.rs
│   │       ├── custom_event_fields.rs
│   │       ├── custom_event_constraints.rs
│   │       └── custom_event_validation.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── occurrence_time.rs
│   │   ├── effective_time.rs
│   │   ├── observation_time.rs
│   │   ├── recording_time.rs
│   │   ├── knowledge_time.rs
│   │   ├── settlement_time.rs
│   │   ├── measurement_time.rs
│   │   ├── event_interval.rs
│   │   ├── uncertain_time.rs
│   │   └── temporal_validation.rs
│   │
│   ├── relationships/
│   │   ├── mod.rs
│   │   ├── event_relationship.rs
│   │   ├── causal_relationship.rs
│   │   ├── correlation_relationship.rs
│   │   ├── preceding_event.rs
│   │   ├── subsequent_event.rs
│   │   ├── fulfilment_relationship.rs
│   │   ├── settlement_relationship.rs
│   │   ├── transformation_relationship.rs
│   │   ├── exchange_relationship.rs
│   │   ├── correction_relationship.rs
│   │   ├── supersession_relationship.rs
│   │   └── relationship_validation.rs
│   │
│   ├── composition/
│   │   ├── mod.rs
│   │   ├── compound_event.rs
│   │   ├── composite_event.rs
│   │   ├── component_event.rs
│   │   ├── event_group.rs
│   │   ├── event_sequence.rs
│   │   ├── event_allocation.rs
│   │   ├── event_decomposition.rs
│   │   └── composition_validation.rs
│   │
│   ├── perspectives/
│   │   ├── mod.rs
│   │   ├── economic_perspective.rs
│   │   ├── participant_perspective.rs
│   │   ├── reporting_entity_perspective.rs
│   │   ├── resource_perspective.rs
│   │   ├── consolidated_reference.rs
│   │   ├── perspective_mapping.rs
│   │   └── perspective_validation.rs
│   │
│   ├── commitments/
│   │   ├── mod.rs
│   │   ├── commitment_reference.rs
│   │   ├── planned_event.rs
│   │   ├── scheduled_event.rs
│   │   ├── conditional_event.rs
│   │   ├── expected_event.rs
│   │   ├── contingent_event.rs
│   │   ├── commitment_fulfilment.rs
│   │   └── commitment_validation.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── event_state.rs
│   │   ├── state_transition.rs
│   │   ├── event_observation.rs
│   │   ├── event_confirmation.rs
│   │   ├── event_dispute.rs
│   │   ├── event_cancellation.rs
│   │   ├── event_completion.rs
│   │   └── lifecycle_validation.rs
│   │
│   ├── corrections/
│   │   ├── mod.rs
│   │   ├── correction_definition.rs
│   │   ├── correction_reason.rs
│   │   ├── factual_correction.rs
│   │   ├── measurement_correction.rs
│   │   ├── classification_correction.rs
│   │   ├── duplicate_resolution.rs
│   │   ├── event_supersession.rs
│   │   ├── event_retraction.rs
│   │   └── correction_validation.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── evidence_reference.rs
│   │   ├── evidence_type.rs
│   │   ├── evidence_relationship.rs
│   │   ├── document_reference.rs
│   │   ├── observation_reference.rs
│   │   ├── contract_reference.rs
│   │   ├── measurement_evidence.rs
│   │   ├── valuation_evidence.rs
│   │   ├── actuarial_evidence.rs
│   │   ├── attestation_reference.rs
│   │   ├── verification_reference.rs
│   │   └── evidence_validation.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── source_system.rs
│   │   ├── source_record.rs
│   │   ├── origin_reference.rs
│   │   ├── transformation_lineage.rs
│   │   ├── import_lineage.rs
│   │   ├── revision_lineage.rs
│   │   └── provenance_validation.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── event_type_registry.rs
│   │   ├── event_schema_registry.rs
│   │   ├── event_definition_registry.rs
│   │   ├── registry_snapshot.rs
│   │   ├── registry_lookup.rs
│   │   ├── registry_versioning.rs
│   │   ├── registry_overlay.rs
│   │   ├── registry_validation.rs
│   │   │
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── event_type_index.rs
│   │   │   ├── namespace_index.rs
│   │   │   ├── classification_index.rs
│   │   │   └── schema_version_index.rs
│   │   │
│   │   └── overlays/
│   │       ├── mod.rs
│   │       ├── international.rs
│   │       ├── national.rs
│   │       ├── industry.rs
│   │       ├── organisation.rs
│   │       └── private.rs
│   │
│   ├── semantics/
│   │   ├── mod.rs
│   │   ├── economic_meaning.rs
│   │   ├── event_role_constraints.rs
│   │   ├── resource_constraints.rs
│   │   ├── effect_constraints.rs
│   │   ├── consideration_constraints.rs
│   │   ├── relationship_constraints.rs
│   │   ├── semantic_compatibility.rs
│   │   └── semantic_validation.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── validation_context.rs
│   │   ├── validation_report.rs
│   │   ├── structural_validation.rs
│   │   ├── identity_validation.rs
│   │   ├── participant_validation.rs
│   │   ├── resource_validation.rs
│   │   ├── measurement_validation.rs
│   │   ├── temporal_validation.rs
│   │   ├── relationship_validation.rs
│   │   ├── evidence_validation.rs
│   │   ├── schema_validation.rs
│   │   └── resource_budget_validation.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_event.rs
│   │   ├── event_revision.rs
│   │   ├── historical_definition.rs
│   │   ├── historical_schema.rs
│   │   ├── effective_history.rs
│   │   ├── knowledge_history.rs
│   │   └── historical_reconstruction.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── event_exchange.rs
│   │   ├── external_event_mapping.rs
│   │   ├── unknown_field_policy.rs
│   │   │
│   │   ├── rea/
│   │   │   ├── mod.rs
│   │   │   ├── resource_mapping.rs
│   │   │   ├── event_mapping.rs
│   │   │   ├── agent_mapping.rs
│   │   │   └── duality_mapping.rs
│   │   │
│   │   ├── valueflows/
│   │   │   ├── mod.rs
│   │   │   ├── economic_event_mapping.rs
│   │   │   ├── commitment_mapping.rs
│   │   │   └── resource_mapping.rs
│   │   │
│   │   ├── epcis/
│   │   │   ├── mod.rs
│   │   │   ├── object_event_mapping.rs
│   │   │   ├── transformation_mapping.rs
│   │   │   └── association_mapping.rs
│   │   │
│   │   ├── economic_statistics/
│   │   │   ├── mod.rs
│   │   │   ├── sna_mapping.rs
│   │   │   ├── gfs_mapping.rs
│   │   │   └── seea_mapping.rs
│   │   │
│   │   └── formats/
│   │       ├── mod.rs
│   │       ├── json_mapping.rs
│   │       ├── json_ld_mapping.rs
│   │       ├── csv_mapping.rs
│   │       └── xml_mapping.rs
│   │
│   ├── integrity/
│   │   ├── mod.rs
│   │   ├── canonical_event_reference.rs
│   │   ├── content_digest_reference.rs
│   │   ├── signature_reference.rs
│   │   ├── integrity_evidence.rs
│   │   └── integrity_validation.rs
│   │
│   ├── privacy/
│   │   ├── mod.rs
│   │   ├── minimum_event_data.rs
│   │   ├── private_participant_reference.rs
│   │   ├── sensitive_field_reference.rs
│   │   ├── disclosure_projection.rs
│   │   └── privacy_validation.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_transaction_type.rs
│   │   ├── legacy_event_mapping.rs
│   │   ├── legacy_amount_mapping.rs
│   │   ├── legacy_party_mapping.rs
│   │   ├── legacy_date_mapping.rs
│   │   ├── schema_migration.rs
│   │   └── migration_report.rs
│   │
│   ├── updates/
│   │   ├── mod.rs
│   │   ├── definition_update.rs
│   │   ├── schema_update.rs
│   │   ├── update_manifest.rs
│   │   ├── update_validation.rs
│   │   ├── snapshot_activation.rs
│   │   └── update_compatibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── unknown_event_type.rs
│       ├── missing_participant.rs
│       ├── missing_resource.rs
│       ├── missing_measurement.rs
│       ├── conflicting_evidence.rs
│       ├── inconsistent_effect.rs
│       ├── invalid_relationship.rs
│       ├── duplicate_candidate.rs
│       ├── unsupported_schema.rs
│       ├── ambiguous_classification.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── event_definitions/
│   │   ├── acquisition/
│   │   ├── disposal/
│   │   ├── exchange/
│   │   ├── transfer/
│   │   ├── production/
│   │   ├── consumption/
│   │   ├── transformation/
│   │   ├── financing/
│   │   ├── employment/
│   │   ├── insurance/
│   │   ├── pensions/
│   │   ├── public_economy/
│   │   ├── environmental/
│   │   ├── biological/
│   │   ├── digital/
│   │   └── custom_templates/
│   │
│   ├── participant_roles/
│   ├── resource_roles/
│   ├── effect_definitions/
│   ├── relationship_definitions/
│   ├── classification_mappings/
│   ├── standards_references/
│   ├── interoperability_mappings/
│   ├── historical_definitions/
│   ├── localisation/
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── event_model/
│   ├── event_families/
│   ├── economic_semantics/
│   ├── participant_model/
│   ├── resource_model/
│   ├── measurement_model/
│   ├── temporal_model/
│   ├── relationship_model/
│   ├── lifecycle/
│   ├── corrections/
│   ├── provenance/
│   ├── interoperability/
│   ├── data_governance/
│   ├── privacy/
│   ├── security/
│   ├── performance/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── foundation/
│   ├── identity/
│   ├── classification/
│   ├── participants/
│   ├── resources/
│   ├── measurements/
│   ├── consideration/
│   ├── effects/
│   ├── events/
│   │   ├── acquisition/
│   │   ├── disposal/
│   │   ├── exchange/
│   │   ├── transfer/
│   │   ├── production/
│   │   ├── transformation/
│   │   ├── financial/
│   │   ├── public_economy/
│   │   ├── environmental/
│   │   └── custom/
│   ├── temporal/
│   ├── relationships/
│   ├── composition/
│   ├── perspectives/
│   ├── commitments/
│   ├── lifecycle/
│   ├── corrections/
│   ├── evidence/
│   ├── provenance/
│   ├── registry/
│   ├── semantics/
│   ├── historical/
│   ├── interoperability/
│   ├── integrity/
│   ├── privacy/
│   ├── compatibility/
│   ├── conformance/
│   ├── regression/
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
    ├── event_construction.rs
    ├── event_validation.rs
    ├── event_type_lookup.rs
    ├── schema_resolution.rs
    ├── canonical_encoding.rs
    ├── compound_event_validation.rs
    ├── relationship_validation.rs
    ├── historical_resolution.rs
    ├── streaming_validation.rs
    └── concurrent_validation.rs
```

### 7.1 Structural rules

The proposed event-specific files shall exist only where distinct semantic contracts justify separate implementation.

Ordinary event types should be represented through data-driven definitions.

For example, adding a new type of agricultural harvest should not require another Rust implementation of resource acquisition, quantity validation or participant assignment.

Files ending in `_reference.rs` shall reference authoritative components rather than recreate them.

Generic registry, identity, schema validation, provenance and canonical encoding mechanisms must also be reconciled across the common foundation crates.

### 8\. Canonical economic event model

Every economic event shall have a canonical representation.

```text
EconomicEvent
├── Identity
│   ├── Event ID
│   ├── Event type ID
│   ├── Revision ID
│   └── Schema version
│
├── Economic context
│   ├── Organisation references
│   ├── Book references
│   ├── Jurisdiction references
│   └── Economic classifications
│
├── Participants
│   ├── Economic agents
│   └── Participant roles
│
├── Resources
│   ├── Resource references
│   ├── Resource roles
│   └── Quantities
│
├── Consideration
│   ├── Monetary
│   ├── Nonmonetary
│   ├── Contingent
│   └── Deferred
│
├── Economic effects
│   ├── Resource changes
│   ├── Rights changes
│   ├── Obligation changes
│   ├── Ownership changes
│   └── Measurement changes
│
├── Temporal information
├── Event relationships
├── Evidence references
├── Provenance
├── Lifecycle status
├── Integrity references
└── Extensible attributes
```

Not every event requires every field.

Required fields shall be determined by the applicable event definition and schema.

### 9\. Proposed Rust contracts

The following interfaces illustrate the target architecture. They are not existing repository APIs.

```rust
#![forbid(unsafe_code)]

pub struct EconomicEvent {
    identity: EventIdentity,
    definition: EventDefinitionReference,
    context: EconomicContext,
    participants: Vec<ParticipantAssignment>,
    resources: Vec<ResourceAssignment>,
    measurements: Vec<EventMeasurement>,
    consideration: Consideration,
    effects: Vec<EconomicEffect>,
    temporal: EventTemporalContext,
    relationships: Vec<EventRelationship>,
    evidence: Vec<EvidenceReference>,
    provenance: EventProvenance,
}

pub trait EconomicEventValidator {
    fn validate(
        &self,
        event: &EconomicEvent,
        context: &ValidationContext,
    ) -> Result<ValidationReport, EconomicEventError>;
}
```

The final implementation must use validated constructors and private fields where necessary to protect invariants.

A structurally valid event is not automatically authorised, financially recognised or ready for ledger posting.

### 10\. Universal event identity

Each event must possess a permanent identity independent of its economic classification, monetary value, description or recording location.

| Identity        | Purpose                                     |
| --------------- | ------------------------------------------- |
| Event ID        | Identifies the economic event record        |
| Event Type ID   | Identifies its semantic definition          |
| Revision ID     | Identifies a particular factual revision    |
| Schema ID       | Identifies the structural contract          |
| Source Event ID | Identifies the originating record           |
| Correlation ID  | Relates events within a broader process     |
| Causation ID    | Identifies a declared causal predecessor    |
| External ID     | Preserves identifiers from external systems |

### 10.1 Distributed identity

Event identity must support offline creation across independent devices and organisations.

The existing `service_id()` implementation is UUID-shaped but does not establish cryptographically random UUID generation or globally verified uniqueness.

The shared identity foundation must therefore be reviewed before adopting it for authoritative distributed economic event identity.

Economic Events shall not introduce a competing general-purpose identifier generator.

### 10.2 Identity and duplicate detection

Two events with identical amounts, dates and descriptions are not necessarily duplicates.

For example, a person may purchase bread twice from the same shop for the same price on the same day.

Duplicate detection shall distinguish exact identity, source-record identity, identical content, suspected duplicates and confirmed duplicates.

Suspected duplicates must not be automatically deleted or merged.

### 11\. Resources, Events and Agents architecture

The foundation should support the principles of the Resources, Events and Agents economic modelling approach.

Economic events connect resources and participating economic agents without requiring a journal entry representation.

The model must extend beyond bilateral exchanges to support unilateral transfers, multiple participants, production, environmental changes, biological transformations and events with no known counterparty.

REA is a useful semantic foundation, not a restriction on the entire Vimbai economic model.

### 12\. Universal economic resources

The crate shall support references to all relevant economic resource categories.

| Resource category | Examples                                      |
| ----------------- | --------------------------------------------- |
| Monetary          | Cash, bank balances, currencies               |
| Financial         | Bonds, shares, derivatives                    |
| Physical          | Equipment, buildings, vehicles                |
| Inventory         | Raw materials, finished goods                 |
| Natural           | Land, water, minerals                         |
| Biological        | Crops, livestock, forests                     |
| Intangible        | Software, patents, trademarks                 |
| Digital           | Digital resources and tokenised rights        |
| Services          | Labour, transport, consultancy                |
| Contractual       | Receivables and enforceable rights            |
| Environmental     | Emission allowances and environmental credits |
| Infrastructure    | Roads, bridges, utilities                     |
| Heritage          | Cultural and historical resources             |
| Collective        | Community-owned resources                     |
| Future            | Extensible resource definitions               |

The crate shall reference resource identities supplied by their authoritative owners.

It shall not maintain a duplicate inventory, asset or ownership register.

### 13\. Participant architecture

Economic events may involve any number of participants.

Supported participant roles include buyer, seller, provider, receiver, borrower, lender, issuer, investor, employee, employer, beneficiary, contributor, insurer, insured party, trustee, custodian, donor, recipient, taxpayer, government authority, producer, consumer, intermediary and other approved roles.

A participant may hold multiple roles within one event.

An event may involve unknown, anonymous or pseudonymous participants where appropriate.

An unknown participant must not be represented by a fabricated identity.

Participant roles describe involvement in an economic event. They do not grant RBAC permissions, legal authority or ownership.

### 14\. Economic effects

Economic effects describe changes associated with an event.

| Effect                | Meaning                                                 |
| --------------------- | ------------------------------------------------------- |
| Quantity increase     | More of a resource exists or is received                |
| Quantity decrease     | A resource is consumed, transferred or lost             |
| Ownership change      | Ownership interests change                              |
| Custody change        | Physical possession changes                             |
| Control change        | Economic control changes                                |
| Right created         | A right arises                                          |
| Right extinguished    | A right ceases                                          |
| Obligation created    | An obligation arises                                    |
| Obligation discharged | An obligation is fulfilled or released                  |
| Condition change      | A resource's physical condition changes                 |
| Location change       | A resource moves                                        |
| Value change          | A supplied measurement changes                          |
| Informational effect  | New economically relevant information becomes available |

An economic effect is not a debit or credit.

A transfer of custody does not necessarily transfer ownership.

A transfer of ownership does not necessarily involve immediate payment.

These distinctions must remain explicit.

### 15\. Monetary and nonmonetary events

Vimbai must support economic events even when no money is involved.

| Event                          | Monetary amount required?            |
| ------------------------------ | ------------------------------------ |
| Cash purchase                  | Yes                                  |
| Currency exchange              | Yes                                  |
| Donation of food               | Not necessarily                      |
| Barter                         | Not necessarily                      |
| Livestock birth                | No                                   |
| Mineral discovery              | No                                   |
| Electricity consumption        | Physical quantity may be sufficient  |
| Employee service performed     | Depends on the applicable definition |
| Carbon emissions               | No                                   |
| Transfer of custody            | No                                   |
| Intellectual resource creation | No                                   |

The absence of monetary measurement must remain distinguishable from a monetary value of zero.

Unknown, unmeasured, estimated and not-applicable values must have explicit representations.

### 16\. Multidimensional measurement

An economic event may carry multiple independent measurements.

For example, the acquisition of gold could involve:

### Illustrative gold acquisition

Physical quantity

### 100 g

Purity

### 99.9%

Acquisition consideration

### $10,000

Independent valuation

### $10,200

Commodity

Gold

Ownership

Separate reference

Custody

Separate reference

Evidence

Invoice and assay reference

Synthetic example. The consideration and valuation are distinct measurements, not interchangeable amounts.

The crate shall reuse Units, Commodities, Currency, Money and Valuation references.

It must not calculate the market value of gold independently.

### 17\. Consideration architecture

Consideration may take many forms.

| Type             | Example                                  |
| ---------------- | ---------------------------------------- |
| Monetary         | Paying USD 500                           |
| Nonmonetary      | Exchanging livestock for equipment       |
| Mixed            | Cash plus goods                          |
| Deferred         | Payment due in 90 days                   |
| Contingent       | Additional payment if a condition is met |
| Variable         | Payment based on future sales            |
| No consideration | Unconditional donation                   |
| Unknown          | Consideration has not been established   |

A transaction may involve multiple currencies and resources.

Each component must retain its original denomination and quantity.

Currency conversion shall remain the responsibility of the appropriate financial foundation.

### 18\. Universal economic event taxonomy

The event taxonomy shall support extensible classification by multiple dimensions.

```text
EconomicEventClassification
├── Economic nature
├── Event family
├── Event subtype
├── Resource category
├── Participant roles
├── Industry classification
├── Institutional sector
├── Jurisdiction
├── Monetary characteristics
├── Exchange characteristics
├── Temporal characteristics
├── Contractual characteristics
├── Environmental characteristics
└── Custom classification references
```

A single event may have several applicable classifications.

Classification shall own general-purpose taxonomies and external classification systems.

Economic Events shall own event-specific semantic definitions and their mappings to those taxonomies.

### 19\. Acquisition and disposal events

The foundation shall support acquisitions and disposals of monetary, financial, physical, biological, natural, digital and intangible resources.

For a purchase, the event may reference the acquired resource, quantity, seller, buyer, consideration, delivery evidence, contract and applicable obligations.

The purchase event must not automatically determine:

* Whether the resource is an asset or expense.

* Whether input tax is recoverable.

* Whether depreciation is required.

* Which general ledger accounts must be used.

* Whether recognition occurs immediately.

Those decisions belong to Accounting and applicable specialist components.

### 20\. Exchange and barter

The foundation shall support exchanges without requiring money as an intermediary.

### Illustrative barter transaction

Farmer

100 kg of maize

Mechanic

Equipment repair service

Both resource movements are preserved even when no monetary consideration is exchanged.

Accounting may subsequently require monetary measurement under the applicable framework.

The economic event itself must remain representable before that measurement is available.

### 21\. Production and transformation

The foundation shall represent inputs, outputs, byproducts, waste and transformation relationships.

Raw materials

Labour

Energy

Economic transformation event

Finished goods

Byproducts

Waste

The crate shall preserve the relationships between consumed resources and produced resources.

Manufacturing, Inventory and Cost Accounting shall retain production scheduling, bills of materials, inventory balances, cost allocation and manufacturing variance calculations.

### 22\. Services and labour

Economic Events shall support service-based economic activity without requiring physical inventory.

Examples include consultancy, transport, education, healthcare, software services, telecommunications, professional services, employment and unpaid community services.

The foundation must distinguish service commencement, performance, delivery, acceptance, completion, entitlement creation and settlement.

Service performance does not automatically establish revenue recognition.

### 23\. Rights and obligations

The crate shall describe economic changes affecting contractual and other recognised rights and obligations.

| Event                | Economic meaning                      |
| -------------------- | ------------------------------------- |
| Right created        | A new entitlement arises              |
| Right exercised      | An entitlement is used                |
| Right transferred    | An entitlement changes holder         |
| Right expired        | An entitlement ceases                 |
| Obligation created   | A responsibility arises               |
| Obligation modified  | Applicable terms change               |
| Obligation fulfilled | Required performance occurs           |
| Obligation released  | A responsibility is discharged        |
| Obligation defaulted | Required performance is not fulfilled |

Contracts shall own contractual definitions, terms and enforceable obligations.

Economic Events shall reference those contracts and describe economically significant occurrences affecting them.

### 24\. Financial instruments integration

The foundation shall represent the lifecycle of financial instruments without duplicating `financial_instruments/`.

| Financial instrument event | Description                                    |
| -------------------------- | ---------------------------------------------- |
| Issuance                   | A new instrument is issued                     |
| Acquisition                | An investor acquires an instrument             |
| Transfer                   | Instrument ownership changes                   |
| Coupon payment             | Contractual interest is paid                   |
| Dividend declaration       | A distribution is declared                     |
| Dividend payment           | A distribution is settled                      |
| Conversion                 | An instrument converts into another instrument |
| Exercise                   | An applicable contractual option is exercised  |
| Maturity                   | Contractual maturity occurs                    |
| Redemption                 | An instrument is redeemed                      |
| Default                    | A contractual obligation is not fulfilled      |
| Restructuring              | Instrument terms are modified                  |

Financial Instruments owns instrument identity and contractual characteristics.

Financial Mathematics calculates interest and amortisation.

Valuation determines economic measurements.

Economic Events describes the occurrence.

### 25\. Market Data and Valuation integration

A market observation is not necessarily an economic event affecting a particular organisation.

For example, a stock exchange publishing a new share price is a Market Data observation.

An organisation subsequently determining a new measurement for its investment may produce a valuation-related economic event.

| Information                       | Owner                          |
| --------------------------------- | ------------------------------ |
| Observed market price             | Market Data                    |
| Valuation calculation             | Valuation                      |
| Determined measurement change     | Economic Events representation |
| Recognition of valuation movement | Accounting                     |
| Recorded financial movement       | Ledger infrastructure          |

This distinction prevents the system from automatically creating accounting entries whenever an external market price changes.

### 26\. Actuarial integration

The newly designed Actuarial foundation shall provide mathematical estimates that may become inputs to economic events.

| Actuarial output            | Related economic event                    |
| --------------------------- | ----------------------------------------- |
| Pension obligation estimate | Obligation remeasurement                  |
| Insurance reserve estimate  | Reserve measurement revision              |
| Mortality assumption change | Assumption-related estimate revision      |
| Expected claims projection  | Forecast or measurement evidence          |
| Actual-to-expected analysis | Experience assessment reference           |
| Benefit projection          | Future contingent event reference         |
| Longevity projection        | Long-term obligation measurement evidence |

The economic event must preserve the actuarial model version, assumption snapshot, calculation reference and uncertainty information where applicable.

An actuarial projection is not evidence that a future insured event has already occurred.

### 27\. Public-sector economic events

Vimbai shall support government and public-sector economic occurrences without assuming commercial profit-oriented activity.

Applicable events include tax obligations, tax collection, public expenditure, grants, subsidies, social benefits, sovereign borrowing, public infrastructure acquisition, public resource transfers, national resource depletion and international assistance.

The foundation shall support references to:

| Framework           | Purpose                           |
| ------------------- | --------------------------------- |
| IPSAS               | Public-sector accounting          |
| GFS                 | Government finance statistics     |
| SNA                 | National economic statistics      |
| SEEA                | Environmental-economic accounting |
| National frameworks | Applicable local requirements     |

Standards shall own framework metadata.

Accounting and Statistics shall determine the applicable treatment and aggregation.

### 28\. Environmental and natural-resource events

The foundation must support economic activity beyond conventional financial transactions.

| Event                           | Potential measurement       |
| ------------------------------- | --------------------------- |
| Carbon emissions                | Tonnes of CO₂ equivalent    |
| Water withdrawal                | Cubic metres                |
| Mineral extraction              | Mass or volume              |
| Forest depletion                | Area, volume or biomass     |
| Waste generation                | Mass                        |
| Recycling                       | Recovered material quantity |
| Environmental restoration       | Area restored               |
| Carbon removal                  | Verified removal quantity   |
| Environmental credit retirement | Credit units                |

A physical environmental event may exist without an associated financial liability.

The crate must not automatically equate environmental quantities with monetary values or recognised obligations.

### 29\. Biological and agricultural events

The foundation shall represent biological growth, reproduction, harvest, agricultural production, degradation, disease-related losses and resource consumption.

For example, a farm may record the birth of a calf.

That event can preserve its occurrence date, quantity, biological resource reference, location and evidence before an accounting valuation is determined.

The event crate shall not maintain herd records, calculate agricultural valuations or administer veterinary information.

### 30\. Digital and intellectual economic events

The architecture shall support digital resources, intellectual property, software, digital services, licences, tokenised assets and future forms of digital economic activity.

Applicable events include digital resource creation, licence issuance, royalty entitlement, token issuance, token transfer, redemption, destruction and digital service consumption.

The crate shall not become a blockchain, cryptocurrency wallet, token issuer, intellectual property registry or digital marketplace.

### 31\. Temporal architecture

Economic events require multiple independent temporal dimensions.

| Time dimension   | Meaning                                        |
| ---------------- | ---------------------------------------------- |
| Occurrence time  | When the event happened                        |
| Effective time   | When its economic effect applies               |
| Observation time | When it was observed                           |
| Recording time   | When it was recorded                           |
| Knowledge time   | When information became available              |
| Settlement time  | When settlement occurred                       |
| Measurement time | When the applicable measurement was determined |
| Correction time  | When a factual revision was recorded           |

Calendar shall own temporal representations and calculations.

The crate must not assume that the recording date equals the economic occurrence date.

### 31.1 Illustrative timeline

* 1 January — Contract established

    A future delivery obligation is agreed.

* 10 January — Goods delivered

    The economic delivery event occurs.

* 12 January — Event recorded

    Vimbai receives the delivery information.

* 31 January — Measurement revised

    Additional measurement information becomes available.

* 15 February — Payment received

    A separate settlement event occurs.

Each occurrence retains its own identity and temporal information.

### 32\. Historical and bitemporal semantics

The foundation shall support reconstructing economic information using both effective time and knowledge time.

For example, a transaction occurring on 10 January may initially be recorded as $1,000 and corrected on 5 February to $1,200.

The system must distinguish:

| Historical question                        | Result                       |
| ------------------------------------------ | ---------------------------- |
| What was recorded as known on 31 January?  | Original $1,000 information  |
| What is now known about the January event? | Corrected $1,200 information |
| When did the correction become known?      | 5 February                   |
| What was actually posted?                  | Authoritative ledger records |
| What accounting correction is necessary?   | Determined by Accounting     |

Economic Events shall provide historical semantic resolution.

Storage shall preserve the actual immutable revisions.

Accounting shall determine whether restatement, reversal or another treatment is required.

### 33\. Event lifecycle

The event lifecycle must distinguish planned occurrences from observed economic facts.

Illustrative lifecycle relationships. Actual transitions depend on the applicable event definition; an observed event need not originate from a planned event.

The final model should distinguish several independent state dimensions rather than forcing every event into one universal linear state machine.

These dimensions include occurrence status, evidence status, dispute status and revision status.

Accounting processing and ledger posting status belong to their owning components.

### 34\. Commitments and future events

The foundation shall distinguish actual economic events from commitments, forecasts, scenarios and scheduled occurrences.

| Representation    | Meaning                                        |
| ----------------- | ---------------------------------------------- |
| Commitment        | Agreed future performance                      |
| Scheduled event   | Intended future occurrence                     |
| Expected event    | Forecast occurrence                            |
| Conditional event | Dependent on specified conditions              |
| Contingent event  | Uncertain future occurrence                    |
| Observed event    | Evidence indicates occurrence                  |
| Confirmed event   | Applicable confirmation requirements satisfied |

A scheduled payment must not be represented as an actual payment.

A projected pension benefit must not be represented as an already paid benefit.

A commitment may itself create a present contractual obligation, but that must be evaluated separately from future performance.

### 35\. Event relationships

Economic events frequently form interconnected economic processes.

The foundation shall support causal, correlation, fulfilment, settlement, transformation, exchange, correction, supersession and composition relationships.

Purchase commitment

Goods delivery A

Goods delivery B

Supplier obligation reference

Partial settlement

Final settlement

The crate shall validate the semantic compatibility of relationships.

It must not become a workflow engine.

### 36\. Compound and composite events

Some economic occurrences contain multiple related effects or component events.

For example, purchasing a business may involve acquiring assets, assuming obligations, transferring consideration and changing ownership interests.

The foundation shall support:

| Composition         | Purpose                                               |
| ------------------- | ----------------------------------------------------- |
| Compound event      | One event containing several related economic effects |
| Composite event     | A broader occurrence represented by component events  |
| Event group         | Related events collected for a purpose                |
| Event sequence      | Explicitly related occurrences                        |
| Event allocation    | Distribution of an economic quantity or consideration |
| Event decomposition | Representation of distinguishable components          |

Component events must retain stable identities.

Consumers must not count both a composite event and its components as separate additive economic movements without an explicit aggregation policy.

Atomic financial recording of related consequences remains an application, storage and ledger responsibility.

### 37\. Multiple economic perspectives

The same economic occurrence may have different meanings for different participants.

| Perspective           | Sale of machinery             |
| --------------------- | ----------------------------- |
| Seller                | Disposal                      |
| Buyer                 | Acquisition                   |
| Transport provider    | Service performance           |
| Financing institution | Financing exposure            |
| Government            | Potential taxable activity    |
| Statistical authority | Economic activity observation |

The event foundation shall support multiple perspectives without assuming that every participant shares the same private record or reporting obligations.

Independent organisations may maintain separate event records referring to a shared external occurrence.

Cross-organisation linkage must not expose private information or bypass authorisation.

### 38\. Corrections and historical preservation

Economic event corrections must preserve the original factual record and its revision history.

| Correction type           | Example                                                  |
| ------------------------- | -------------------------------------------------------- |
| Factual correction        | Incorrect participant                                    |
| Quantity correction       | 100 units recorded instead of 120                        |
| Measurement correction    | Incorrect monetary consideration                         |
| Temporal correction       | Incorrect occurrence date                                |
| Classification correction | Incorrect event category                                 |
| Duplicate resolution      | Two records describe the same occurrence                 |
| Retraction                | Original occurrence claim was invalid                    |
| Supersession              | A corrected revision replaces the current interpretation |

The crate shall define correction semantics.

It must not implement ledger reversal mathematics.

Correcting an economic event does not erase a previously authorised journal entry.

### 39\. Evidence architecture

Economic events shall support references to evidence without duplicating document management.

Potential evidence includes invoices, receipts, contracts, bank statements, delivery notes, physical observations, inventory counts, valuation reports, actuarial reports, sensor measurements, attestations and external system records.

Each evidence relationship must distinguish:

| Evidence role | Meaning                                                   |
| ------------- | --------------------------------------------------------- |
| Supports      | Evidence supports an event assertion                      |
| Contradicts   | Evidence conflicts with an assertion                      |
| Measures      | Evidence establishes a quantity or value                  |
| Identifies    | Evidence identifies a participant or resource             |
| Authorises    | References an applicable authorisation decision           |
| Confirms      | References an applicable confirmation                     |
| Derives       | Information was extracted or calculated from the evidence |

The existence of an evidence reference is not proof that the evidence is authentic.

Security and applicable verification components establish authenticity.

### 40\. Provenance and lineage

Every economic event should preserve its origin and transformation history.

```text
EventProvenance
├── Source system
├── Source namespace
├── Source record identity
├── Origin reference
├── Capture method
├── Original observation reference
├── Import transformation
├── Mapping version
├── Schema version
├── Revision lineage
├── Verification references
└── Integrity references
```

The foundation must distinguish manually entered events, imported records, sensor observations, calculated measurements and externally reported events.

It shall not silently convert uncertain extracted information into confirmed economic facts.

### 41\. Economic event registry

The registry shall contain event definitions, not the entire historical collection of recorded economic occurrences.

```text
EconomicEventRegistry
├── International baseline
├── Industry-specific definitions
├── National extensions
├── Organisation-specific extensions
├── Private definitions
├── Historical definitions
├── Schema versions
├── Semantic constraints
└── Immutable registry snapshots
```

Actual event instance storage belongs to existing persistence infrastructure.

This distinction prevents the common crate from becoming another economic database.

### 42\. Extensible event definitions

Adding a new economic event type should ordinarily require a new approved definition rather than rewriting the crate.

A definition may specify:

```text
EventDefinition
├── Permanent type identity
├── Namespace
├── Version
├── Name
├── Description
├── Parent classifications
├── Required participant roles
├── Optional participant roles
├── Required resource roles
├── Permitted measurements
├── Consideration constraints
├── Permitted economic effects
├── Temporal requirements
├── Relationship constraints
├── Evidence requirements
├── Extension fields
└── Validation rules
```

Custom definitions must use approved declarative schemas.

They must not permit arbitrary executable code to bypass Vimbai's security and verification architecture.

### 43\. Illustrative canonical event representation

The following JSON illustrates the intended semantics. The final wire schema remains subject to approval.

```json
{
  "schema_version": "1.0",
  "event_id": "example-event-001",
  "event_type": "vimbai:acquisition.purchase",
  "revision": "example-revision-001",
  "participants": [
    {
      "reference": "party-buyer",
      "role": "buyer"
    },
    {
      "reference": "party-seller",
      "role": "seller"
    }
  ],
  "resources": [
    {
      "reference": "resource-maize",
      "role": "acquired",
      "quantity": {
        "value": "100",
        "unit": "kg"
      }
    }
  ],
  "consideration": {
    "type": "monetary",
    "amount": "50.000000",
    "currency": "USD"
  },
  "temporal": {
    "occurred_at": "2026-12-05T10:00:00Z",
    "recorded_at": "2026-12-05T10:05:00Z"
  },
  "effects": [
    {
      "type": "resource_received",
      "resource": "resource-maize"
    }
  ],
  "evidence": [
    {
      "reference": "document-example-001",
      "role": "supports"
    }
  ]
}
```

This representation contains no general ledger account, debit, credit or accounting recognition instruction.

### 44\. Monetary precision

Economic Events shall reuse authoritative Money.

It must preserve original currency denomination, original monetary amount, applicable measurement basis and precision information.

The existing six-decimal monetary wire policy must be respected at applicable boundaries.

It must not impose six-decimal precision on physical measurements, probabilities, exchange-rate inputs or environmental quantities.

The following values are semantically different:

| Value          | Meaning                                    |
| -------------- | ------------------------------------------ |
| 0.000000       | Known zero monetary amount                 |
| Missing        | Required information has not been supplied |
| Unknown        | Amount cannot currently be established     |
| Estimated      | Amount determined through estimation       |
| Not applicable | Monetary measurement does not apply        |

Invalid monetary data must not silently become zero.

### 45\. Economic semantic validation

The crate shall validate economic meaning independently of accounting rules.

| Validation    | Example                                        |
| ------------- | ---------------------------------------------- |
| Structural    | Required fields exist                          |
| Identity      | Event references are well formed               |
| Participant   | Required participant roles exist               |
| Resource      | Resource types are compatible                  |
| Quantity      | Measurements have appropriate units            |
| Consideration | Consideration matches the event definition     |
| Temporal      | Applicable temporal constraints are satisfied  |
| Relationship  | Referenced event relationships are compatible  |
| Evidence      | Required evidence references exist             |
| Schema        | Event conforms to its declared version         |
| Semantic      | Economic effects match the declared occurrence |

Validation results should distinguish valid, invalid, incomplete, indeterminate and unsupported representations.

Missing external verification must not be treated as successful verification.

### 46\. Interoperability

The foundation shall support mappings to applicable economic and information exchange models.

| Model or standard           | Potential application                     |
| --------------------------- | ----------------------------------------- |
| REA                         | Resources, Events and Agents              |
| Valueflows                  | Economic resource flows and commitments   |
| GS1 EPCIS                   | Supply-chain event information            |
| GS1 CBV                     | Supply-chain event vocabularies           |
| SNA                         | National economic event classification    |
| GFS                         | Government finance event classification   |
| SEEA                        | Environmental-economic information        |
| ISO 20022                   | References to financial message semantics |
| W3C PROV                    | Provenance relationships                  |
| JSON Schema                 | Structural validation                     |
| JSON-LD                     | Linked semantic information               |
| Applicable national schemas | Local economic information exchange       |

Standards shall own authoritative standards metadata.

Classification shall own shared classifications.

External format parsing and transport should use existing integration infrastructure where available.

Mappings must disclose semantic loss or unsupported fields.

### 47\. Accounting integration

Accounting shall consume economic events and determine their financial consequences under applicable policies.

For example, a business purchases equipment for $10,000.

Economic Events

Equipment acquired for $10,000.

Accounting

Determines asset recognition, applicable tax treatment, measurement basis and account mapping.

Ledger infrastructure

Validates and records authorised journal entries.

Reporting

Updates applicable financial statements and reports.

Economic Events shall not independently determine the applicable accounting standard or accounting policy.

### 48\. Continuous accounting integration

Vimbai shall support immediate end-to-end processing of authorised economic events.

Users should be able to request financial information at any supported minute, hour, day, month or year without waiting for artificial accounting period closure.

The application orchestration layer shall coordinate event validation, evidence resolution, applicable domain processing, measurement, accounting recognition, authorised ledger posting and report updates.

The architecture must distinguish pending processing from completed financial recording.

A newly captured event must not be presented as fully posted when accounting or ledger processing has failed.

Period closing, locking and reopening controls remain applicable.

### 49\. Ledger Core non-duplication

The inspected Ledger Core public interface exposes double-entry validation, hash-chain functionality and reversal validation.

Economic Events must not reproduce any of these responsibilities.

| Capability                             | Economic Events |
| -------------------------------------- | --------------- |
| Describe an economic occurrence        | Owns            |
| Describe economic effects              | Owns            |
| Identify event relationships           | Owns            |
| Validate event semantics               | Owns            |
| Preserve event revision references     | Owns            |
| Generate authoritative journal entries | Does not own    |
| Validate debit and credit balance      | Does not own    |
| Maintain general ledger balances       | Does not own    |
| Maintain ledger hash chains            | Does not own    |
| Reverse journal entries                | Does not own    |
| Guarantee database atomicity           | Does not own    |
| Enforce ledger transaction isolation   | Does not own    |
| Implement ledger recovery              | Does not own    |

The economic event foundation must never provide an alternative route around authoritative ledger validation.

### 50\. Offline-first architecture

Economic event creation and semantic validation shall operate offline when the required definitions and references are available.

| Capability                               | Offline support                         |
| ---------------------------------------- | --------------------------------------- |
| Create economic event                    | Yes                                     |
| Validate installed event schema          | Yes                                     |
| Classify event                           | Yes, using installed definitions        |
| Attach local evidence references         | Yes                                     |
| Record participant roles                 | Yes                                     |
| Create custom draft definitions          | Yes                                     |
| Resolve historical installed definitions | Yes                                     |
| Verify external evidence freshness       | Dependent on available evidence         |
| Synchronise remote records               | Existing synchronisation infrastructure |

Offline creation must not imply that an event has been accepted by another organisation or remote system.

### 51\. Distributed operation and federation

The foundation shall support independent organisations, devices and self-hosted deployments.

Event references must preserve namespaces and source identity.

Different organisations may independently record related occurrences without requiring a globally centralised event registry or transaction coordinator.

The crate shall support conflict representation and reconciliation references.

Actual distributed conflict resolution, synchronisation, replication and durable processing belong to existing runtime and storage infrastructure.

There must be no requirement for a global total ordering of every economic event in Vimbai.

### 52\. Idempotency and duplicate prevention

The crate shall provide stable event identity and canonical comparison inputs.

The application and storage layers shall enforce durable processing idempotency.

| Situation                               | Required behaviour                  |
| --------------------------------------- | ----------------------------------- |
| Same event delivered twice              | Recognise identical identity        |
| Same identity with different content    | Report conflict                     |
| Different events with identical amounts | Preserve separate events            |
| Same source record imported again       | Resolve using source identity       |
| Revised event                           | Preserve revision relationship      |
| Uncertain duplicate                     | Report candidate for reconciliation |

A content digest alone must not be treated as universal economic event identity.

### 53\. Concurrency and resilience

The crate shall use immutable event definitions and validated event values wherever practical.

| Condition                    | Required behaviour                                  |
| ---------------------------- | --------------------------------------------------- |
| Concurrent validation        | Independent deterministic validation                |
| Registry update              | Existing validation retains its snapshot            |
| Invalid event                | Reject or report without affecting unrelated events |
| Unsupported schema           | Preserve explicit unsupported status                |
| Missing external reference   | Report incomplete or indeterminate result           |
| Interrupted processing       | Existing orchestration preserves processing state   |
| Resource exhaustion          | Controlled failure                                  |
| Organisation failure         | Existing isolation prevents propagation             |
| Historical revision conflict | Preserve conflicting evidence for resolution        |

The foundation must not implement its own database transaction manager.

### 54\. Scalability architecture

Personal device

Individual purchases, receipts and transfers

Household

Shared resources and household economic activity

Community

Contributions, mutual support and collective resources

Enterprise

Millions of operational and financial events

Government

Public expenditure and national economic activity

International infrastructure

Billions of events across independent organisations

The crate shall support streaming validation, indexed definition resolution, lazy decoding, configurable resource budgets, incremental validation and independent parallel processing.

No arbitrary hardcoded business limit shall restrict the number of events, event types, participants, resources, relationships, organisations or historical revisions.

Actual memory, representation and computational limits must be respected.

### 55\. Security architecture

All crate-owned Rust shall enforce:

```rust
#![forbid(unsafe_code)]
```

| Threat                          | Required protection                       |
| ------------------------------- | ----------------------------------------- |
| Fabricated economic events      | Evidence and provenance contracts         |
| Identity collision              | Approved identity semantics               |
| Event tampering                 | Existing canonical integrity mechanisms   |
| Unauthorised custom definitions | Existing security enforcement             |
| Malicious schemas               | Restricted declarative validation         |
| Resource exhaustion             | Configurable processing budgets           |
| Duplicate delivery              | Stable identity and external idempotency  |
| Cross-organisation disclosure   | Existing tenancy controls                 |
| Malformed economic quantities   | Strict validation                         |
| Historical manipulation         | Immutable revision semantics              |
| Unsupported extensions          | Explicit failure or quarantine references |

The crate must not duplicate cryptography, key management, identity authentication, RBAC, ABAC or zero-trust policy enforcement.

### 56\. Privacy architecture

Economic events may contain commercially sensitive and personal information.

The foundation shall use minimum necessary data, pseudonymous participant references where appropriate, explicit disclosure projections and references to protected evidence.

It shall support sharing a permitted subset of economic information without exposing the entire originating event.

A redacted or aggregated representation must remain distinguishable from the authoritative original.

Privacy retention, deletion, encryption and access-control enforcement remain with the owning infrastructure.

### 57\. Vimbai Intelligence integration

Economic Events shall provide structured semantic information that enables deterministic intelligence without requiring AI.

| Intelligence capability             | Economic Events contribution      |
| ----------------------------------- | --------------------------------- |
| Identify unpaid obligations         | Settlement relationships          |
| Identify duplicate candidates       | Identity and source references    |
| Detect incomplete transactions      | Semantic validation               |
| Identify missing evidence           | Evidence requirements             |
| Explain resource movements          | Economic effect descriptions      |
| Detect inconsistent quantities      | Measurement validation            |
| Identify suspicious event sequences | Causal and temporal relationships |
| Explain economic activity           | Event classification              |
| Identify unfulfilled commitments    | Commitment relationships          |
| Identify inconsistent revisions     | Historical lineage                |
| Detect unexpected resource losses   | Loss event definitions            |
| Explain financial movements         | Event-to-accounting traceability  |

Intelligence shall consume economic event information.

It shall not be embedded as a competing intelligence engine inside this crate.

### 58\. Multimodal and OCR+ integration

Multimodal and OCR+ may extract candidate economic events from paper books, invoices, receipts, bank statements, contracts, handwritten notes, spreadsheets, photographs and external system exports.

Source document

Paper receipt, spreadsheet or legacy accounting record

Multimodal and OCR+

Extract candidate economic information

Economic Events

Validate and classify candidate event

User or authorised verification

Resolve ambiguity and confirm applicable facts

Application orchestration

Process through existing financial components

The crate shall support migration from other systems and hard-copy records without inventing missing information.

It must not perform OCR or document recognition itself.

### 59\. Universal Book integration

| Vimbai Book                 | Economic event applications                        |
| --------------------------- | -------------------------------------------------- |
| Personal                    | Purchases, income, gifts, transfers                |
| Household                   | Shared expenditure and resource consumption        |
| Community                   | Contributions, donations and collective activities |
| Sole Trader                 | Sales, purchases, production and services          |
| Company                     | Enterprise-wide economic occurrences               |
| Government                  | Public finance and resource movements              |
| Nonprofit                   | Grants, donations and distributions                |
| Agriculture                 | Biological growth and harvesting                   |
| Insurance                   | Coverage, claims and settlements                   |
| Pensions                    | Contributions and benefit occurrences              |
| International organisations | Cross-border economic activities                   |
| Future Books                | Reuse applicable economic definitions              |

Adding another Book must not require rewriting the Economic Events foundation.

Commercial subscription policies must remain outside the crate.

### 60\. Error architecture

```text
EconomicEventError
├── InvalidEventIdentity
├── InvalidEventDefinition
├── UnknownEventType
├── UnknownSchemaVersion
├── UnsupportedSchema
├── InvalidNamespace
├── InvalidParticipant
├── MissingParticipant
├── InvalidParticipantRole
├── InvalidResource
├── MissingResource
├── InvalidResourceRole
├── InvalidQuantity
├── IncompatibleUnit
├── InvalidMonetaryAmount
├── CurrencyMismatch
├── MissingMeasurement
├── InvalidConsideration
├── InvalidEconomicEffect
├── InconsistentEconomicEffect
├── InvalidTemporalContext
├── InvalidEventRelationship
├── InvalidEventComposition
├── InvalidLifecycleTransition
├── InvalidCorrection
├── RevisionConflict
├── DuplicateIdentityConflict
├── MissingEvidence
├── ConflictingEvidence
├── InvalidProvenance
├── InvalidClassification
├── AmbiguousClassification
├── InvalidCustomDefinition
├── UnsupportedExtension
├── IntegrityReferenceFailure
├── PrivacyContractViolation
├── ResourceBudgetExceeded
├── CompatibilityFailure
└── HistoricalResolutionFailure
```

Errors shall be typed, machine-readable and localisable.

Unknown event types must not silently become ordinary sales, purchases or generic successful transactions.

### 61\. Existing implementation migration

### 61.1 Common ledger helpers

```text
rust/crates/common/src/ledger.rs
```

The existing balance replay implementation shall remain outside Economic Events.

Its transaction-type inputs may eventually consume approved semantic mappings, but its balance calculations must not migrate into this crate.

The observed missing-amount fallback and scalability limitations require correction by the responsible ledger or balance-projection component.

### 61.2 Common identity helpers

```text
rust/crates/common/src/ids.rs
```

The existing identifier mechanism requires review for distributed identity guarantees.

Economic Events shall consume an approved identity contract rather than introduce another unrelated identity generator.

### 61.3 Existing domain transaction representations

Existing domain-specific records should be migrated through explicit compatibility mappings.

Potential consumers requiring inspection include sales, purchasing, inventory, assets, receivables, payables, payroll, treasury, equity, finance, accounting and government-related services.

These are proposed audit and integration targets. Their individual event contracts have not all been inspected in this turn.

### 61.4 Legacy mapping requirements

| Legacy information      | Target representation              |
| ----------------------- | ---------------------------------- |
| Transaction type string | Versioned event type reference     |
| Party identifier        | Participant reference              |
| Amount                  | Authoritative Money                |
| Transaction date        | Applicable temporal dimension      |
| Description             | Descriptive event metadata         |
| Document ID             | Evidence reference                 |
| Original record ID      | Source event identity              |
| Adjustment reference    | Applicable correction relationship |

Migration must preserve original source records and historical accounting behaviour until approved replacements are verified.

### 62\. Mandatory invariants

| Invariant                | Requirement                                              |
| ------------------------ | -------------------------------------------------------- |
| Identity integrity       | Stable event identity                                    |
| Revision integrity       | Original revisions remain traceable                      |
| Semantic integrity       | Effects match the event definition                       |
| Participant integrity    | Roles remain explicit                                    |
| Resource integrity       | Resource references remain authoritative                 |
| Monetary integrity       | No unintended precision loss                             |
| Quantity integrity       | Compatible measurement units                             |
| Temporal integrity       | Independent time dimensions preserved                    |
| Evidence integrity       | Evidence claims remain distinguishable from verification |
| Classification integrity | Versioned classification references                      |
| Relationship integrity   | Applicable relationship constraints enforced             |
| Historical integrity     | Historical interpretations reproducible                  |
| Privacy integrity        | Minimum necessary information                            |
| Extension integrity      | Approved schemas and constraints                         |
| Ledger isolation         | No direct mutation of authoritative ledger records       |

Conservation rules must be event-specific.

For example, resource transformation does not necessarily conserve item count, while particular physical processes may require mass reconciliation.

The crate must not impose inappropriate universal conservation equations.

### 63\. Mandatory regression tests

| Test                                      | Expected result                        |
| ----------------------------------------- | -------------------------------------- |
| Missing monetary amount                   | Explicit missing status                |
| Known zero amount                         | Preserve zero                          |
| Invalid monetary amount                   | Reject                                 |
| Two legitimate identical purchases        | Preserve both identities               |
| Same event identity and different content | Report conflict                        |
| Unknown participant                       | Preserve unknown status                |
| Missing required participant              | Validation failure                     |
| Barter without monetary value             | Valid where permitted                  |
| Donation in kind                          | Valid without invented payment         |
| Transfer of custody                       | No implied ownership transfer          |
| Scheduled payment                         | Not represented as completed payment   |
| Actuarial forecast                        | Not represented as observed occurrence |
| Historical correction                     | Preserve original revision             |
| Unsupported event definition              | Explicit unsupported result            |
| Invalid measurement unit                  | Reject                                 |
| Invalid causal cycle                      | Reject where acyclicity is required    |
| New registry version                      | Preserve historical interpretation     |
| Composite event aggregation               | Prevent unintended double counting     |
| Event without accounting consequences     | Remains representable                  |
| Event correction after posting            | No direct ledger mutation              |
| Cross-organisation private event          | Existing authorisation enforced        |

### 64\. Testing and verification architecture

The crate shall require unit, property, regression, conformance, fuzz, integration, concurrency, offline, compatibility, scale and historical reproducibility tests.

Particular attention shall be given to semantic correctness.

Successful deserialisation does not prove that an economic event is meaningful.

Successful event validation does not prove that accounting recognition is correct.

Successful accounting recognition does not prove that a journal entry has been durably recorded.

Each layer requires its own independent verification.

### 65\. Implementation sequence

| Phase | Required work                                  |
| ----- | ---------------------------------------------- |
| EE01  | Complete repository governance inspection      |
| EE02  | Complete existing domain transaction inventory |
| EE03  | Complete event consumer audit                  |
| EE04  | Approve responsibility boundaries              |
| EE05  | Reconcile shared identity contracts            |
| EE06  | Reconcile Money, Currency and Units            |
| EE07  | Reconcile Calendar and Classification          |
| EE08  | Define canonical event model                   |
| EE09  | Define event identity                          |
| EE10  | Define participant contracts                   |
| EE11  | Define resource contracts                      |
| EE12  | Define measurement contracts                   |
| EE13  | Define consideration contracts                 |
| EE14  | Define economic effect semantics               |
| EE15  | Define temporal semantics                      |
| EE16  | Define event relationships                     |
| EE17  | Define event composition                       |
| EE18  | Define lifecycle and commitments               |
| EE19  | Define historical correction semantics         |
| EE20  | Define acquisition and disposal events         |
| EE21  | Define exchange and transfer events            |
| EE22  | Define production and consumption events       |
| EE23  | Define transformation and service events       |
| EE24  | Define rights and obligation events            |
| EE25  | Define financing and instrument events         |
| EE26  | Define employment and benefit events           |
| EE27  | Define insurance and pension events            |
| EE28  | Define public-sector events                    |
| EE29  | Define environmental and biological events     |
| EE30  | Define digital and intellectual events         |
| EE31  | Define extensible custom schemas               |
| EE32  | Implement event definition registry            |
| EE33  | Implement semantic validation                  |
| EE34  | Implement provenance and evidence contracts    |
| EE35  | Implement historical resolution                |
| EE36  | Implement interoperability mappings            |
| EE37  | Implement legacy compatibility adapters        |
| EE38  | Integrate existing domain consumers            |
| EE39  | Integrate Accounting                           |
| EE40  | Integrate Intelligence and OCR+                |
| EE41  | Verify Ledger Core isolation                   |
| EE42  | Complete security and privacy verification     |
| EE43  | Complete offline and concurrency verification  |
| EE44  | Complete scale verification                    |
| EE45  | Complete independent semantic verification     |
| EE46  | Complete acceptance assessment                 |

Implementation shall proceed dependency-first.

No phase shall introduce placeholder event validators that return success without performing their declared validation.

### 66\. Acceptance targets

| Metric                                | Target |
| ------------------------------------- | ------ |
| Approved event definition coverage    | 100%   |
| Approved semantic validation coverage | 100%   |
| Applicable conformance tests passing  | 100%   |
| Historical schema identification      | 100%   |
| Applicable provenance coverage        | 100%   |
| Declared offline validation support   | 100%   |
| Applicable migration reconciliation   | 100%   |
| Silent monetary substitutions         | 0      |
| Fabricated successful validations     | 0      |
| Unauthorised historical overwrites    | 0      |
| Duplicate Money engines               | 0      |
| Duplicate currency registries         | 0      |
| Duplicate valuation engines           | 0      |
| Duplicate accounting engines          | 0      |
| Duplicate ledger implementations      | 0      |
| Duplicate storage engines             | 0      |
| Unsafe crate-owned Rust               | 0      |
| Arbitrary hardcoded business limits   | 0      |
| Mandatory external event providers    | 0      |

These are future acceptance targets, not achieved implementation results.

### 67\. Individual file design requirements

Every proposed source file shall receive its own comprehensive design specification.

| Section             | Required content                       |
| ------------------- | -------------------------------------- |
| PURPOSE             | Reason for existence                   |
| STATUS              | Current readiness                      |
| SCOPE               | Owned responsibilities                 |
| NON_SCOPE           | Explicit exclusions                    |
| PUBLIC_CONTRACTS    | Types and interfaces                   |
| DEPENDENCIES        | Approved dependencies                  |
| INVARIANTS          | Required guarantees                    |
| DATA_MODEL          | Canonical representation               |
| ECONOMIC_SEMANTICS  | Meaning of the represented information |
| VALIDATION          | Applicable validation rules            |
| TEMPORAL_SEMANTICS  | Effective and knowledge dimensions     |
| IDENTITY_SEMANTICS  | Identity and revision behaviour        |
| ERROR_SEMANTICS     | Explicit failure conditions            |
| SECURITY            | Trust boundaries                       |
| PRIVACY             | Information protection                 |
| CONCURRENCY         | Execution guarantees                   |
| RESOURCE_MANAGEMENT | Resource budgets                       |
| PROVENANCE          | Source and evidence requirements       |
| INTEROPERABILITY    | External mappings                      |
| COMPATIBILITY       | Existing consumer requirements         |
| VERIFICATION        | Required tests                         |
| ACCEPTANCE_CRITERIA | Completion conditions                  |
| FREEZE_CRITERIA     | Stable contract conditions             |

### 68\. D4 design readiness checklist

### Economic Events design acceptance

0/35

### 0%

Complete repository governance audit

Complete existing source audit

Complete consumer dependency audit

Approve responsibility boundaries

Approve acyclic dependency graph

Canonical event identity

Canonical event model

Participant contracts

Resource contracts

Measurement contracts

Consideration contracts

Economic effect semantics

Universal event taxonomy

Temporal semantics

Event relationship contracts

Compound event contracts

Multiple economic perspectives

Commitment semantics

Lifecycle semantics

Historical correction semantics

Evidence and provenance

Extensible event definitions

Registry and schema versioning

Interoperability mappings

Money and Units integration

Contracts integration

Actuarial and Valuation integration

Accounting integration

Ledger Core isolation

Security and privacy contracts

Offline and distributed contracts

Existing implementation migration

Individual file specifications

Independent semantic verification

Independent D4 acceptance

Future acceptance checklist. Selecting an item manually does not establish independent verification.

### 69\. Expanded common foundation structure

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
│
├── economic_events/
│   ├── Cargo.toml
│   ├── README.md
│   ├── ECONOMIC-EVENTS-DESIGN.md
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
```

The existing common source files remain preserved until their respective migrations are independently approved.

### 70\. Progress across the fifteen common foundations

Common foundation architectural design coverage

### 13 of 15 — 86.7%

Currency

In repository

Financial Instruments

In repository

Units

In repository

Commodities

In repository

Jurisdiction

In repository

Calendar

In repository

Classification

In repository

Standards

In repository

Market Data

In repository

Valuation

In repository

Financial Mathematics

In repository

Actuarial

In repository

Economic Events

Design drafted

Contracts

Remaining

Statistics

Remaining

Twelve preceding design documents are verified in the repository. Economic Events is drafted here. This is design coverage, not implementation readiness.

The remaining foundations are:

| Number | Crate              | Responsibility                                      |
| ------ | ------------------ | --------------------------------------------------- |
| 14     | common/contracts/  | Universal contractual rights, obligations and terms |
| 15     | common/statistics/ | Universal statistical and quantitative mathematics  |

### 71\. Repository verification and outstanding work

| Verification item                 | Status                           |
| --------------------------------- | -------------------------------- |
| Actual repository accessed        | Verified                         |
| Current commit pinned             | Verified                         |
| Common directory                  | Complete listing                 |
| Twelve preceding designs          | Verified present                 |
| Actuarial design                  | Verified present, partially read |
| Economic Events directory         | Not present                      |
| Common ledger helpers             | Fully inspected                  |
| Common identity helpers           | Fully inspected                  |
| Common public interface           | Fully inspected                  |
| Ledger Core public interface      | Fully inspected                  |
| Repository AGENTS.md              | Partially inspected              |
| Existing domain transaction audit | Outstanding                      |
| Complete consumer audit           | Outstanding                      |
| Roadmap and ADR reconciliation    | Outstanding                      |
| Open PR and branch reconciliation | Outstanding                      |
| Final dependency graph            | Outstanding                      |
| Individual file specifications    | Outstanding                      |
| Independent semantic verification | Outstanding                      |
| D4 readiness                      | Not achieved                     |
| Repository modifications          | None                             |

The proposed directory structure, package name, event taxonomy, semantic contracts, registry architecture and interoperability mappings are architectural decisions introduced in this document.

The initial bulk repository read exceeded the Repository Manager's output budget. Smaller read requests succeeded, but the complete governance and domain source audit remains outstanding.

Consequently, this is a repository-grounded architectural draft rather than a frozen, implementation-ready specification.

### 72\. Ultimate economic infrastructure

Currency

What monetary denomination exists?

Units

How is the resource measured?

Financial Instruments

What financial instrument exists?

Commodities

What commodity exists?

Calendar

When did the occurrence happen?

Jurisdiction

Which jurisdiction is relevant?

Classification

How is the economic activity classified?

Contracts

What rights and obligations exist?

Economic Events

What actually happened economically?

Market Data

What economic conditions were observed?

Financial Mathematics

How are financial quantities calculated?

Statistics

How are statistical quantities evaluated?

Actuarial

What are the financial consequences of uncertain events?

Valuation

What is the resource or obligation worth?

Accounting

How should the economic consequences be recognised?

Ledger Core

How is authoritative financial recording protected?

### 73\. Ultimate objective

The `vimbai_economic_events` crate shall provide Vimbai with a universal language for economic activity.

Anything that is acquired, disposed of, owned, owed, exchanged, transferred, produced, consumed, transformed, discovered, destroyed, measured, contributed, distributed, invested or economically changed should be representable through an appropriate economic event definition.

This shall apply across individuals, households, communities, businesses, financial institutions, governments and international organisations.

Vimbai shall preserve the distinction between economic reality, evidence, measurement, accounting interpretation and authoritative financial recording.

The foundation shall support future economic activities without requiring fundamental architectural redesign.

One authoritative economic event foundation. Universal economic semantics. Continuous financial processing. Complete historical traceability. No duplicated accounting engines. No duplicated Ledger Core.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md#L2990). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: Occurrence identity includes producer and Book scope, while civil event date cannot be interpreted as a particular instant without qualified Calendar evidence. See [D141-A](ECONOMIC-EVENTS-ACCEPTANCE-141.md#d141-a) (proposed NotRun).

File-specific proposed acceptance (NotRun): D141-A: two synthetic Books each contain producer reference 8; preserve two event keys and retain date-only kind without inferred UTC timestamp.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev141: Economic Events file-level contracts

[Acceptance and implementation gates](ECONOMIC-EVENTS-ACCEPTANCE-141.md): all 546 mapped Rust targets have colocated companion designs. Existing Common and platform behavior is preserved; runtime acceptance is NotRun.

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
| FC-295 | `effects/references.rs` | `effects/economic_effect.rs`, `effects/effect_validation.rs` |
| FC-297 | `evidence/provenance.rs` | `provenance/source_reference.rs`, `evidence/evidence_reference.rs`, `integrity/integrity_evidence.rs` |
| FC-299 | `facts/resources.rs` | `resources/resource_quantity.rs`, `effects/resource_effect.rs` |
| FC-301 | `identity/occurrence.rs` | `identity/event_id.rs`, `identity/event_namespace.rs`, `corrections/duplicate_resolution.rs` |
| FC-303 | `relationships/causality.rs` | `relationships/causal_relationship.rs` |
| FC-305 | `taxonomy/kinds.rs` | `registry/event_type_registry.rs`, `classification/classification_version.rs`, `identity/event_type_id.rs` |
| FC-308 | `temporal/occurrence.rs` | `temporal/occurrence_time.rs`, `temporal/knowledge_time.rs`, `temporal/temporal_validation.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Same event twice | Same id and same content is a repeat. Same id and different content is a conflict, and both are kept. Storage keeps ids unique, not this crate |
| Correcting an event | A correction is a new event that points to the old one. It does not reverse a journal |
| Missing amount | Different from zero. Old records that turned one into the other are set aside for review |

### Still open

- Old records with amounts that defaulted to zero need a migration plan from Accounting.
- Kinds of event are a fixed list in this crate. Holding them as a scheme in the Classification crate waits for a second user of the list.
- Turning an event into a journal entry is not built: a person still posts by hand. Which events Accounting posts, and how, is its to say.

### As built, 2026-12-30

The crate `vimbai_economic_events` exists with `identity`, `temporal`, `measurements`, `resources`, `participants`, `effects`, `events`,
`registry`, `foundation`, `corrections`, `historical` and `relationships`. Every page of the crate says what was built and where it is
tested, or that its part is not built yet.

| Case | Test |
| --- | --- |
| D141-A, one source number in two Books, and a day that is not an instant | `one_source_number_in_two_books_is_two_events_and_a_day_is_not_an_instant` in `src/tests.rs` |
| D141-B, money and goods as separate legs, missing is not zero | `money_and_goods_stay_separate_legs_and_a_missing_amount_is_not_zero` in `src/tests.rs` |
| D141-C, ten ordered, six delivered, corrected to five | `a_correction_recorded_later_changes_the_later_reading_and_never_the_earlier_one_and_a_replay_counts_once` in `src/tests.rs` |
| D141-E, another Book's event or contract | `an_event_that_matches_another_books_byte_for_byte_cannot_correct_it_or_name_its_contract` in `src/tests.rs` |

- The first user is a sale recorded as events before it is posted. A Book writes down an order, a delivery, an acceptance or money
  received, under a sale paid over time when there is one (`/accounting/economic-events`, the page "What happened, before it is posted").
  It reads the events as known on any day, with corrections in place of what they correct and the replaced events listed apart, and sees
  how much of each order was delivered and accepted. Nothing is posted.
- Not built: D141-D, F and G, schema updates, privacy, integrity evidence, and the other families of event.
